#![cfg_attr(not(debug_assertions), windows_subsystem = "windows")]

use base64::Engine;
use serde_json::{json, Value};
use std::{
    fs,
    io::Read,
    path::PathBuf,
        thread,
};
use tauri::{
    menu::{Menu, MenuItem, PredefinedMenuItem},
    tray::TrayIconBuilder,
    AppHandle, Emitter, Manager,
};

mod layer;
mod claude_hooks;
mod hook;
mod i18n;
mod settings;

/// Set the window's input region to the given rects (logical px, [x, y, w, h]):
/// only the character takes the mouse, everything else is click-through.
/// Done on the GdkWindow directly: tao's set_ignore_cursor_events(false) resets the
/// GtkWidget shape instead, so once click-through it could never take the mouse again.
#[cfg(target_os = "linux")]
fn apply_input_region(w: &tauri::WebviewWindow, rects: Vec<[i32; 4]>) {
    let target = w.clone();
    let _ = w.run_on_main_thread(move || {
        use gtk::cairo::{RectangleInt, Region};
        use gtk::prelude::*;
        let Ok(gw) = target.gtk_window() else { return };
        let Some(gdk_win) = gw.window() else { return };
        let region = Region::create();
        for [x, y, rw, rh] in rects {
            if rw > 0 && rh > 0 {
                let _ = region.union_rectangle(&RectangleInt::new(x, y, rw, rh));
            }
        }
        gdk_win.input_shape_combine_region(&region, 0, 0);
    });
}

#[cfg(not(target_os = "linux"))]
fn apply_input_region(w: &tauri::WebviewWindow, rects: Vec<[i32; 4]>) {
    let _ = w.set_ignore_cursor_events(rects.is_empty());
}

/// Called by the frontend whenever the character's on-screen box changes.
#[tauri::command]
fn set_hit_rects(window: tauri::WebviewWindow, rects: Vec<[i32; 4]>) {
    apply_input_region(&window, rects);
}

const DEFAULT_PORT: u16 = 47821;
const EMOTIONS: &[&str] = &[
    "idle", "thinking", "coding", "reading", "running", "delegating", "error", "waiting", "done",
    "sleepy",
];
const EXTS: &[&str] = &["gif", "webp", "apng", "png", "jpg", "jpeg", "svg"];

fn port() -> u16 {
    std::env::var("FEMMESOUL_PORT")
        .ok()
        .and_then(|p| p.parse().ok())
        .unwrap_or(DEFAULT_PORT)
}

fn home_dir() -> PathBuf {
    dirs::home_dir().unwrap_or_default()
}

/// Linux: $XDG_CONFIG_HOME/femmesoul (~/.config/femmesoul); macOS: ~/Library/Application
/// Support/femmesoul; Windows: %APPDATA%\femmesoul
fn config_dir() -> PathBuf {
    dirs::config_dir().unwrap_or_else(|| home_dir().join(".config")).join("femmesoul")
}

/// Path to launch this app again: the AppImage itself when running from one
/// (its mount point changes every run), otherwise the executable.
fn app_path() -> PathBuf {
    if let Some(p) = std::env::var_os("APPIMAGE") {
        return p.into();
    }
    // Extracted AppImage (install.sh): go through AppRun so bundled libraries are set up
    if let Some(dir) = std::env::var_os("APPDIR") {
        let apprun = PathBuf::from(dir).join("AppRun");
        if apprun.exists() {
            return apprun;
        }
    }
    std::env::current_exe().unwrap_or_else(|_| PathBuf::from("femmesoul"))
}

/// $FEMMESOUL_ASSETS, otherwise ~/.config/femmesoul/assets
fn assets_dir() -> PathBuf {
    if let Ok(p) = std::env::var("FEMMESOUL_ASSETS") {
        return p.into();
    }
    config_dir().join("assets")
}

fn mime(ext: &str) -> &'static str {
    match ext {
        "gif" => "image/gif",
        "webp" => "image/webp",
        "apng" => "image/apng",
        "jpg" | "jpeg" => "image/jpeg",
        "svg" => "image/svg+xml",
        _ => "image/png",
    }
}

fn data_url(path: &PathBuf) -> Option<String> {
    let bytes = fs::read(path).ok()?;
    let ext = path.extension()?.to_str()?.to_lowercase();
    let b64 = base64::engine::general_purpose::STANDARD.encode(bytes);
    Some(format!("data:{};base64,{}", mime(&ext), b64))
}

/// Sprite for each emotion: settings.json choice, then manifest.json (legacy), then
/// <emotion>.<ext>. Display options come from settings.json.
#[tauri::command]
fn load_sprites() -> Value {
    let dir = assets_dir();
    let cfg = settings::get();
    let manifest = read_manifest(&dir);

    let mut sprites = serde_json::Map::new();
    for &emo in EMOTIONS {
        let explicit = cfg
            .emotions
            .get(emo)
            .map(|f| dir.join(f))
            .filter(|p| p.is_file())
            .or_else(|| manifest_sprite(&dir, &manifest, emo));
        let path = explicit.or_else(|| default_sprite(&dir, emo));
        if let Some(url) = path.as_ref().and_then(data_url) {
            sprites.insert(emo.into(), Value::String(url));
        }
    }

    json!({
        "dir": dir.to_string_lossy(),
        "opacity": cfg.opacity,
        "timings": {
            "minHold": cfg.min_hold_ms,
            "errorHold": cfg.error_hold_ms,
            "doneToIdle": (cfg.done_to_idle_s * 1000.0) as u64,
            "idleToSleepy": (cfg.idle_to_sleepy_min * 60_000.0) as u64,
        },
        "sprites": sprites,
    })
}

/// Fill an empty sprites folder with the sprites bundled with the app. A folder that
/// already holds any image is left alone, so the user's own art is never overwritten.
fn install_bundled_sprites(app: &AppHandle) {
    let dir = assets_dir();
    let has_images = fs::read_dir(&dir).into_iter().flatten().flatten().any(|e| {
        let n = e.file_name().to_string_lossy().to_lowercase();
        EXTS.iter().any(|ext| n.ends_with(&format!(".{ext}")))
    });
    if has_images {
        return;
    }
    let Ok(src) = app.path().resource_dir().map(|d| d.join("sprites")) else {
        return;
    };
    let _ = fs::create_dir_all(&dir);
    for entry in fs::read_dir(&src).into_iter().flatten().flatten() {
        let target = dir.join(entry.file_name());
        if entry.path().is_file() && !target.exists() {
            if let Err(e) = fs::copy(entry.path(), &target) {
                eprintln!("femmeSoul: cannot copy bundled sprite {:?}: {e}", entry.file_name());
            }
        }
    }
}

/// manifest.json in the sprites folder: emotion -> file (ships with the bundled sprites)
fn read_manifest(dir: &std::path::Path) -> Value {
    fs::read_to_string(dir.join("manifest.json"))
        .ok()
        .and_then(|s| serde_json::from_str(&s).ok())
        .unwrap_or(json!({}))
}

fn manifest_sprite(dir: &std::path::Path, manifest: &Value, emo: &str) -> Option<PathBuf> {
    manifest["emotions"][emo].as_str().map(|f| dir.join(f)).filter(|p| p.is_file())
}

fn default_sprite(dir: &std::path::Path, emo: &str) -> Option<PathBuf> {
    EXTS.iter().map(|ext| dir.join(format!("{emo}.{ext}"))).find(|p| p.is_file())
}

#[tauri::command]
fn get_settings() -> settings::Settings {
    settings::get()
}

/// Save settings from the settings window and apply them to the overlay.
#[tauri::command]
fn save_settings(app: AppHandle, value: settings::Settings) -> settings::Settings {
    let old_lang = settings::get().language;
    let saved = settings::set(value);
    if saved.language != old_lang {
        apply_language(&app, &saved.language);
    }
    if let Some(w) = app.get_webview_window("main") {
        let (width, height) = saved.size();
        layer::resize(&w, width, height);
    }
    let _ = app.emit_to("main", "reload-sprites", ());
    saved
}

/// Image files in the assets folder, with the file each emotion uses by default.
#[tauri::command]
fn list_assets() -> Value {
    let dir = assets_dir();
    let mut files: Vec<String> = fs::read_dir(&dir)
        .into_iter()
        .flatten()
        .flatten()
        .filter(|e| e.path().is_file())
        .filter_map(|e| e.file_name().into_string().ok())
        .filter(|n| {
            let ext = n.rsplit('.').next().unwrap_or("").to_lowercase();
            EXTS.contains(&ext.as_str()) && n.contains('.')
        })
        .collect();
    files.sort();
    // what each emotion shows when nothing is picked in the settings
    let manifest = read_manifest(&dir);
    let defaults: serde_json::Map<String, Value> = EMOTIONS
        .iter()
        .filter_map(|&e| {
            let f = manifest_sprite(&dir, &manifest, e)
                .or_else(|| default_sprite(&dir, e))?.file_name()?.to_str()?.to_string();
            Some((e.to_string(), Value::String(f)))
        })
        .collect();
    json!({ "dir": dir.to_string_lossy(), "files": files, "defaults": defaults })
}

/// One sprite as a data URL, for previews in the settings window.
#[tauri::command]
fn asset_url(name: String) -> Option<String> {
    if name.contains('/') || name.contains("..") {
        return None;
    }
    data_url(&assets_dir().join(name))
}

/// Show an emotion on the overlay for a moment (settings "show" button).
#[tauri::command]
fn preview_emotion(app: AppHandle, emotion: String) {
    let _ = app.emit_to("main", "preview-emotion", emotion);
}

#[tauri::command]
fn reset_position(app: AppHandle) {
    if let Some(w) = app.get_webview_window("main") {
        layer::reset_position(&w);
    }
}

#[tauri::command]
fn open_assets_dir() {
    let dir = assets_dir();
    let _ = fs::create_dir_all(&dir);
    let opener = if cfg!(target_os = "windows") {
        "explorer"
    } else if cfg!(target_os = "macos") {
        "open"
    } else {
        "xdg-open"
    };
    let _ = std::process::Command::new(opener).arg(dir).spawn();
}

/// Whether Claude Code is set up and our hooks are registered in it.
#[tauri::command]
fn claude_status() -> Value {
    json!({
        "claudeFound": claude_hooks::claude_dir().exists(),
        "hooksInstalled": claude_hooks::installed(),
    })
}

#[tauri::command]
fn set_claude_hooks(enable: bool) -> Result<(), String> {
    claude_hooks::set(enable)
}

fn context_menu_items() -> Vec<Option<(&'static str, &'static str)>> {
    let t = i18n::tray(&settings::get().language);
    vec![
        Some(("ctx-hide", t.hide)),
        Some(("ctx-corner", t.to_corner)),
        None,
        Some(("ctx-settings", t.settings)),
    ]
}

/// Right-click on the character: native menu at the cursor. On Linux GTK handles
/// the press before the webview sees it (see layer::install_context_menu), because
/// Tauri's popup menus can't find a parent on Wayland.
#[tauri::command]
fn show_context_menu(window: tauri::WebviewWindow) -> Result<(), String> {
    if cfg!(target_os = "linux") {
        return Ok(());
    }
    let build = || -> tauri::Result<Menu<tauri::Wry>> {
        let mut items: Vec<Box<dyn tauri::menu::IsMenuItem<tauri::Wry>>> = Vec::new();
        for item in context_menu_items() {
            items.push(match item {
                Some((id, label)) => Box::new(MenuItem::with_id(&window, id, label, true, None::<&str>)?),
                None => Box::new(PredefinedMenuItem::separator(&window)?),
            });
        }
        let refs: Vec<&dyn tauri::menu::IsMenuItem<tauri::Wry>> = items.iter().map(|b| b.as_ref()).collect();
        Menu::with_items(&window, &refs)
    };
    let menu = build().map_err(|e| e.to_string())?;
    window.popup_menu(&menu).map_err(|e| e.to_string())
}

fn on_context_menu(app: &AppHandle, id: &str) {
    let Some(w) = app.get_webview_window("main") else { return };
    match id {
        "ctx-hide" => {
            let _ = w.hide();
        }
        "ctx-corner" => layer::reset_position(&w),
        "ctx-settings" => open_settings(app),
        _ => {}
    }
}

fn open_settings(app: &AppHandle) {
    if let Some(w) = app.get_webview_window("settings") {
        let _ = w.show();
        let _ = w.set_focus();
        return;
    }
    let built = tauri::WebviewWindowBuilder::new(app, "settings", tauri::WebviewUrl::App("settings.html".into()))
        .title(i18n::tray(&settings::get().language).settings_title)
        .inner_size(760.0, 720.0)
        .min_inner_size(520.0, 400.0)
        .build();
    if let Err(e) = built {
        eprintln!("femmeSoul: cannot open settings: {e}");
    }
}

/// Local HTTP endpoint for hooks/emit.mjs: POST /event {json}
fn spawn_event_server(app: AppHandle) {
    let port = port();
    thread::spawn(move || {
        let server = match tiny_http::Server::http(("127.0.0.1", port)) {
            Ok(s) => s,
            Err(e) => {
                eprintln!("femmeSoul: cannot listen on 127.0.0.1:{port}: {e}");
                return;
            }
        };
        for mut req in server.incoming_requests() {
            let mut body = String::new();
            // Sent when the app is launched again: bring her back if hidden, open settings
            if *req.method() == tiny_http::Method::Post && req.url() == "/settings" {
                let h = app.clone();
                let _ = app.run_on_main_thread(move || {
                    if let Some(w) = h.get_webview_window("main") {
                        let _ = w.show();
                    }
                    open_settings(&h)
                });
                let _ = req.respond(tiny_http::Response::empty(204));
                continue;
            }
            let parsed = if *req.method() == tiny_http::Method::Post && req.url() == "/event" {
                req.as_reader()
                    .take(64 * 1024)
                    .read_to_string(&mut body)
                    .ok()
                    .and_then(|_| serde_json::from_str::<Value>(&body).ok())
            } else {
                None
            };
            let status = match parsed {
                Some(v) => {
                    let _ = app.emit("cc-event", v);
                    204
                }
                None => 400,
            };
            let _ = req.respond(tiny_http::Response::empty(status));
        }
    });
}

fn tray_menu<R: tauri::Runtime, M: Manager<R>>(app: &M, lang: &str) -> tauri::Result<Menu<R>> {
    let t = i18n::tray(lang);
    let settings = MenuItem::with_id(app, "settings", t.settings, true, None::<&str>)?;
    let toggle = MenuItem::with_id(app, "toggle", t.toggle, true, None::<&str>)?;
    let reload = MenuItem::with_id(app, "reload", t.reload, true, None::<&str>)?;
    let quit = MenuItem::with_id(app, "quit", t.quit, true, None::<&str>)?;
    Menu::with_items(app, &[&settings, &toggle, &reload, &quit])
}

/// Re-label the tray menu and the settings window after a language change.
fn apply_language(app: &AppHandle, lang: &str) {
    if let Some(tray) = app.tray_by_id("main") {
        if let Ok(menu) = tray_menu(app, lang) {
            let _ = tray.set_menu(Some(menu));
        }
    }
    if let Some(w) = app.get_webview_window("settings") {
        let _ = w.set_title(i18n::tray(lang).settings_title);
    }
}

fn build_tray(app: &tauri::App) -> tauri::Result<()> {
    let menu = tray_menu(app, &settings::get().language)?;
    let mut tray = TrayIconBuilder::with_id("main").menu(&menu).tooltip("femmeSoul");
    if let Some(icon) = app.default_window_icon() {
        tray = tray.icon(icon.clone());
    }
    tray.on_menu_event(|app, ev| match ev.id.as_ref() {
        "toggle" => {
            if let Some(w) = app.get_webview_window("main") {
                if w.is_visible().unwrap_or(false) {
                    let _ = w.hide();
                } else {
                    let _ = w.show();
                }
            }
        }
        "settings" => open_settings(app),
        "reload" => {
            let _ = app.emit("reload-sprites", ());
        }
        "quit" => app.exit(0),
        _ => {}
    })
    .build(app)?;
    Ok(())
}

fn main() {
    // `femmesoul hook`: called by Claude Code for every event (see hook.rs)
    if std::env::args().nth(1).as_deref() == Some("hook") {
        hook::run();
    }

    // Already running: bring up the settings instead of starting a second overlay
    if hook::post("/settings", "") {
        return;
    }

    // First launch: connect to Claude Code right away (if it's installed)
    if settings::is_first_run() {
        if claude_hooks::claude_dir().exists() {
            if let Err(e) = claude_hooks::set(true) {
                eprintln!("femmeSoul: cannot register Claude Code hooks: {e}");
            }
        }
        settings::set(settings::get());
    } else {
        claude_hooks::refresh();
    }

    tauri::Builder::default()
        .invoke_handler(tauri::generate_handler![
            load_sprites,
            set_hit_rects,
            layer::begin_drag,
            layer::end_drag,
            get_settings,
            save_settings,
            list_assets,
            asset_url,
            preview_emotion,
            reset_position,
            open_assets_dir,
            claude_status,
            set_claude_hooks,
            show_context_menu
        ])
        .on_menu_event(|app, ev| on_context_menu(app, ev.id.as_ref()))
        .setup(|app| {
            let _ = fs::create_dir_all(assets_dir());
            install_bundled_sprites(app.handle());
            // The window starts hidden (tauri.conf.json) so that on Hyprland it can
            // become a layer surface before it is first shown (see layer.rs).
            if let Some(w) = app.get_webview_window("main") {
                let (width, height) = settings::get().size();
                let _ = w.set_size(tauri::LogicalSize::new(width as f64, height as f64));
                if !layer::init(&w, width, height) {
                    // Other compositors: regular toplevel. Its last position isn't
                    // restorable on Wayland, so it opens wherever the WM puts it.
                    eprintln!("femmeSoul: no layer shell, using a regular window");
                }
                // Linux: right-click is handled in GTK (see layer::install_context_menu)
                let h = app.handle().clone();
                layer::install_context_menu(&w, context_menu_items, move |id| on_context_menu(&h, id));
                let _ = w.show();
                // click-through until the frontend reports where the character is
                apply_input_region(&w, vec![]);
            }
            spawn_event_server(app.handle().clone());
            // A missing tray (e.g. no status bar on a tiling WM) must not stop the app
            if let Err(e) = build_tray(app) {
                eprintln!("femmeSoul: tray unavailable: {e}");
            }
            Ok(())
        })
        .run(tauri::generate_context!())
        .expect("error while running femmeSoul");
}
