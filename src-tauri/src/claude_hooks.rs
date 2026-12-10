//! Registering femmeSoul in Claude Code's ~/.claude/settings.json.
//! Only our own entries are added or removed; everything else is left untouched,
//! and the original file is backed up once to settings.json.bak-femmesoul.

use serde_json::{json, Value};
use std::path::PathBuf;

const EVENTS: &[&str] = &[
    "SessionStart",
    "SessionEnd",
    "UserPromptSubmit",
    "PreToolUse",
    "PostToolUse",
    "PostToolUseFailure",
    "Notification",
    "Stop",
];
/// Events we may have registered in older versions; cleaned up on uninstall.
const ALL_EVENTS: &[&str] = &[
    "SessionStart",
    "SessionEnd",
    "UserPromptSubmit",
    "PreToolUse",
    "PostToolUse",
    "PostToolUseFailure",
    "Notification",
    "Stop",
    "SubagentStop",
];

pub fn claude_dir() -> PathBuf {
    if let Ok(p) = std::env::var("CLAUDE_CONFIG_DIR") {
        return p.into();
    }
    crate::home_dir().join(".claude")
}

fn settings_file() -> PathBuf {
    claude_dir().join("settings.json")
}

/// The hook command pointing at this binary (or the AppImage it runs from).
fn command() -> String {
    format!("\"{}\" hook", crate::app_path().display())
}

/// Ours = this app's hook, current (`... femmesoul ... hook`) or the old node script.
fn is_ours(h: &Value) -> bool {
    let Some(cmd) = h["command"].as_str() else { return false };
    let lower = cmd.to_lowercase();
    lower.contains("femmesoul") && (lower.trim_end().ends_with(" hook") || lower.contains("emit.mjs"))
}

fn read() -> Result<Value, String> {
    let file = settings_file();
    if !file.exists() {
        return Ok(json!({}));
    }
    let text = std::fs::read_to_string(&file).map_err(|e| e.to_string())?;
    if text.trim().is_empty() {
        return Ok(json!({}));
    }
    // Never overwrite a settings file we can't parse
    serde_json::from_str(&text).map_err(|e| format!("{}: {e}", file.display()))
}

fn write(settings: &Value) -> Result<(), String> {
    let file = settings_file();
    std::fs::create_dir_all(claude_dir()).map_err(|e| e.to_string())?;
    let backup = claude_dir().join("settings.json.bak-femmesoul");
    if file.exists() && !backup.exists() {
        let _ = std::fs::copy(&file, &backup);
    }
    let text = serde_json::to_string_pretty(settings).map_err(|e| e.to_string())? + "\n";
    std::fs::write(&file, text).map_err(|e| e.to_string())
}

/// Commands of our hooks currently registered, per event.
fn our_commands(settings: &Value) -> Vec<(String, String)> {
    let mut out = vec![];
    for &event in ALL_EVENTS {
        for group in settings["hooks"][event].as_array().into_iter().flatten() {
            for h in group["hooks"].as_array().into_iter().flatten() {
                if is_ours(h) {
                    out.push((event.to_string(), h["command"].as_str().unwrap_or("").to_string()));
                }
            }
        }
    }
    out
}

pub fn installed() -> bool {
    read().map(|s| !our_commands(&s).is_empty()).unwrap_or(false)
}

/// Add (enable = true) or remove our hooks.
pub fn set(enable: bool) -> Result<(), String> {
    let mut settings = read()?;
    if !settings.is_object() {
        return Err("Claude Code settings.json is not a JSON object".into());
    }
    if !settings["hooks"].is_object() {
        settings["hooks"] = json!({});
    }
    let cmd = command();
    let hooks = settings["hooks"].as_object_mut().unwrap();
    for &event in ALL_EVENTS {
        let mut groups: Vec<Value> = hooks
            .get(event)
            .and_then(|g| g.as_array())
            .cloned()
            .unwrap_or_default()
            .into_iter()
            .filter_map(|mut g| {
                let kept: Vec<Value> = g["hooks"]
                    .as_array()
                    .cloned()
                    .unwrap_or_default()
                    .into_iter()
                    .filter(|h| !is_ours(h))
                    .collect();
                if kept.is_empty() {
                    return None;
                }
                g["hooks"] = Value::Array(kept);
                Some(g)
            })
            .collect();
        if enable && EVENTS.contains(&event) {
            groups.push(json!({ "hooks": [{ "type": "command", "command": cmd, "timeout": 5 }] }));
        }
        if groups.is_empty() {
            hooks.remove(event);
        } else {
            hooks.insert(event.to_string(), Value::Array(groups));
        }
    }
    if hooks.is_empty() {
        settings.as_object_mut().unwrap().remove("hooks");
    }
    write(&settings)
}

/// On startup: if our hooks are registered but point elsewhere (app moved, AppImage
/// updated, old node script), re-point them at this binary.
pub fn refresh() {
    let Ok(settings) = read() else { return };
    let current = our_commands(&settings);
    if current.is_empty() {
        return;
    }
    let cmd = command();
    let up_to_date = current.len() == EVENTS.len() && current.iter().all(|(_, c)| *c == cmd);
    if !up_to_date {
        if let Err(e) = set(true) {
            eprintln!("femmeSoul: cannot update Claude Code hooks: {e}");
        }
    }
}
