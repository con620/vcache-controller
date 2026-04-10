use crate::config::AppConfig;
use crate::process::{self, AffinityResult, ProcessInfo};
use chrono::Utc;
use std::collections::{HashMap, HashSet};
use tracing::info;

#[derive(Debug, Clone)]
pub struct ActiveApp {
    pub name: String,
    pub pid: u32,
    pub is_vcache_applied: bool,
}

#[derive(Debug)]
pub struct Monitor {
    pub active_apps: HashMap<String, ActiveApp>,
    pub vcache_mask: u64,
    pub current_vcache_app: Option<String>,
    /// Games manually released by user — skip auto-apply until game restarts
    pub manually_released: HashSet<String>,
}

#[derive(Debug, Clone)]
pub enum MonitorEvent {
    GameDetected { name: String, pid: u32 },
    VCacheApplied { name: String },
    VCacheApplyFailed { name: String, reason: AffinityResult },
    VCacheReleased { name: String },
    GameExited { name: String },
    ConflictDetected { running: Vec<String> },
}

impl Monitor {
    pub fn new(vcache_mask: u64) -> Self {
        Self {
            active_apps: HashMap::new(),
            vcache_mask,
            current_vcache_app: None,
            manually_released: HashSet::new(),
        }
    }

    /// Mark a game as manually released — monitor won't re-apply until game restarts
    pub fn manual_release(&mut self, name: &str) -> Vec<MonitorEvent> {
        let mut events = Vec::new();
        self.manually_released.insert(name.to_string());

        if let Some(app) = self.active_apps.get_mut(name) {
            if app.is_vcache_applied {
                let _ = process::reset_affinity(app.pid);
                app.is_vcache_applied = false;
                events.push(MonitorEvent::VCacheReleased { name: name.to_string() });
            }
        }
        if self.current_vcache_app.as_deref() == Some(name) {
            self.current_vcache_app = None;
        }
        events
    }

    pub fn tick(&mut self, config: &mut AppConfig) -> Vec<MonitorEvent> {
        let mut events = Vec::new();
        let all_procs = process::enumerate_processes();

        // Check for newly launched registered games
        for app in &config.apps {
            if self.active_apps.contains_key(&app.name) {
                continue;
            }
            if let Some(proc) = find_process_by_name(&all_procs, &app.name) {
                info!("Detected registered game: {} (PID {})", app.name, proc.pid);
                self.active_apps.insert(
                    app.name.clone(),
                    ActiveApp {
                        name: app.name.clone(),
                        pid: proc.pid,
                        is_vcache_applied: false,
                    },
                );
                events.push(MonitorEvent::GameDetected {
                    name: app.name.clone(),
                    pid: proc.pid,
                });
            }
        }

        // Check for exited processes
        let exited: Vec<String> = self
            .active_apps
            .iter()
            .filter(|(_, a)| !process::is_process_alive(a.pid))
            .map(|(name, _)| name.clone())
            .collect();

        for name in &exited {
            self.active_apps.remove(name);
            self.manually_released.remove(name); // Clear manual release on exit
            if self.current_vcache_app.as_deref() == Some(name) {
                self.current_vcache_app = None;
                events.push(MonitorEvent::VCacheReleased { name: name.clone() });
            }
            events.push(MonitorEvent::GameExited { name: name.clone() });
        }

        // Apply V-Cache to the appropriate app
        if self.current_vcache_app.is_none() && !self.active_apps.is_empty() {
            let target = self.resolve_priority_by_list(config);
            if let Some(target_name) = target {
                if let Some(app) = self.active_apps.get_mut(&target_name) {
                    let result = process::set_affinity(app.pid, self.vcache_mask);
                    match result {
                        AffinityResult::Success => {
                            app.is_vcache_applied = true;
                            self.current_vcache_app = Some(target_name.clone());
                            if let Some(cfg_app) = config.apps.iter_mut().find(|a| a.name == target_name) {
                                cfg_app.last_used = Utc::now();
                            }
                            events.push(MonitorEvent::VCacheApplied { name: target_name });
                        }
                        other => {
                            events.push(MonitorEvent::VCacheApplyFailed {
                                name: target_name,
                                reason: other,
                            });
                        }
                    }
                }
            }
        }

        // Conflict detection
        if self.active_apps.len() > 1 {
            let running: Vec<String> = self.active_apps.keys().cloned().collect();
            events.push(MonitorEvent::ConflictDetected { running });
        }

        events
    }

    pub fn switch_priority(&mut self, name: &str) -> Vec<MonitorEvent> {
        let mut events = Vec::new();

        if let Some(current) = &self.current_vcache_app {
            if let Some(app) = self.active_apps.get_mut(current) {
                let _ = process::reset_affinity(app.pid);
                app.is_vcache_applied = false;
                events.push(MonitorEvent::VCacheReleased {
                    name: current.clone(),
                });
            }
        }

        if let Some(app) = self.active_apps.get_mut(name) {
            let result = process::set_affinity(app.pid, self.vcache_mask);
            if result == AffinityResult::Success {
                app.is_vcache_applied = true;
                self.current_vcache_app = Some(name.to_string());
                events.push(MonitorEvent::VCacheApplied {
                    name: name.to_string(),
                });
            }
        }

        events
    }

    /// Release all V-Cache and mark all active games as manually released
    pub fn release_all_manual(&mut self) -> Vec<MonitorEvent> {
        let mut events = Vec::new();
        for (name, app) in &mut self.active_apps {
            if app.is_vcache_applied {
                let _ = process::reset_affinity(app.pid);
                app.is_vcache_applied = false;
                events.push(MonitorEvent::VCacheReleased { name: name.clone() });
            }
            self.manually_released.insert(name.clone());
        }
        self.current_vcache_app = None;
        events
    }

    pub fn release_all(&mut self) -> Vec<MonitorEvent> {
        let mut events = Vec::new();
        for (name, app) in &mut self.active_apps {
            if app.is_vcache_applied {
                let _ = process::reset_affinity(app.pid);
                app.is_vcache_applied = false;
                events.push(MonitorEvent::VCacheReleased { name: name.clone() });
            }
        }
        self.current_vcache_app = None;
        events
    }

    pub fn resolve_priority_by_list(&self, config: &AppConfig) -> Option<String> {
        for app in &config.apps {
            if self.active_apps.contains_key(&app.name) && !self.manually_released.contains(&app.name) {
                return Some(app.name.clone());
            }
        }
        None
    }
}

fn find_process_by_name<'a>(procs: &'a [ProcessInfo], name: &str) -> Option<&'a ProcessInfo> {
    let name_lower = name.to_lowercase();
    procs.iter().find(|p| p.name.to_lowercase() == name_lower)
}
