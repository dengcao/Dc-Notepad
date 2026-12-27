//! Dc-Notepad — persistent settings, recent files, and session model.
//! Author: 邓振华（网名：邓草） | Website: http://d.5300.cn
//! GitHub: https://github.com/dengcao/Dc-Notepad | Gitee: https://gitee.com/dengzhenhua/Dc-Notepad

use crate::encoding::{LineEnding, TextEncoding};
use crate::i18n::Lang;
use serde::{Deserialize, Serialize};
use std::fs;
use std::path::PathBuf;

pub const MAX_RECENT: usize = 15;

#[derive(Clone, Debug, Serialize, Deserialize)]
#[serde(default)]
pub struct Settings {
    pub lang: Lang,
    pub theme: String,
    pub editor_font_size: f32,
    pub tab_size: usize,
    pub use_spaces: bool,
    pub word_wrap: bool,
    pub show_all_chars: bool,
    pub indent_guide: bool,
    pub doc_map: bool,
    pub monitoring: bool,
    pub sync_v: bool,
    pub sync_h: bool,
    pub show_line_numbers: bool,
    pub highlight_current_line: bool,
    pub auto_indent: bool,
    pub bracket_match: bool,
    pub restore_session: bool,
    pub always_on_top: bool,
    pub show_toolbar: bool,
    pub show_status_bar: bool,
    pub recent_files: Vec<String>,
    pub last_dir: Option<String>,
    pub run_history: Vec<String>,
}

impl Default for Settings {
    fn default() -> Self {
        Self {
            lang: Lang::Zh,
            theme: "classic".to_string(),
            editor_font_size: 15.0,
            tab_size: 4,
            use_spaces: false,
            word_wrap: false,
            show_all_chars: false,
            indent_guide: true,
            doc_map: false,
            monitoring: false,
            sync_v: false,
            sync_h: false,
            show_line_numbers: true,
            highlight_current_line: true,
            auto_indent: true,
            bracket_match: true,
            restore_session: true,
            always_on_top: false,
            show_toolbar: true,
            show_status_bar: true,
            recent_files: Vec::new(),
            last_dir: None,
            run_history: Vec::new(),
        }
    }
}

impl Settings {
    pub fn touch_recent(&mut self, path: &str) {
        self.recent_files.retain(|p| p != path);
        self.recent_files.insert(0, path.to_string());
        self.recent_files.truncate(MAX_RECENT);
    }
}

#[derive(Clone, Debug, Serialize, Deserialize)]
pub struct SessionDoc {
    pub path: Option<String>,
    pub title: String,
    pub backup: Option<String>,
    pub encoding: TextEncoding,
    pub eol: LineEnding,
    pub syntax: String,
}

#[derive(Clone, Debug, Default, Serialize, Deserialize)]
pub struct SessionFile {
    pub docs: Vec<SessionDoc>,
    pub active: usize,
}

/// Data directory: `DC_NOTEPAD_HOME` overrides the per-OS default.
pub fn data_dir() -> PathBuf {
    if let Ok(custom) = std::env::var("DC_NOTEPAD_HOME") {
        if !custom.trim().is_empty() {
            return PathBuf::from(custom);
        }
    }
    #[cfg(target_os = "windows")]
    {
        if let Ok(appdata) = std::env::var("APPDATA") {
            return PathBuf::from(appdata).join("Dc-Notepad");
        }
    }
    #[cfg(target_os = "macos")]
    {
        if let Ok(home) = std::env::var("HOME") {
            return PathBuf::from(home).join("Library/Application Support/Dc-Notepad");
        }
    }
    #[cfg(all(unix, not(target_os = "macos")))]
    {
        if let Ok(xdg) = std::env::var("XDG_CONFIG_HOME") {
            if !xdg.is_empty() {
                return PathBuf::from(xdg).join("Dc-Notepad");
            }
        }
        if let Ok(home) = std::env::var("HOME") {
            return PathBuf::from(home).join(".config/Dc-Notepad");
        }
    }
    PathBuf::from(".dc-notepad")
}

pub fn config_path() -> PathBuf {
    data_dir().join("config.json")
}

pub fn session_path() -> PathBuf {
    data_dir().join("session.json")
}

pub fn backups_dir() -> PathBuf {
    data_dir().join("backups")
}

pub fn load_settings() -> Settings {
    fs::read_to_string(config_path())
        .ok()
        .and_then(|s| serde_json::from_str(&s).ok())
        .unwrap_or_default()
}

pub fn save_settings(settings: &Settings) {
    let path = config_path();
    if let Some(parent) = path.parent() {
        let _ = fs::create_dir_all(parent);
    }
    if let Ok(json) = serde_json::to_string_pretty(settings) {
        let _ = fs::write(path, json);
    }
}

pub fn load_session() -> Option<SessionFile> {
    let raw = fs::read_to_string(session_path()).ok()?;
    serde_json::from_str(&raw).ok()
}

pub fn save_session(session: &SessionFile) {
    let path = session_path();
    if let Some(parent) = path.parent() {
        let _ = fs::create_dir_all(parent);
    }
    if let Ok(json) = serde_json::to_string_pretty(session) {
        let _ = fs::write(path, json);
    }
}
