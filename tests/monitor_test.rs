use std::path::PathBuf;
use vcache_controller::monitor::find_process_by_path;
use vcache_controller::process::ProcessInfo;

fn make_proc(pid: u32, name: &str, path: Option<&str>) -> ProcessInfo {
    ProcessInfo {
        pid,
        name: name.to_string(),
        path: path.map(PathBuf::from),
        has_window: true,
    }
}

#[test]
fn test_match_by_full_path() {
    let procs = vec![
        make_proc(100, "game.exe", Some(r"C:\Games\GameA\game.exe")),
        make_proc(200, "game.exe", Some(r"C:\Games\GameB\game.exe")),
    ];
    let result = find_process_by_path(
        &procs,
        "game.exe",
        &PathBuf::from(r"C:\Games\GameB\game.exe"),
    );
    assert!(result.is_some());
    assert_eq!(result.unwrap().pid, 200);
}

#[test]
fn test_fallback_to_name_when_path_unavailable() {
    let procs = vec![make_proc(100, "game.exe", None)];
    let result = find_process_by_path(
        &procs,
        "game.exe",
        &PathBuf::from(r"C:\Games\game.exe"),
    );
    assert!(result.is_some());
    assert_eq!(result.unwrap().pid, 100);
}

#[test]
fn test_no_match() {
    let procs = vec![make_proc(100, "other.exe", Some(r"C:\other.exe"))];
    let result = find_process_by_path(
        &procs,
        "game.exe",
        &PathBuf::from(r"C:\Games\game.exe"),
    );
    assert!(result.is_none());
}

#[test]
fn test_path_match_case_insensitive() {
    let procs = vec![make_proc(100, "Game.exe", Some(r"C:\GAMES\GAME.EXE"))];
    let result = find_process_by_path(
        &procs,
        "Game.exe",
        &PathBuf::from(r"C:\Games\game.exe"),
    );
    assert!(result.is_some());
}
