//! Cross-platform session persistence stored as JSON in the user's config directory.

use std::path::PathBuf;

use serde::{Deserialize, Serialize};

use crate::app::{LayoutMode, Settings, Tab};
use crate::output_format::{OutputFormat, OutputPrettyOptions};

#[derive(Clone, Serialize, Deserialize)]
#[serde(default)]
pub struct Persisted {
    pub template: String,
    pub input: String,
    pub template_path: Option<PathBuf>,
    pub input_path: Option<PathBuf>,
    pub output_path: Option<PathBuf>,
    pub recent: Vec<PathBuf>,
    pub settings: Settings,
    pub output_format: OutputFormat,
    pub output_pretty: OutputPrettyOptions,
    pub theme_dark: bool,
    pub font_scale: f32,
    pub wrap: bool,
    pub tab: Tab,
    pub layout: LayoutMode,
}

impl Default for Persisted {
    fn default() -> Self {
        Persisted {
            template: String::new(),
            input: String::new(),
            template_path: None,
            input_path: None,
            output_path: None,
            recent: Vec::new(),
            settings: Settings::default(),
            output_format: OutputFormat::Txt,
            output_pretty: OutputPrettyOptions::default(),
            theme_dark: true,
            font_scale: 1.0,
            wrap: true,
            tab: Tab::Template,
            layout: LayoutMode::Pipeline,
        }
    }
}

pub fn session_path() -> Option<PathBuf> {
    #[cfg(target_os = "windows")]
    {
        std::env::var_os("APPDATA")
            .map(PathBuf::from)
            .map(|p| p.join("liquid-gui").join("session.json"))
    }
    #[cfg(target_os = "macos")]
    {
        std::env::var_os("HOME")
            .map(PathBuf::from)
            .map(|p| {
                p.join("Library")
                    .join("Application Support")
                    .join("liquid-gui")
                    .join("session.json")
            })
    }
    #[cfg(not(any(target_os = "windows", target_os = "macos")))]
    {
        if let Some(xdg) = std::env::var_os("XDG_CONFIG_HOME") {
            let p = PathBuf::from(xdg);
            if !p.as_os_str().is_empty() {
                return Some(p.join("liquid-gui").join("session.json"));
            }
        }
        std::env::var_os("HOME")
            .map(PathBuf::from)
            .map(|p| p.join(".config").join("liquid-gui").join("session.json"))
    }
}

pub fn load() -> Persisted {
    let Some(path) = session_path() else {
        return Persisted::default();
    };
    let Ok(bytes) = std::fs::read_to_string(path) else {
        return Persisted::default();
    };
    serde_json::from_str(&bytes).unwrap_or_default()
}

pub fn save(state: &Persisted) {
    let Some(path) = session_path() else {
        return;
    };
    if let Some(parent) = path.parent() {
        let _ = std::fs::create_dir_all(parent);
    }
    if let Ok(json) = serde_json::to_string_pretty(state) {
        let _ = std::fs::write(path, json);
    }
}
