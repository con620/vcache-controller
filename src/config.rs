use crate::i18n::Locale;
use chrono::{DateTime, Utc};
use serde::{Deserialize, Serialize};
use std::path::PathBuf;

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct AppConfig {
    pub cpu: CpuConfig,
    pub apps: Vec<RegisteredApp>,
    pub settings: Settings,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct CpuConfig {
    pub detected_model: Option<String>,
    pub vcache_core_mask: u64,
    pub manual_override: bool,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct RegisteredApp {
    pub name: String,
    pub path: PathBuf,
    pub last_used: DateTime<Utc>,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct Settings {
    pub start_with_windows: bool,
    pub show_notifications: bool,
    pub process_scan_interval_ms: u64,
    #[serde(default)]
    pub locale: Option<Locale>,
}

impl Default for AppConfig {
    fn default() -> Self {
        Self {
            cpu: CpuConfig {
                detected_model: None,
                vcache_core_mask: 0,
                manual_override: false,
            },
            apps: Vec::new(),
            settings: Settings {
                start_with_windows: false,
                show_notifications: true,
                process_scan_interval_ms: 2000,
                locale: None,
            },
        }
    }
}

impl AppConfig {
    pub fn add_app(&mut self, app: RegisteredApp) {
        if let Some(existing) = self.apps.iter_mut().find(|a| a.name == app.name) {
            existing.path = app.path;
            existing.last_used = app.last_used;
            return;
        }
        self.apps.push(app);
    }

    pub fn remove_app(&mut self, name: &str) {
        self.apps.retain(|a| a.name != name);
    }

    pub fn move_app_up(&mut self, index: usize) {
        if index > 0 && index < self.apps.len() {
            self.apps.swap(index, index - 1);
        }
    }

    pub fn move_app_down(&mut self, index: usize) {
        if index + 1 < self.apps.len() {
            self.apps.swap(index, index + 1);
        }
    }

    pub fn config_dir() -> PathBuf {
        let appdata = std::env::var("APPDATA").unwrap_or_else(|_| ".".to_string());
        PathBuf::from(appdata).join("vcache-controller")
    }

    pub fn config_path() -> PathBuf {
        Self::config_dir().join("config.json")
    }

    pub fn load() -> Self {
        let path = Self::config_path();
        if path.exists() {
            match std::fs::read_to_string(&path) {
                Ok(json) => serde_json::from_str(&json).unwrap_or_default(),
                Err(_) => Self::default(),
            }
        } else {
            Self::default()
        }
    }

    pub fn save(&self) -> Result<(), Box<dyn std::error::Error>> {
        let dir = Self::config_dir();
        std::fs::create_dir_all(&dir)?;
        let json = serde_json::to_string_pretty(self)?;
        std::fs::write(Self::config_path(), json)?;
        Ok(())
    }
}
