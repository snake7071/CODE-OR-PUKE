//! User settings: ~/.config/femmesoul/settings.json, edited from the tray's settings window.

use serde::{Deserialize, Serialize};
use std::collections::BTreeMap;
use std::sync::Mutex;

/// Overlay size at scale 1.0 (logical px)
pub const BASE_W: f64 = 260.0;
pub const BASE_H: f64 = 320.0;

pub const CORNERS: &[&str] = &["top-left", "top-right", "bottom-left", "bottom-right"];
pub const DEFAULT_CORNER: &str = "bottom-right";

#[derive(Debug, Clone, Serialize, Deserialize, PartialEq)]
#[serde(default, rename_all = "camelCase")]
pub struct Settings {
    /// UI language code (see src/i18n.ts)
    pub language: String,
    /// Overlay size multiplier
    pub scale: f64,
    pub opacity: f64,
    /// emotion -> file name in the assets folder; missing = <emotion>.<ext>
    pub emotions: BTreeMap<String, String>,
    pub min_hold_ms: u64,
    pub error_hold_ms: u64,
    pub done_to_idle_s: f64,
    pub idle_to_sleepy_min: f64,
    /// Start the overlay when a Claude Code session starts (via the SessionStart hook)
    pub launch_with_claude: bool,
    /// Where "move to corner" sends the overlay: top-left, top-right, bottom-left, bottom-right
    pub corner: String,
}

impl Default for Settings {
    fn default() -> Self {
        Settings {
            language: "en".into(),
            scale: 1.0,
            opacity: 1.0,
            emotions: BTreeMap::new(),
            min_hold_ms: 800,
            error_hold_ms: 3000,
            done_to_idle_s: 10.0,
            idle_to_sleepy_min: 5.0,
            launch_with_claude: true,
            corner: DEFAULT_CORNER.into(),
        }
    }
}

impl Settings {
    fn sanitized(mut self) -> Self {
        if !crate::i18n::LANGS.contains(&self.language.as_str()) {
            self.language = "en".into();
        }
        self.scale = self.scale.clamp(0.4, 3.0);
        self.opacity = self.opacity.clamp(0.15, 1.0);
        self.min_hold_ms = self.min_hold_ms.min(10_000);
        self.error_hold_ms = self.error_hold_ms.min(60_000);
        self.done_to_idle_s = self.done_to_idle_s.clamp(0.0, 3600.0);
        self.idle_to_sleepy_min = self.idle_to_sleepy_min.clamp(0.1, 24.0 * 60.0);
        if !CORNERS.contains(&self.corner.as_str()) {
            self.corner = DEFAULT_CORNER.into();
        }
        self.emotions.retain(|_, f| !f.is_empty() && !f.contains('/') && !f.contains(".."));
        self
    }

    /// Overlay size in logical px
    pub fn size(&self) -> (i32, i32) {
        ((BASE_W * self.scale).round() as i32, (BASE_H * self.scale).round() as i32)
    }
}

/// True until settings have been saved once (first launch).
pub fn is_first_run() -> bool {
    !path().exists()
}

static CURRENT: Mutex<Option<Settings>> = Mutex::new(None);

fn path() -> std::path::PathBuf {
    crate::config_dir().join("settings.json")
}

pub fn get() -> Settings {
    let mut cur = CURRENT.lock().unwrap();
    if cur.is_none() {
        let loaded = std::fs::read_to_string(path())
            .ok()
            .and_then(|t| serde_json::from_str::<Settings>(&t).ok())
            .unwrap_or_default()
            .sanitized();
        *cur = Some(loaded);
    }
    cur.clone().unwrap()
}

/// Store new settings; returns the sanitized value actually saved.
pub fn set(s: Settings) -> Settings {
    let s = s.sanitized();
    let _ = std::fs::create_dir_all(crate::config_dir());
    if let Ok(text) = serde_json::to_string_pretty(&s) {
        let _ = std::fs::write(path(), text);
    }
    *CURRENT.lock().unwrap() = Some(s.clone());
    s
}
