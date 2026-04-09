use std::path::PathBuf;

// Re-use the ProcessInfo struct - it's already in the lib
use vcache_controller::process::ProcessInfo;
use vcache_controller::process_filter::ProcessFilter;

fn make_proc(name: &str, has_window: bool) -> ProcessInfo {
    ProcessInfo {
        pid: 1,
        name: name.to_string(),
        path: Some(PathBuf::from(format!(r"C:\{}", name))),
        has_window,
    }
}

#[test]
fn test_system_processes_are_hidden() {
    let procs = vec![
        make_proc("svchost.exe", false),
        make_proc("csrss.exe", false),
        make_proc("game.exe", true),
    ];
    let filtered = ProcessFilter::apply(&procs, "");
    assert_eq!(filtered.len(), 1);
    assert_eq!(filtered[0].name, "game.exe");
}

#[test]
fn test_text_filter() {
    let procs = vec![
        make_proc("game.exe", true),
        make_proc("chrome.exe", true),
        make_proc("gamehelper.exe", true),
    ];
    let filtered = ProcessFilter::apply(&procs, "game");
    assert_eq!(filtered.len(), 2);
    assert!(filtered.iter().all(|p| p.name.contains("game")));
}

#[test]
fn test_windowed_processes_first() {
    let procs = vec![
        make_proc("background.exe", false),
        make_proc("game.exe", true),
    ];
    let filtered = ProcessFilter::apply(&procs, "");
    assert_eq!(filtered[0].name, "game.exe");
}

#[test]
fn test_empty_filter_shows_all_non_system() {
    let procs = vec![
        make_proc("game.exe", true),
        make_proc("discord.exe", true),
        make_proc("lsass.exe", false),
    ];
    let filtered = ProcessFilter::apply(&procs, "");
    assert_eq!(filtered.len(), 2);
}
