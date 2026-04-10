use chrono::Utc;
use std::path::PathBuf;
use vcache_controller::config::{AppConfig, RegisteredApp};

#[test]
fn test_default_config() {
    let config = AppConfig::default();
    assert!(config.apps.is_empty());
    assert_eq!(config.settings.process_scan_interval_ms, 2000);
    assert!(!config.settings.start_with_windows);
    assert!(config.settings.show_notifications);
}

#[test]
fn test_add_app() {
    let mut config = AppConfig::default();
    let app = RegisteredApp {
        name: "game.exe".to_string(),
        path: PathBuf::from(r"C:\Games\game.exe"),
        last_used: Utc::now(),
    };
    config.add_app(app);
    assert_eq!(config.apps.len(), 1);
    assert_eq!(config.apps[0].name, "game.exe");
}

#[test]
fn test_no_app_limit() {
    let mut config = AppConfig::default();
    for i in 0..20 {
        config.add_app(RegisteredApp {
            name: format!("game{}.exe", i),
            path: PathBuf::from(format!(r"C:\Games\game{}.exe", i)),
            last_used: Utc::now(),
        });
    }
    assert_eq!(config.apps.len(), 20);
}

#[test]
fn test_move_app_up() {
    let mut config = AppConfig::default();
    for name in &["a.exe", "b.exe", "c.exe"] {
        config.add_app(RegisteredApp {
            name: name.to_string(),
            path: PathBuf::from(format!(r"C:\{}", name)),
            last_used: Utc::now(),
        });
    }
    config.move_app_up(1);
    assert_eq!(config.apps[0].name, "b.exe");
    assert_eq!(config.apps[1].name, "a.exe");
}

#[test]
fn test_move_app_down() {
    let mut config = AppConfig::default();
    for name in &["a.exe", "b.exe", "c.exe"] {
        config.add_app(RegisteredApp {
            name: name.to_string(),
            path: PathBuf::from(format!(r"C:\{}", name)),
            last_used: Utc::now(),
        });
    }
    config.move_app_down(0);
    assert_eq!(config.apps[0].name, "b.exe");
    assert_eq!(config.apps[1].name, "a.exe");
}

#[test]
fn test_move_app_up_at_top_noop() {
    let mut config = AppConfig::default();
    for name in &["a.exe", "b.exe"] {
        config.add_app(RegisteredApp {
            name: name.to_string(),
            path: PathBuf::from(format!(r"C:\{}", name)),
            last_used: Utc::now(),
        });
    }
    config.move_app_up(0);
    assert_eq!(config.apps[0].name, "a.exe");
}

#[test]
fn test_add_duplicate_app_updates_existing() {
    let mut config = AppConfig::default();
    config.add_app(RegisteredApp {
        name: "game.exe".to_string(),
        path: PathBuf::from(r"C:\Games\game.exe"),
        last_used: Utc::now() - chrono::Duration::hours(1),
    });
    config.add_app(RegisteredApp {
        name: "game.exe".to_string(),
        path: PathBuf::from(r"D:\Other\game.exe"),
        last_used: Utc::now(),
    });
    assert_eq!(config.apps.len(), 1);
    assert_eq!(config.apps[0].path, PathBuf::from(r"D:\Other\game.exe"));
}

#[test]
fn test_remove_app_cleans_up() {
    let mut config = AppConfig::default();
    config.add_app(RegisteredApp {
        name: "game.exe".to_string(),
        path: PathBuf::from(r"C:\Games\game.exe"),
        last_used: Utc::now(),
    });
    config.remove_app("game.exe");
    assert!(config.apps.is_empty());
}

#[test]
fn test_remove_app() {
    let mut config = AppConfig::default();
    config.add_app(RegisteredApp {
        name: "game.exe".to_string(),
        path: PathBuf::from(r"C:\Games\game.exe"),
        last_used: Utc::now(),
    });
    config.remove_app("game.exe");
    assert!(config.apps.is_empty());
}

#[test]
fn test_serialize_deserialize_roundtrip() {
    let mut config = AppConfig::default();
    config.cpu.detected_model = Some("AMD Ryzen 7 9800X3D".to_string());
    config.cpu.vcache_core_mask = 0xFF;
    config.add_app(RegisteredApp {
        name: "game.exe".to_string(),
        path: PathBuf::from(r"C:\Games\game.exe"),
        last_used: Utc::now(),
    });
    let json = serde_json::to_string_pretty(&config).unwrap();
    let deserialized: AppConfig = serde_json::from_str(&json).unwrap();
    assert_eq!(deserialized.apps.len(), 1);
    assert_eq!(deserialized.cpu.vcache_core_mask, 0xFF);
}
