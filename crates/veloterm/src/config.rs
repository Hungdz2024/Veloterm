use serde::{Deserialize, Serialize};
use std::fs;
use std::path::PathBuf;

#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(default)]
pub struct AppConfig {
    pub language: String,
    pub default_shell: String,
    pub startup_dir: String,
    pub effect: String,
    pub opacity: f32,
    pub tint_color: String,
    pub font_family: String,
    pub font_size: u16,
    pub line_height: f32,
    pub cursor_style: String,
    pub cursor_blink: bool,
    pub theme: String,
    pub global_hotkey: String,
    pub hide_to_tray_on_close: bool,
    pub copy_on_select: bool,
    pub custom_prompt: bool,
    pub scrollback: u32,
}

impl Default for AppConfig {
    fn default() -> Self {
        Self {
            language: "vi".to_string(),
            default_shell: "pwsh".to_string(),
            startup_dir: String::new(),
            effect: "none".to_string(),
            opacity: 1.0,
            tint_color: "#18181c".to_string(),
            font_family: "'Cascadia Code', 'JetBrains Mono', 'Consolas', 'Courier New', monospace"
                .to_string(),
            font_size: 14,
            line_height: 1.25,
            cursor_style: "block".to_string(),
            cursor_blink: true,
            theme: "velvet_dark".to_string(),
            global_hotkey: "Alt+T".to_string(),
            hide_to_tray_on_close: true,
            copy_on_select: false,
            custom_prompt: true,
            scrollback: 10000,
        }
    }
}

impl AppConfig {
    pub fn config_path() -> PathBuf {
        let base = dirs::config_dir().unwrap_or_else(|| PathBuf::from("."));
        base.join("VeloTerm").join("config.toml")
    }

    pub fn load() -> Self {
        let path = Self::config_path();
        if let Ok(content) = fs::read_to_string(&path) {
            if let Ok(cfg) = toml::from_str::<AppConfig>(&content) {
                return cfg;
            }
        }
        let default = Self::default();
        let _ = default.save();
        default
    }

    pub fn save(&self) -> Result<(), String> {
        let path = Self::config_path();
        if let Some(parent) = path.parent() {
            fs::create_dir_all(parent).map_err(|e| e.to_string())?;
        }
        let toml_str = toml::to_string_pretty(self).map_err(|e| e.to_string())?;
        fs::write(&path, toml_str).map_err(|e| e.to_string())
    }

    pub fn resolved_startup_dir(&self) -> PathBuf {
        let trimmed = self.startup_dir.trim();
        if !trimmed.is_empty() {
            let p = PathBuf::from(trimmed);
            if p.exists() && p.is_dir() {
                return p;
            }
        }
        if let Some(home) = dirs::home_dir() {
            if home.exists() {
                return home;
            }
        }
        if let Ok(profile) = std::env::var("USERPROFILE") {
            let p = PathBuf::from(profile);
            if p.exists() {
                return p;
            }
        }
        PathBuf::from("C:\\")
    }
}
