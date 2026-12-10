//! On Hyprland the overlay is a wlr-layer-shell surface, not a regular window.
//!
//! Hyprland hit-tests floating/pinned toplevels by their whole rectangle (plus the
//! resize-on-border grab area) and ignores the client's input region, so a toplevel
//! always blocks clicks around the character. Layer surfaces are hit-tested by their
//! input region: only the character takes the mouse, the rest is click-through.
//! They are also on every workspace, never take keyboard focus and have no border.
//!
//! A layer surface can't use the compositor's interactive move, so dragging polls
//! the global cursor over Hyprland's IPC socket and updates the layer margins.
//! The surface is anchored top-left; position = (left, top) margins, saved to
//! ~/.config/femmesoul/position.json.
//!
//! gtk-layer-shell is called through FFI: the Rust wrapper crate is built for an
//! older gtk-rs than the one Tauri uses.

use serde::{Deserialize, Serialize};
use std::sync::atomic::{AtomicBool, Ordering};
use std::sync::Mutex;
use std::time::{Duration, Instant};
use tauri::WebviewWindow;

static ACTIVE: AtomicBool = AtomicBool::new(false);
static DRAGGING: AtomicBool = AtomicBool::new(false);

#[derive(Debug, Clone, Copy, Serialize, Deserialize, PartialEq)]
struct Position {
    left: i32,
    top: i32,
}

static POS: Mutex<Option<Position>> = Mutex::new(None);
static SIZE: Mutex<(i32, i32)> = Mutex::new((0, 0));

pub fn active() -> bool {
    ACTIVE.load(Ordering::SeqCst)
}

fn position_file() -> std::path::PathBuf {
    crate::config_dir().join("position.json")
}

fn load_position() -> Option<Position> {
    let text = std::fs::read_to_string(position_file()).ok()?;
    serde_json::from_str(&text).ok()
}

fn save_position(pos: Position) {
    let _ = std::fs::create_dir_all(crate::config_dir());
    if let Ok(text) = serde_json::to_string(&pos) {
        let _ = std::fs::write(position_file(), text);
    }
}

/// gtk-layer-shell, loaded at runtime: when it isn't installed (or on GNOME, X11, …)
/// the app still starts and just uses a regular window.
#[cfg(target_os = "linux")]
mod ffi {
    use std::os::raw::{c_char, c_int};
    use std::sync::OnceLock;
    pub type GtkWindow = gtk::ffi::GtkWindow;
    pub const LAYER_TOP: c_int = 2;
    pub const EDGE_LEFT: c_int = 0;
    pub const EDGE_TOP: c_int = 2;
    pub const KEYBOARD_NONE: c_int = 0;

    type FnWin = unsafe extern "C" fn(*mut GtkWindow);
    type FnWinInt = unsafe extern "C" fn(*mut GtkWindow, c_int);
    type FnWinIntInt = unsafe extern "C" fn(*mut GtkWindow, c_int, c_int);

    pub struct Lib {
        _lib: libloading::Library,
        pub is_supported: unsafe extern "C" fn() -> c_int,
        pub init_for_window: FnWin,
        pub set_namespace: unsafe extern "C" fn(*mut GtkWindow, *const c_char),
        pub set_layer: FnWinInt,
        pub set_keyboard_mode: FnWinInt,
        pub set_exclusive_zone: FnWinInt,
        pub set_anchor: FnWinIntInt,
        pub set_margin: FnWinIntInt,
    }

    fn candidates() -> Vec<std::path::PathBuf> {
        let mut c = vec!["libgtk-layer-shell.so.0".into()];
        // Bundled copy inside the AppImage
        if let Some(appdir) = std::env::var_os("APPDIR") {
            let d = std::path::PathBuf::from(appdir);
            c.push(d.join("usr/lib/libgtk-layer-shell.so.0"));
            c.push(d.join("usr/lib/x86_64-linux-gnu/libgtk-layer-shell.so.0"));
        }
        c
    }

    unsafe fn load() -> Option<Lib> {
        let lib = candidates().into_iter().find_map(|p| libloading::Library::new(p).ok())?;
        macro_rules! sym {
            ($name:literal) => {
                *lib.get($name).ok()?
            };
        }
        Some(Lib {
            is_supported: sym!(b"gtk_layer_is_supported\0"),
            init_for_window: sym!(b"gtk_layer_init_for_window\0"),
            set_namespace: sym!(b"gtk_layer_set_namespace\0"),
            set_layer: sym!(b"gtk_layer_set_layer\0"),
            set_keyboard_mode: sym!(b"gtk_layer_set_keyboard_mode\0"),
            set_exclusive_zone: sym!(b"gtk_layer_set_exclusive_zone\0"),
            set_anchor: sym!(b"gtk_layer_set_anchor\0"),
            set_margin: sym!(b"gtk_layer_set_margin\0"),
            _lib: lib,
        })
    }

    pub fn lib() -> Option<&'static Lib> {
        static LIB: OnceLock<Option<Lib>> = OnceLock::new();
        LIB.get_or_init(|| unsafe { load() }).as_ref()
    }
}

#[cfg(target_os = "linux")]
fn raw(w: &gtk::ApplicationWindow) -> *mut ffi::GtkWindow {
    use gtk::glib::translate::ToGlibPtr;
    use gtk::prelude::*;
    let win: &gtk::Window = w.upcast_ref();
    win.to_glib_none().0
}

/// Turn the (still hidden, unrealized) window into a layer surface.
/// Returns false when not on Hyprland / no layer shell: the caller keeps the toplevel.
#[cfg(target_os = "linux")]
pub fn init(window: &WebviewWindow, width: i32, height: i32) -> bool {
    use gtk::prelude::*;
    if std::env::var_os("HYPRLAND_INSTANCE_SIGNATURE").is_none()
        || std::env::var_os("FEMMESOUL_NO_LAYER").is_some()
    {
        return false;
    }
    let Ok(gw) = window.gtk_window() else { return false };
    if gw.is_realized() {
        eprintln!("femmeSoul: window already realized, keeping a regular window");
        return false;
    }
    let Some(l) = ffi::lib() else {
        eprintln!("femmeSoul: gtk-layer-shell not found, using a regular window");
        return false;
    };
    unsafe {
        if (l.is_supported)() == 0 {
            return false;
        }
    }
    let pos = load_position().unwrap_or_else(|| default_position(width, height));
    let p = raw(&gw);
    unsafe {
        (l.init_for_window)(p);
        (l.set_namespace)(p, c"femmesoul".as_ptr());
        (l.set_layer)(p, ffi::LAYER_TOP);
        (l.set_keyboard_mode)(p, ffi::KEYBOARD_NONE);
        (l.set_exclusive_zone)(p, -1);
        (l.set_anchor)(p, ffi::EDGE_LEFT, 1);
        (l.set_anchor)(p, ffi::EDGE_TOP, 1);
        (l.set_margin)(p, ffi::EDGE_LEFT, pos.left);
        (l.set_margin)(p, ffi::EDGE_TOP, pos.top);
    }
    gw.set_size_request(width, height);
    *POS.lock().unwrap() = Some(pos);
    *SIZE.lock().unwrap() = (width, height);
    ACTIVE.store(true, Ordering::SeqCst);
    true
}

#[cfg(not(target_os = "linux"))]
pub fn init(_: &WebviewWindow, _: i32, _: i32) -> bool {
    false
}

const CORNER_GAP: i32 = 24;

/// Top-left of a width x height box in `corner` of a mon_w x mon_h area.
pub fn corner_offset(corner: &str, mon_w: i32, mon_h: i32, width: i32, height: i32) -> (i32, i32) {
    let left = if corner.ends_with("left") { CORNER_GAP } else { mon_w - width - CORNER_GAP };
    let top = if corner.starts_with("top") { CORNER_GAP } else { mon_h - height - CORNER_GAP };
    (left, top)
}

/// The corner chosen in the settings of the focused monitor.
fn default_position(width: i32, height: i32) -> Position {
    let mon = hypr_request("j/monitors")
        .and_then(|t| serde_json::from_str::<Vec<serde_json::Value>>(&t).ok())
        .and_then(|ms| ms.into_iter().find(|m| m["focused"] == true))
        .map(|m| {
            let scale = m["scale"].as_f64().unwrap_or(1.0).max(0.1);
            let w = (m["width"].as_f64().unwrap_or(1920.0) / scale) as i32;
            let h = (m["height"].as_f64().unwrap_or(1080.0) / scale) as i32;
            (w, h)
        })
        .unwrap_or((1920, 1080));
    let (left, top) = corner_offset(&crate::settings::get().corner, mon.0, mon.1, width, height);
    Position { left, top }
}

#[cfg(target_os = "linux")]
fn apply(window: &WebviewWindow, pos: Position) {
    let win = window.clone();
    let _ = window.run_on_main_thread(move || {
        let Ok(gw) = win.gtk_window() else { return };
        let p = raw(&gw);
        if let Some(l) = ffi::lib() {
            unsafe {
                (l.set_margin)(p, ffi::EDGE_LEFT, pos.left);
                (l.set_margin)(p, ffi::EDGE_TOP, pos.top);
            }
        }
    });
}

#[cfg(not(target_os = "linux"))]
fn apply(_: &WebviewWindow, _: Position) {}

/// Resize the overlay, keeping the character's feet (bottom centre) in place.
pub fn resize(window: &WebviewWindow, width: i32, height: i32) {
    if !active() {
        let _ = window.set_size(tauri::LogicalSize::new(width as f64, height as f64));
        return;
    }
    let (ow, oh) = std::mem::replace(&mut *SIZE.lock().unwrap(), (width, height));
    if (ow, oh) == (width, height) {
        return;
    }
    let pos = {
        let mut p = POS.lock().unwrap();
        let cur = p.unwrap_or(Position { left: 0, top: 0 });
        let next = Position { left: cur.left + (ow - width) / 2, top: cur.top + (oh - height) };
        *p = Some(next);
        next
    };
    save_position(pos);
    #[cfg(target_os = "linux")]
    {
        let win = window.clone();
        let _ = window.run_on_main_thread(move || {
            use gtk::prelude::*;
            let Ok(gw) = win.gtk_window() else { return };
            gw.set_size_request(width, height);
            gw.resize(width, height);
            let p = raw(&gw);
            if let Some(l) = ffi::lib() {
                unsafe {
                    (l.set_margin)(p, ffi::EDGE_LEFT, pos.left);
                    (l.set_margin)(p, ffi::EDGE_TOP, pos.top);
                }
            }
        });
    }
}

/// Move the overlay to the corner chosen in the settings, on the focused monitor
/// (layer shell) or on the monitor the window is on (regular window).
pub fn reset_position(window: &WebviewWindow) {
    if !active() {
        move_toplevel_to_corner(window);
        return;
    }
    let (w, h) = *SIZE.lock().unwrap();
    let pos = default_position(w, h);
    *POS.lock().unwrap() = Some(pos);
    save_position(pos);
    apply(window, pos);
}

/// Right-click menu (Linux). Tauri's popup menus can't be shown on Wayland, neither
/// on a layer surface nor on a regular window (GTK finds no parent), so the press is caught before GTK dispatches it
/// (GDK event handler) and a GtkMenu attached to the surface pops up as an
/// popup, with the press as its trigger event: Hyprland only grants the popup
/// grab for a real input serial. `items()` gives (id, label), None for a separator.
#[cfg(target_os = "linux")]
pub fn install_context_menu(
    window: &WebviewWindow,
    items: impl Fn() -> Vec<Option<(&'static str, &'static str)>> + 'static,
    on_pick: impl Fn(&'static str) + Clone + 'static,
) {
    use gtk::prelude::*;
    let Ok(gw) = window.gtk_window() else { return };
    let open: std::cell::RefCell<Option<gtk::Menu>> = std::cell::RefCell::new(None);
    gtk::gdk::Event::set_handler(Some(move |ev: &mut gtk::gdk::Event| {
        let ours = gw.window().is_some_and(|own| ev.window().is_some_and(|w| w.toplevel() == own));
        if !(ours && ev.event_type() == gtk::gdk::EventType::ButtonPress && ev.button() == Some(3)) {
            gtk::main_do_event(ev);
            return;
        }
        let menu = gtk::Menu::new();
        for item in items() {
            match item {
                Some((id, label)) => {
                    let mi = gtk::MenuItem::with_label(label);
                    let pick = on_pick.clone();
                    mi.connect_activate(move |_| pick(id));
                    menu.append(&mi);
                }
                None => menu.append(&gtk::SeparatorMenuItem::new()),
            }
        }
        menu.set_attach_widget(Some(&gw));
        menu.show_all();
        menu.popup_at_pointer(Some(ev));
        // keep it alive while open; drop the previous one
        if let Some(old) = open.replace(Some(menu)) {
            unsafe { old.destroy() };
        }
    }));
}

#[cfg(not(target_os = "linux"))]
pub fn install_context_menu(
    _: &WebviewWindow,
    _: impl Fn() -> Vec<Option<(&'static str, &'static str)>> + 'static,
    _: impl Fn(&'static str) + Clone + 'static,
) {
}

/// Regular windows (Windows, macOS, X11): place it in the work area, i.e. without
/// covering the taskbar / dock. Wayland ignores positions of regular windows.
fn move_toplevel_to_corner(window: &WebviewWindow) {
    let (Ok(Some(mon)), Ok(size)) = (window.current_monitor(), window.outer_size()) else {
        return;
    };
    let area = mon.work_area();
    let (dx, dy) = corner_offset(
        &crate::settings::get().corner,
        area.size.width as i32,
        area.size.height as i32,
        size.width as i32,
        size.height as i32,
    );
    let _ = window.set_position(tauri::PhysicalPosition::new(area.position.x + dx, area.position.y + dy));
}

/// One request over Hyprland's IPC socket (what `hyprctl` does, without spawning
/// a process, so it's cheap enough to poll during a drag).
#[cfg(not(unix))]
pub fn hypr_request(_: &str) -> Option<String> {
    None
}

#[cfg(unix)]
pub fn hypr_request(cmd: &str) -> Option<String> {
    use std::io::{Read, Write};
    let sig = std::env::var("HYPRLAND_INSTANCE_SIGNATURE").ok()?;
    let runtime = std::env::var("XDG_RUNTIME_DIR").ok()?;
    let path = std::path::Path::new(&runtime).join("hypr").join(sig).join(".socket.sock");
    let mut s = std::os::unix::net::UnixStream::connect(path).ok()?;
    s.write_all(cmd.as_bytes()).ok()?;
    let mut out = String::new();
    s.read_to_string(&mut out).ok()?;
    Some(out)
}

fn hypr_cursor() -> Option<(f64, f64)> {
    let out = hypr_request("cursorpos")?;
    let mut it = out.trim().split(',').map(|v| v.trim().parse::<f64>());
    match (it.next(), it.next()) {
        (Some(Ok(x)), Some(Ok(y))) => Some((x, y)),
        _ => None,
    }
}

/// Global layout offset of the monitor the cursor is on (layer margins are
/// relative to that monitor).
fn monitor_origin_at(cx: f64, cy: f64) -> (f64, f64) {
    hypr_request("j/monitors")
        .and_then(|t| serde_json::from_str::<Vec<serde_json::Value>>(&t).ok())
        .and_then(|ms| {
            ms.into_iter().find_map(|m| {
                let scale = m["scale"].as_f64().unwrap_or(1.0).max(0.1);
                let (x, y) = (m["x"].as_f64()?, m["y"].as_f64()?);
                let w = m["width"].as_f64()? / scale;
                let h = m["height"].as_f64()? / scale;
                (cx >= x && cx < x + w && cy >= y && cy < y + h).then_some((x, y))
            })
        })
        .unwrap_or((0.0, 0.0))
}

/// Start following the cursor. (grab_x, grab_y) is where the character was pressed,
/// in surface coordinates; that point stays under the cursor.
/// Returns false when not a layer surface (frontend falls back to startDragging).
#[tauri::command]
pub fn begin_drag(window: WebviewWindow, grab_x: f64, grab_y: f64) -> bool {
    if !active() {
        return false;
    }
    if DRAGGING.swap(true, Ordering::SeqCst) {
        return true;
    }
    std::thread::spawn(move || {
        let started = Instant::now();
        let origin = hypr_cursor().map(|(x, y)| monitor_origin_at(x, y)).unwrap_or((0.0, 0.0));
        let mut last = *POS.lock().unwrap();
        // ~120 Hz until mouse-up (end_drag); 60 s safety net
        while DRAGGING.load(Ordering::SeqCst) && started.elapsed() < Duration::from_secs(60) {
            if let Some((cx, cy)) = hypr_cursor() {
                let pos = Position {
                    left: (cx - origin.0 - grab_x).round() as i32,
                    top: (cy - origin.1 - grab_y).round() as i32,
                };
                if Some(pos) != last {
                    last = Some(pos);
                    *POS.lock().unwrap() = Some(pos);
                    apply(&window, pos);
                }
            }
            std::thread::sleep(Duration::from_millis(8));
        }
        DRAGGING.store(false, Ordering::SeqCst);
        if let Some(pos) = last {
            save_position(pos);
        }
    });
    true
}

#[tauri::command]
pub fn end_drag() {
    DRAGGING.store(false, Ordering::SeqCst);
}
