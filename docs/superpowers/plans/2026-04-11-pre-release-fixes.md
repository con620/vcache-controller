# Pre-Release Fixes Implementation Plan

> **For agentic workers:** REQUIRED SUB-SKILL: Use superpowers:subagent-driven-development (recommended) or superpowers:executing-plans to implement this plan task-by-task. Steps use checkbox (`- [ ]`) syntax for tracking.

**Goal:** Fix all blockers and high-priority issues identified in the code review before public release.

**Architecture:** 9 tasks covering 3 blockers (dual-CCD V-Cache detection, tray integration, path-based process matching), 3 high-priority items (affinity restore, CI pipeline, README admin explanation), and 3 polish items (supported CPUs, Cargo.toml metadata, README user guidance). Each task is independent and can be committed separately.

**Tech Stack:** Rust, Windows Win32 API, egui/eframe, tray-icon, GitHub Actions

---

## File Structure

| File | Action | Responsibility |
|------|--------|---------------|
| `src/cpu_topology.rs` | Modify | Fix dual-CCD V-Cache mask detection using per-core CPUID |
| `src/process.rs` | Modify | Add `get_affinity` + `save_original_affinity` support, add `get_process_path` public |
| `src/monitor.rs` | Modify | Path-based process matching, store original affinity per PID |
| `src/main.rs` | Modify | Integrate system tray into eframe event loop |
| `src/tray.rs` | Modify | Accept locale, use i18n strings |
| `src/ui.rs` | Modify | Communicate tray events, expose visibility toggle |
| `README.md` | Modify | Fix claims, add admin explanation, update CPU list, add user guidance |
| `Cargo.toml` | Modify | Add metadata fields |
| `.github/workflows/build.yml` | Modify | Add test, fmt, clippy steps |
| `src/autostart.rs` | Modify | Fix clippy warnings |
| `src/i18n.rs` | Modify | Fix clippy warnings |
| `tests/monitor_test.rs` | Create | Tests for path-based matching and affinity restore |
| `tests/cpu_topology_test.rs` | Create | Tests for dual-CCD mask logic |

---

### Task 1: Fix dual-CCD V-Cache core mask detection

**Problem:** `cpu_topology.rs:37` sets mask for ALL cores on any X3D CPU. On 7950X3D/9950X3D (dual-CCD, 16 cores), only CCD0 (8 cores) has V-Cache. The current code applies V-Cache mask to all 16 cores, which defeats the purpose.

**Approach:** On dual-CCD X3D CPUs (7950X3D, 9950X3D, 9850X3D), V-Cache is always on CCD0 (cores 0-7, logical 0-15 with HT). Single-CCD X3D (7800X3D, 9800X3D) have all cores with V-Cache. We detect CCD count by total core count: 8 physical cores = single CCD, 16 physical cores = dual CCD.

**Files:**
- Modify: `src/cpu_topology.rs`
- Create: `tests/cpu_topology_test.rs`

- [ ] **Step 1: Write tests for V-Cache mask logic**

Create `tests/cpu_topology_test.rs`:

```rust
use vcache_controller::cpu_topology::compute_vcache_mask;

#[test]
fn test_single_ccd_8_core_x3d() {
    // 7800X3D / 9800X3D: 8 physical cores, 16 logical (HT), all V-Cache
    let mask = compute_vcache_mask(true, 16);
    assert_eq!(mask, 0xFFFF); // all 16 logical cores
}

#[test]
fn test_dual_ccd_16_core_x3d() {
    // 7950X3D / 9950X3D: 16 physical, 32 logical, V-Cache on CCD0 only (cores 0-15)
    let mask = compute_vcache_mask(true, 32);
    assert_eq!(mask, 0xFFFF); // first 16 logical cores (CCD0)
}

#[test]
fn test_dual_ccd_12_core_x3d() {
    // 9900X3D: 12 physical, 24 logical, V-Cache on CCD0 (cores 0-11)
    // CCD0 has 6 cores (12 logical), CCD1 has 6 cores (12 logical)
    let mask = compute_vcache_mask(true, 24);
    assert_eq!(mask, 0xFFF); // first 12 logical cores (CCD0)
}

#[test]
fn test_non_x3d_returns_zero() {
    let mask = compute_vcache_mask(false, 16);
    assert_eq!(mask, 0);
}

#[test]
fn test_single_ccd_6_core_x3d() {
    // Hypothetical 6-core X3D: 6 physical, 12 logical, all V-Cache
    let mask = compute_vcache_mask(true, 12);
    assert_eq!(mask, 0xFFF);
}
```

- [ ] **Step 2: Run tests to verify they fail**

Run: `cargo test --test cpu_topology_test`
Expected: FAIL — `compute_vcache_mask` does not exist yet

- [ ] **Step 3: Extract mask computation into a testable public function**

Modify `src/cpu_topology.rs` — add this public function and update `detect()` to call it:

```rust
/// Compute the V-Cache core mask.
///
/// On single-CCD X3D (8 physical cores / 16 logical), all cores have V-Cache.
/// On dual-CCD X3D (12+ physical cores / 24+ logical), only CCD0 has V-Cache.
/// CCD0 is always the first half of logical cores.
pub fn compute_vcache_mask(is_x3d: bool, total_logical_cores: u32) -> u64 {
    if !is_x3d {
        return 0;
    }

    // Single CCD: 16 or fewer logical cores — all have V-Cache
    // Dual CCD: more than 16 logical cores — only first half (CCD0) has V-Cache
    let vcache_cores = if total_logical_cores > 16 {
        total_logical_cores / 2
    } else {
        total_logical_cores
    };

    if vcache_cores >= 64 {
        u64::MAX
    } else {
        (1u64 << vcache_cores) - 1
    }
}
```

Update `detect()` to use it — replace lines 37-41:

```rust
        let vcache_mask = compute_vcache_mask(is_x3d, total_cores);
```

- [ ] **Step 4: Run tests to verify they pass**

Run: `cargo test --test cpu_topology_test`
Expected: ALL PASS

- [ ] **Step 5: Commit**

```bash
git add src/cpu_topology.rs tests/cpu_topology_test.rs
git commit -m "fix: correct V-Cache mask for dual-CCD X3D CPUs (7950X3D/9950X3D)

Single-CCD (<=16 logical cores) uses all cores.
Dual-CCD (>16 logical cores) restricts to CCD0 (first half)."
```

---

### Task 2: Fix process matching to use full path instead of exe name only

**Problem:** `monitor.rs:191` matches processes by exe name only. If two processes share the same exe name (e.g., `game.exe`), affinity may be applied to the wrong one. The `RegisteredApp` already stores the full path — we should use it.

**Files:**
- Modify: `src/monitor.rs`
- Modify: `src/config.rs` (no changes needed — path is already stored)
- Create: `tests/monitor_test.rs`

- [ ] **Step 1: Write tests for path-based matching**

Create `tests/monitor_test.rs`:

```rust
use std::path::PathBuf;
use vcache_controller::process::ProcessInfo;
use vcache_controller::monitor::find_process_by_path;

fn make_proc(pid: u32, name: &str, path: Option<&str>) -> ProcessInfo {
    ProcessInfo {
        pid,
        name: name.to_string(),
        path: path.map(|p| PathBuf::from(p)),
        has_window: true,
    }
}

#[test]
fn test_match_by_full_path() {
    let procs = vec![
        make_proc(100, "game.exe", Some(r"C:\Games\GameA\game.exe")),
        make_proc(200, "game.exe", Some(r"C:\Games\GameB\game.exe")),
    ];
    let result = find_process_by_path(&procs, "game.exe", &PathBuf::from(r"C:\Games\GameB\game.exe"));
    assert!(result.is_some());
    assert_eq!(result.unwrap().pid, 200);
}

#[test]
fn test_fallback_to_name_when_path_unavailable() {
    let procs = vec![
        make_proc(100, "game.exe", None),
    ];
    let result = find_process_by_path(&procs, "game.exe", &PathBuf::from(r"C:\Games\game.exe"));
    assert!(result.is_some());
    assert_eq!(result.unwrap().pid, 100);
}

#[test]
fn test_no_match() {
    let procs = vec![
        make_proc(100, "other.exe", Some(r"C:\other.exe")),
    ];
    let result = find_process_by_path(&procs, "game.exe", &PathBuf::from(r"C:\Games\game.exe"));
    assert!(result.is_none());
}

#[test]
fn test_path_match_case_insensitive() {
    let procs = vec![
        make_proc(100, "Game.exe", Some(r"C:\GAMES\GAME.EXE")),
    ];
    let result = find_process_by_path(&procs, "Game.exe", &PathBuf::from(r"C:\Games\game.exe"));
    assert!(result.is_some());
}
```

- [ ] **Step 2: Run tests to verify they fail**

Run: `cargo test --test monitor_test`
Expected: FAIL — `find_process_by_path` does not exist

- [ ] **Step 3: Implement path-based matching**

In `src/monitor.rs`, replace the private `find_process_by_name` with a public `find_process_by_path`:

```rust
/// Match process by full path (preferred) or fall back to exe name.
/// Path comparison is case-insensitive (Windows paths).
pub fn find_process_by_path<'a>(
    procs: &'a [ProcessInfo],
    exe_name: &str,
    registered_path: &std::path::Path,
) -> Option<&'a ProcessInfo> {
    let registered_lower = registered_path.to_string_lossy().to_lowercase();
    let name_lower = exe_name.to_lowercase();

    // First: try exact path match (case-insensitive)
    if let Some(p) = procs.iter().find(|p| {
        if let Some(ref path) = p.path {
            path.to_string_lossy().to_lowercase() == registered_lower
        } else {
            false
        }
    }) {
        return Some(p);
    }

    // Fallback: name-only match (for processes where path couldn't be read)
    procs.iter().find(|p| {
        p.path.is_none() && p.name.to_lowercase() == name_lower
    })
}
```

Update the `tick()` method (line 72) to pass the registered path:

```rust
            if let Some(proc) = find_process_by_path(&all_procs, &app.name, &app.path) {
```

Add `use std::path::Path;` if not already imported (already imported via `ProcessInfo`).

- [ ] **Step 4: Run tests to verify they pass**

Run: `cargo test --test monitor_test`
Expected: ALL PASS

- [ ] **Step 5: Run all tests**

Run: `cargo test`
Expected: ALL PASS

- [ ] **Step 6: Commit**

```bash
git add src/monitor.rs tests/monitor_test.rs
git commit -m "fix: match processes by full path instead of exe name only

Prevents applying affinity to wrong process when multiple
executables share the same filename."
```

---

### Task 3: Save and restore original process affinity

**Problem:** `process.rs:148` `reset_affinity` uses system mask instead of the process's original mask. If the user had custom affinity (e.g., via Process Lasso), it gets destroyed.

**Files:**
- Modify: `src/process.rs`
- Modify: `src/monitor.rs`

- [ ] **Step 1: Add `get_affinity` function to process.rs**

Add to the `win` module in `src/process.rs`, before `set_affinity`:

```rust
    pub fn get_affinity(pid: u32) -> Option<u64> {
        unsafe {
            let handle = OpenProcess(PROCESS_QUERY_INFORMATION, false, pid).ok()?;
            let mut process_mask: usize = 0;
            let mut system_mask: usize = 0;
            let result = GetProcessAffinityMask(handle, &mut process_mask, &mut system_mask);
            let _ = CloseHandle(handle);
            if result.is_ok() {
                Some(process_mask as u64)
            } else {
                None
            }
        }
    }
```

Add non-Windows stub:

```rust
#[cfg(not(target_os = "windows"))]
pub fn get_affinity(_pid: u32) -> Option<u64> { None }
```

- [ ] **Step 2: Update `reset_affinity` to accept an explicit mask**

Change `reset_affinity` signature in `src/process.rs`:

```rust
    pub fn reset_affinity(pid: u32, original_mask: Option<u64>) -> AffinityResult {
        unsafe {
            let handle = match OpenProcess(PROCESS_SET_INFORMATION | PROCESS_QUERY_INFORMATION, false, pid) {
                Ok(h) => h,
                Err(_) => return AffinityResult::ProcessNotFound,
            };

            let mask = match original_mask {
                Some(m) => m as usize,
                None => {
                    // Fallback: use system mask
                    let mut _process_mask: usize = 0;
                    let mut system_mask: usize = 0;
                    let _ = GetProcessAffinityMask(handle, &mut _process_mask, &mut system_mask);
                    system_mask
                }
            };

            let result = SetProcessAffinityMask(handle, mask);
            let _ = CloseHandle(handle);

            if result.is_ok() {
                info!("Reset affinity for PID {} to 0x{:X}", pid, mask);
                AffinityResult::Success
            } else {
                AffinityResult::Failed
            }
        }
    }
```

Update non-Windows stub:

```rust
#[cfg(not(target_os = "windows"))]
pub fn reset_affinity(_pid: u32, _original_mask: Option<u64>) -> AffinityResult { AffinityResult::Failed }
```

- [ ] **Step 3: Store original affinity in ActiveApp and update Monitor**

In `src/monitor.rs`, add `original_mask` to `ActiveApp`:

```rust
#[derive(Debug, Clone)]
pub struct ActiveApp {
    pub name: String,
    pub pid: u32,
    pub is_vcache_applied: bool,
    pub original_mask: Option<u64>,
}
```

Update the `tick()` method where `ActiveApp` is created (around line 74):

```rust
                let original_mask = process::get_affinity(proc.pid);
                self.active_apps.insert(
                    app.name.clone(),
                    ActiveApp {
                        name: app.name.clone(),
                        pid: proc.pid,
                        is_vcache_applied: false,
                        original_mask,
                    },
                );
```

Update all `reset_affinity` calls to pass `original_mask`:

In `pause()` (line 49):
```rust
                let _ = process::reset_affinity(app.pid, app.original_mask);
```

In `switch_priority()` (line 146):
```rust
                let _ = process::reset_affinity(app.pid, app.original_mask);
```

In `release_all()` (line 172):
```rust
                let _ = process::reset_affinity(app.pid, app.original_mask);
```

- [ ] **Step 4: Run all tests**

Run: `cargo test`
Expected: ALL PASS

- [ ] **Step 5: Commit**

```bash
git add src/process.rs src/monitor.rs
git commit -m "fix: restore original process affinity instead of system default

Saves per-process affinity mask before applying V-Cache.
Restores the original mask on release, preserving user/Process Lasso settings."
```

---

### Task 4: Integrate system tray into main application

**Problem:** `tray.rs` defines `AppTray` but it's never instantiated in `main.rs` or `ui.rs`. README claims "runs in system tray" but this is not connected.

**Approach:** Create the tray in `main.rs` before `run_native`, and handle tray events inside `VCacheApp::update`. We need to pass a `MenuEvent` receiver into the app.

**Files:**
- Modify: `src/main.rs`
- Modify: `src/ui.rs`
- Modify: `src/tray.rs`

- [ ] **Step 1: Update tray.rs to use i18n locale**

Replace the hardcoded Japanese strings in `AppTray::new` to accept a `Locale`:

```rust
use crate::i18n::{Locale, T};
use tray_icon::menu::{Menu, MenuEvent, MenuId, MenuItem, PredefinedMenuItem, CheckMenuItem};
use tray_icon::{TrayIcon, TrayIconBuilder, Icon};

pub enum TrayAction {
    ShowWindow,
    ReleaseAll,
    ToggleAutostart,
    Quit,
}

pub struct AppTray {
    _tray: TrayIcon,
    pub show_window_id: MenuId,
    pub release_all_id: MenuId,
    pub autostart_id: MenuId,
    pub quit_id: MenuId,
}

impl AppTray {
    pub fn new(autostart_checked: bool, locale: Locale) -> Result<Self, Box<dyn std::error::Error>> {
        let menu = Menu::new();

        let show_window = MenuItem::new(T::tray_open_window(locale), true, None);
        let release_all = MenuItem::new(T::tray_release_all(locale), true, None);
        let autostart = CheckMenuItem::new(T::tray_autostart(locale), true, autostart_checked, None);
        let quit = MenuItem::new(T::tray_quit(locale), true, None);

        let show_window_id = show_window.id().clone();
        let release_all_id = release_all.id().clone();
        let autostart_id = autostart.id().clone();
        let quit_id = quit.id().clone();

        menu.append(&show_window)?;
        menu.append(&release_all)?;
        menu.append(&PredefinedMenuItem::separator())?;
        menu.append(&autostart)?;
        menu.append(&PredefinedMenuItem::separator())?;
        menu.append(&quit)?;

        let icon = create_idle_icon();

        let tray = TrayIconBuilder::new()
            .with_menu(Box::new(menu))
            .with_tooltip(T::tray_tooltip_idle(locale))
            .with_icon(icon)
            .build()?;

        Ok(Self {
            _tray: tray,
            show_window_id,
            release_all_id,
            autostart_id,
            quit_id,
        })
    }

    pub fn set_active(&mut self, active: bool, app_name: Option<&str>, locale: Locale) {
        let tooltip = if active {
            format!("{} {}", T::tray_tooltip_active(locale), app_name.unwrap_or(""))
        } else {
            T::tray_tooltip_idle(locale).to_string()
        };

        let icon = if active {
            create_active_icon()
        } else {
            create_idle_icon()
        };

        self._tray.set_tooltip(Some(&tooltip)).ok();
        self._tray.set_icon(Some(icon)).ok();
    }

    pub fn handle_event(&self, event: &MenuEvent) -> Option<TrayAction> {
        let id = event.id();
        if *id == self.show_window_id {
            Some(TrayAction::ShowWindow)
        } else if *id == self.release_all_id {
            Some(TrayAction::ReleaseAll)
        } else if *id == self.autostart_id {
            Some(TrayAction::ToggleAutostart)
        } else if *id == self.quit_id {
            Some(TrayAction::Quit)
        } else {
            None
        }
    }
}
```

(Keep `create_idle_icon` and `create_active_icon` unchanged.)

- [ ] **Step 2: Add tray to VCacheApp**

In `src/ui.rs`, add `tray` field to `VCacheApp`:

```rust
use crate::tray::{AppTray, TrayAction};
use tray_icon::menu::MenuEvent;
```

Add to `VCacheApp` struct:

```rust
pub struct VCacheApp {
    // ... existing fields ...
    pub tray: Option<AppTray>,
}
```

Update `VCacheApp::new`:

```rust
    pub fn new(topology: CpuTopology, config: AppConfig) -> Self {
        let show_first_run = config.cpu.detected_model.is_none();
        let notifier = Notifier::new(config.settings.show_notifications);
        let monitor = Monitor::new(topology.vcache_core_mask);
        let locale = config.settings.locale.unwrap_or_else(Locale::detect_system);
        let autostart = crate::autostart::is_autostart_enabled();
        let tray = AppTray::new(autostart, locale).ok();

        let mut app = Self {
            config,
            topology: topology.clone(),
            monitor,
            notifier,
            log_entries: Vec::new(),
            filter_text: String::new(),
            show_first_run,
            cached_processes: Vec::new(),
            last_process_refresh: std::time::Instant::now(),
            last_monitor_tick: std::time::Instant::now(),
            locale,
            tray,
        };
        app.add_log(&format!("{} - {} {}", T::log_started(app.locale), topology.model_name, T::log_detected(app.locale)));
        app
    }
```

- [ ] **Step 3: Handle tray events in update()**

Add tray event handling at the beginning of `update()`, after the style setup:

```rust
        // Handle tray menu events
        if let Ok(event) = MenuEvent::receiver().try_recv() {
            if let Some(ref tray) = self.tray {
                match tray.handle_event(&event) {
                    Some(TrayAction::ShowWindow) => {
                        ctx.send_viewport_cmd(egui::ViewportCommand::Focus);
                    }
                    Some(TrayAction::ReleaseAll) => {
                        if !self.monitor.paused {
                            toggle_pause = true;
                        }
                    }
                    Some(TrayAction::ToggleAutostart) => {
                        let current = crate::autostart::is_autostart_enabled();
                        crate::autostart::set_autostart(!current);
                    }
                    Some(TrayAction::Quit) => {
                        ctx.send_viewport_cmd(egui::ViewportCommand::Close);
                    }
                    None => {}
                }
            }
        }
```

- [ ] **Step 4: Update tray icon state after monitor tick**

After the monitor tick block and event handling, add:

```rust
        // Update tray icon state
        if let Some(ref mut tray) = self.tray {
            let is_active = self.monitor.current_vcache_app.is_some();
            tray.set_active(is_active, self.monitor.current_vcache_app.as_deref(), self.locale);
        }
```

- [ ] **Step 5: Build and verify**

Run: `cargo build 2>&1 | head -20`
Expected: Build succeeds

- [ ] **Step 6: Commit**

```bash
git add src/tray.rs src/ui.rs src/main.rs
git commit -m "feat: integrate system tray into application

Tray icon shows idle/active state, menu supports open window,
release V-Cache, toggle autostart, and quit. Uses i18n strings."
```

---

### Task 5: Fix clippy warnings in autostart.rs and i18n.rs

**Files:**
- Modify: `src/autostart.rs`
- Modify: `src/i18n.rs`

- [ ] **Step 1: Identify clippy warnings**

Run: `cargo clippy --all-targets -- -D warnings 2>&1`
Note the specific warnings.

- [ ] **Step 2: Fix autostart.rs**

Line 73 — `if` in `else` block should be `else if`:

Replace:
```rust
        } else {
            if RegDeleteValueW(key, &value_name).is_ok() {
```

With:
```rust
        } else if RegDeleteValueW(key, &value_name).is_ok() {
```

And adjust the closing braces accordingly. The full else branch becomes:

```rust
        } else if unsafe { RegDeleteValueW(key, &value_name) }.is_ok() {
            info!("Autostart disabled");
            true
        } else {
            warn!("Failed to delete autostart registry value");
            false
        }
```

Wait — the entire function body is inside an `unsafe` block, so the fix is simpler. Replace lines 73-81:

```rust
        } else if RegDeleteValueW(key, &value_name).is_ok() {
            info!("Autostart disabled");
            true
        } else {
            warn!("Failed to delete autostart registry value");
            false
        }
```

- [ ] **Step 3: Fix i18n.rs**

Line 54 — `Default` impl for `Locale` is the same as could be derived, but with `#[derive(Default)]` we'd need to annotate `English`. The clippy warning is about the `#[cfg(target_os = "windows")]` block having an unnecessary `return` or a specific lint. Let me re-check: the actual clippy issue at `i18n.rs:54` is likely about `impl Default` being manually implemented when it could derive.

Add `#[default]` attribute to `English` variant and derive `Default`:

Replace:
```rust
#[derive(Debug, Clone, Copy, PartialEq, Serialize, Deserialize)]
pub enum Locale {
    English,
    Japanese,
    Chinese,
}
```

With:
```rust
#[derive(Debug, Clone, Copy, PartialEq, Default, Serialize, Deserialize)]
pub enum Locale {
    #[default]
    English,
    Japanese,
    Chinese,
}
```

Remove the manual `impl Default`:

```rust
// DELETE:
impl Default for Locale {
    fn default() -> Self {
        Locale::English
    }
}
```

- [ ] **Step 4: Run clippy to verify**

Run: `cargo clippy --all-targets -- -D warnings`
Expected: No warnings

- [ ] **Step 5: Commit**

```bash
git add src/autostart.rs src/i18n.rs
git commit -m "fix: resolve clippy warnings in autostart.rs and i18n.rs"
```

---

### Task 6: Enhance CI pipeline with test, fmt, clippy

**Files:**
- Modify: `.github/workflows/build.yml`

- [ ] **Step 1: Update CI workflow**

Replace `.github/workflows/build.yml` with:

```yaml
name: CI

on:
  push:
    branches: [main]
    tags: ['v*']
  pull_request:
    branches: [main]

jobs:
  check:
    runs-on: windows-latest
    steps:
      - uses: actions/checkout@v4
      - uses: dtolnay/rust-toolchain@stable
        with:
          components: rustfmt, clippy
      - run: cargo fmt --check
      - run: cargo clippy --all-targets -- -D warnings
      - run: cargo test

  build:
    needs: check
    runs-on: windows-latest
    steps:
      - uses: actions/checkout@v4
      - uses: dtolnay/rust-toolchain@stable
      - run: cargo build --release
      - uses: actions/upload-artifact@v4
        with:
          name: vcache-controller
          path: target/release/vcache-controller.exe

  release:
    needs: build
    if: startsWith(github.ref, 'refs/tags/v')
    runs-on: ubuntu-latest
    permissions:
      contents: write
    steps:
      - uses: actions/download-artifact@v4
        with:
          name: vcache-controller
      - uses: softprops/action-gh-release@v2
        with:
          files: vcache-controller.exe
```

- [ ] **Step 2: Commit**

```bash
git add .github/workflows/build.yml
git commit -m "ci: add fmt, clippy, and test checks before build"
```

---

### Task 7: Fix cargo fmt

**Files:**
- All `.rs` files

- [ ] **Step 1: Run cargo fmt**

Run: `cargo fmt`

- [ ] **Step 2: Verify**

Run: `cargo fmt --check`
Expected: No formatting issues

- [ ] **Step 3: Commit**

```bash
git add -A
git commit -m "style: apply cargo fmt formatting"
```

---

### Task 8: Update README

**Problem:** Multiple claims in README don't match implementation. Need to fix V-Cache detection description, add admin privilege explanation, update CPU list, and add user guidance.

**Files:**
- Modify: `README.md`

- [ ] **Step 1: Rewrite README.md**

```markdown
# vcache-controller

AMD Ryzen X3D V-Cache optimization tool for Windows.

Automatically assigns CPU affinity so your games run on V-Cache cores. On single-CCD X3D CPUs (7800X3D, 9800X3D), all cores have V-Cache. On dual-CCD X3D CPUs (7950X3D, 9950X3D), the tool restricts games to CCD0 where V-Cache resides.

## Features

- **Auto-detection:** Identifies X3D CPU and calculates V-Cache core mask based on CCD topology
- **Auto-apply:** Registered games are monitored and optimized automatically on launch
- **System tray:** Runs in background with tray icon — green when V-Cache is active
- **Simple:** Register a game once, forget about it
- **Priority control:** Reorder game list to set V-Cache priority when multiple games run
- **Affinity-safe:** Saves original process affinity and restores it on release
- **Free & open-source:** MIT license, no ads, no telemetry

## Supported CPUs

| CPU | CCD | V-Cache Cores | Status |
|-----|-----|--------------|--------|
| Ryzen 7 9800X3D | Single | All (8C/16T) | Tested |
| Ryzen 7 7800X3D | Single | All (8C/16T) | Supported |
| Ryzen 9 9950X3D | Dual | CCD0 (8C/16T) | Supported |
| Ryzen 9 9900X3D | Dual | CCD0 (6C/12T) | Supported |
| Ryzen 9 7950X3D | Dual | CCD0 (8C/16T) | Supported |
| Ryzen 7 9850X3D | Single | All (8C/16T) | Supported |

## Why admin rights?

This tool requires administrator privileges because Windows restricts `SetProcessAffinityMask` for processes owned by other users or elevated processes. Without admin rights, the tool cannot set CPU affinity for most games.

The executable is unsigned. You can verify the binary by checking the SHA256 hash published in each [Release](../../releases), or build from source (see below).

## vs Process Lasso

| | vcache-controller | Process Lasso |
|---|---|---|
| Price | Free | $30+ |
| V-Cache aware | Yes (auto CCD detection) | Manual core selection |
| Setup | Register game, done | Per-game core configuration |
| Size | <5MB | ~50MB |

## Download

Download the latest `vcache-controller.exe` from [Releases](../../releases).

No installer needed — just run the exe.

## Usage

1. Launch `vcache-controller.exe` (admin rights required)
2. First run shows detected CPU and V-Cache configuration
3. Click "+ Add App" to register a game, or select from the running process list
4. Play your game — V-Cache affinity is applied automatically
5. The tool shows a tray icon: gray = idle, green = V-Cache active

## Configuration

- **Config file:** `%APPDATA%\vcache-controller\config.json`
- **Autostart:** Toggle via system tray menu or delete the registry key at `HKCU\Software\Microsoft\Windows\CurrentVersion\Run\vcache-controller`
- **Uninstall:** Delete `vcache-controller.exe` and optionally remove `%APPDATA%\vcache-controller\` and the autostart registry key

## Building from source

```bash
cargo build --release
```

Requires: Rust toolchain, Windows 10/11

The binary is at `target/release/vcache-controller.exe`.

## License

MIT
```

- [ ] **Step 2: Commit**

```bash
git add README.md
git commit -m "docs: rewrite README with accurate feature descriptions

- Fix V-Cache detection description for dual-CCD
- Add admin rights explanation
- Add 9900X3D and 9950X3D to supported CPUs
- Add config location, uninstall, and autostart info"
```

---

### Task 9: Add Cargo.toml metadata

**Files:**
- Modify: `Cargo.toml`

- [ ] **Step 1: Add metadata fields**

Add after `license = "MIT"`:

```toml
repository = "https://github.com/syoutetu/vcache-controller"
readme = "README.md"
keywords = ["amd", "vcache", "x3d", "ryzen", "affinity"]
categories = ["hardware-support"]
```

Note: Replace `syoutetu` with the actual GitHub username. If unsure, check `git remote -v`.

- [ ] **Step 2: Commit**

```bash
git add Cargo.toml
git commit -m "chore: add repository and metadata to Cargo.toml"
```

---

## Execution Order

Tasks can mostly be done independently, but recommended order:

1. **Task 7** (cargo fmt) — clean slate
2. **Task 5** (clippy fixes) — unblocks CI
3. **Task 1** (dual-CCD fix) — blocker
4. **Task 2** (path matching) — blocker
5. **Task 3** (affinity restore) — high priority
6. **Task 4** (tray integration) — blocker
7. **Task 6** (CI) — high priority
8. **Task 8** (README) — high priority
9. **Task 9** (Cargo.toml) — polish
