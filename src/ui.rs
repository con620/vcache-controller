use crate::config::{AppConfig, RegisteredApp};
use crate::cpu_topology::CpuTopology;
use crate::i18n::{Locale, T};
use crate::monitor::{Monitor, MonitorEvent};
use crate::notification::Notifier;
use crate::process;
use crate::process_filter::ProcessFilter;
use crate::tray::{AppTray, TrayAction};
use chrono::Utc;
use eframe::egui;
use std::path::PathBuf;
use tray_icon::menu::MenuEvent;

pub struct VCacheApp {
    pub config: AppConfig,
    pub topology: CpuTopology,
    pub monitor: Monitor,
    pub notifier: Notifier,
    pub log_entries: Vec<String>,
    pub filter_text: String,
    pub show_first_run: bool,
    pub cached_processes: Vec<process::ProcessInfo>,
    pub last_process_refresh: std::time::Instant,
    pub last_monitor_tick: std::time::Instant,
    pub locale: Locale,
    pub tray: Option<AppTray>,
    pub should_quit: bool,
}

impl VCacheApp {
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
            should_quit: false,
        };
        app.add_log(&format!(
            "{} - {} {}",
            T::log_started(app.locale),
            topology.model_name,
            T::log_detected(app.locale)
        ));
        app
    }

    fn add_log(&mut self, msg: &str) {
        let now = chrono::Local::now().format("%H:%M:%S");
        self.log_entries.push(format!("{} {}", now, msg));
        if self.log_entries.len() > 100 {
            self.log_entries.remove(0);
        }
    }

    fn handle_monitor_events(&mut self, events: Vec<MonitorEvent>) {
        let l = self.locale;
        for event in events {
            match event {
                MonitorEvent::GameDetected { name, pid } => {
                    self.add_log(&format!("{}: {} (PID {})", T::log_detected(l), name, pid));
                }
                MonitorEvent::VCacheApplied { name } => {
                    self.add_log(&format!("{} {}", T::log_vcache_applied(l), name));
                    self.notifier.notify_vcache_applied(&name, l);
                }
                MonitorEvent::VCacheApplyFailed { name, reason } => {
                    let msg = match reason {
                        process::AffinityResult::AccessDenied => {
                            format!("{}: {}", name, T::log_access_denied(l))
                        }
                        _ => format!("{}: {}", name, T::log_apply_failed(l)),
                    };
                    self.add_log(&msg);
                    self.notifier.notify_error(&msg, l);
                }
                MonitorEvent::VCacheReleased { name } => {
                    self.add_log(&format!("{} {}", T::log_vcache_released(l), name));
                    self.notifier.notify_vcache_released(&name, l);
                }
                MonitorEvent::GameExited { name } => {
                    self.add_log(&format!("{} {}", name, T::log_exited(l)));
                }
                MonitorEvent::ConflictDetected { .. } => {}
            }
        }
    }

    fn register_from_file_dialog(&mut self) {
        let file = rfd::FileDialog::new()
            .add_filter(T::file_dialog_filter(self.locale), &["exe"])
            .pick_file();

        if let Some(path) = file {
            let name = path
                .file_name()
                .unwrap_or_default()
                .to_string_lossy()
                .to_string();
            let app = RegisteredApp {
                name: name.clone(),
                path,
                last_used: Utc::now(),
            };
            self.config.add_app(app);
            self.config.save().ok();
            self.add_log(&format!("{} {}", name, T::log_registered(self.locale)));
        }
    }

    fn register_from_process(&mut self, proc_info: &process::ProcessInfo) {
        let app = RegisteredApp {
            name: proc_info.name.clone(),
            path: proc_info
                .path
                .clone()
                .unwrap_or_else(|| PathBuf::from(&proc_info.name)),
            last_used: Utc::now(),
        };
        self.add_log(&format!(
            "{} {}",
            proc_info.name,
            T::log_registered(self.locale)
        ));
        self.config.add_app(app);
        self.config.save().ok();
    }
}

impl eframe::App for VCacheApp {
    fn update(&mut self, ctx: &egui::Context, _frame: &mut eframe::Frame) {
        // Fix interaction sizing
        let mut style = (*ctx.style()).clone();
        style.interaction.interact_radius = 8.0;
        ctx.set_style(style);

        // Minimize to tray on window close (unless Quit was selected)
        if ctx.input(|i| i.viewport().close_requested()) && !self.should_quit && self.tray.is_some()
        {
            ctx.send_viewport_cmd(egui::ViewportCommand::CancelClose);
            ctx.send_viewport_cmd(egui::ViewportCommand::Visible(false));
        }

        let l = self.locale;
        let mut toggle_pause = false;

        // Handle tray menu events
        if let Ok(event) = MenuEvent::receiver().try_recv() {
            if let Some(ref tray) = self.tray {
                match tray.handle_event(&event) {
                    Some(TrayAction::ShowWindow) => {
                        ctx.send_viewport_cmd(egui::ViewportCommand::Visible(true));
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
                        self.should_quit = true;
                        ctx.send_viewport_cmd(egui::ViewportCommand::Close);
                    }
                    None => {}
                }
            }
        }

        // Periodic monitor tick
        let scan_interval =
            std::time::Duration::from_millis(self.config.settings.process_scan_interval_ms);
        if self.last_monitor_tick.elapsed() >= scan_interval {
            let events = self.monitor.tick(&mut self.config);
            self.handle_monitor_events(events);
            self.last_monitor_tick = std::time::Instant::now();
        }

        ctx.request_repaint_after(std::time::Duration::from_secs(1));

        // Update tray icon state
        if let Some(ref mut tray) = self.tray {
            let is_active = self.monitor.current_vcache_app.is_some();
            tray.set_active(
                is_active,
                self.monitor.current_vcache_app.as_deref(),
                self.locale,
            );
        }

        // First run dialog
        if self.show_first_run {
            egui::Window::new(T::welcome_title(l))
                .collapsible(false)
                .resizable(false)
                .anchor(egui::Align2::CENTER_CENTER, [0.0, 0.0])
                .show(ctx, |ui| {
                    // Language selector on welcome screen
                    ui.horizontal(|ui| {
                        ui.label(T::language(l));
                        for loc in Locale::all() {
                            if ui
                                .selectable_label(self.locale == *loc, loc.label())
                                .clicked()
                            {
                                self.locale = *loc;
                                self.config.settings.locale = Some(*loc);
                            }
                        }
                    });
                    ui.add_space(4.0);

                    ui.label(T::hardware_detected(self.locale));
                    ui.add_space(8.0);
                    ui.label(format!("CPU: {}", self.topology.model_name));
                    ui.label(format!(
                        "V-Cache: {}MB L3 (0x{:X})",
                        self.topology.vcache_l3_size_mb, self.topology.vcache_core_mask
                    ));
                    if self.topology.all_cores_vcache {
                        ui.label(T::config_all_vcache(self.locale));
                    } else {
                        ui.label(T::config_vcache_detected(self.locale));
                    }
                    ui.add_space(8.0);
                    ui.label(T::welcome_message(self.locale));
                    ui.add_space(8.0);
                    if ui.button(T::btn_start(self.locale)).clicked() {
                        self.show_first_run = false;
                        self.config.cpu.detected_model = Some(self.topology.model_name.clone());
                        self.config.cpu.vcache_core_mask = self.topology.vcache_core_mask;
                        self.config.save().ok();
                    }
                });
            return;
        }

        egui::CentralPanel::default().show(ctx, |ui| {
            // Header with language selector
            ui.horizontal(|ui| {
                ui.heading(T::app_title(l));
                ui.with_layout(egui::Layout::right_to_left(egui::Align::Center), |ui| {
                    for loc in Locale::all().iter().rev() {
                        if ui
                            .selectable_label(self.locale == *loc, loc.label())
                            .clicked()
                        {
                            self.locale = *loc;
                            self.config.settings.locale = Some(*loc);
                            self.config.save().ok();
                        }
                    }
                    ui.separator();
                    if !self.monitor.paused {
                        let has_active = self.monitor.current_vcache_app.is_some();
                        if ui
                            .add_enabled(has_active, egui::Button::new(T::btn_release_all(l)))
                            .clicked()
                        {
                            toggle_pause = true;
                        }
                    }
                });
            });

            ui.label(format!("CPU: {}", self.topology.model_name));
            ui.label(format!(
                "V-Cache: 0x{:X} ({}MB L3)",
                self.topology.vcache_core_mask, self.topology.vcache_l3_size_mb
            ));

            if self.topology.is_vm {
                let warning_color = if ui.visuals().dark_mode {
                    egui::Color32::from_rgb(255, 120, 120)
                } else {
                    egui::Color32::from_rgb(190, 0, 0)
                };
                ui.label(
                    egui::RichText::new(format!("⚠ {}", T::vm_warning(self.locale)))
                        .color(warning_color)
                        .strong(),
                );
            }

            if self.topology.vcache_core_mask == 0 {
                ui.colored_label(
                    egui::Color32::RED,
                    format!("⚠ {}", T::unsupported_cpu(self.locale)),
                );
            }

            ui.add_space(8.0);
            ui.separator();

            // Conflict warning
            if self.monitor.active_apps.len() > 1 {
                ui.colored_label(
                    egui::Color32::from_rgb(100, 149, 237),
                    format!("⚠ {}", T::conflict_warning(self.locale)),
                );
                ui.add_space(4.0);
            }

            // Game list
            let l = self.locale;
            ui.strong(format!(
                "{} ({} {})",
                T::game_list(l),
                self.config.apps.len(),
                T::items(l)
            ));

            if self.monitor.active_apps.len() > 1 {
                ui.label(T::priority_hint(l));
            }

            let mut remove_name: Option<String> = None;
            let mut move_up_idx: Option<usize> = None;
            let mut move_down_idx: Option<usize> = None;
            let app_count = self.config.apps.len();

            for (i, app) in self.config.apps.iter().enumerate() {
                ui.horizontal(|ui| {
                    ui.label(format!("{}.", i + 1));

                    let up_btn = egui::Button::new("↑").min_size(egui::vec2(28.0, 28.0));
                    let down_btn = egui::Button::new("↓").min_size(egui::vec2(28.0, 28.0));

                    if i > 0 {
                        if ui.add(up_btn).clicked() {
                            move_up_idx = Some(i);
                        }
                    } else {
                        ui.add_enabled(false, up_btn);
                    }

                    if i + 1 < app_count {
                        if ui.add(down_btn).clicked() {
                            move_down_idx = Some(i);
                        }
                    } else {
                        ui.add_enabled(false, down_btn);
                    }

                    ui.label(&app.name);

                    if let Some(active) = self.monitor.active_apps.get(&app.name) {
                        if active.is_vcache_applied {
                            ui.colored_label(
                                egui::Color32::GREEN,
                                format!("✓ {}", T::status_active(l)),
                            );
                        } else if self.monitor.paused {
                            ui.colored_label(
                                egui::Color32::from_rgb(100, 149, 237),
                                T::status_paused(l),
                            );
                            if ui.button(T::btn_resume(l)).clicked() {
                                toggle_pause = true;
                            }
                        } else {
                            ui.colored_label(egui::Color32::GRAY, T::status_waiting(l));
                        }
                    } else if !app.path.exists() {
                        ui.colored_label(egui::Color32::RED, T::status_not_found(l));
                    } else {
                        ui.colored_label(egui::Color32::GRAY, T::status_not_running(l));
                    }

                    let del_btn = egui::Button::new("×").min_size(egui::vec2(28.0, 28.0));
                    if ui.add(del_btn).clicked() {
                        remove_name = Some(app.name.clone());
                    }
                });
            }

            // Handle pause toggle
            if toggle_pause {
                if self.monitor.paused {
                    self.monitor.unpause();
                    self.add_log(T::log_resumed(l));
                } else {
                    let events = self.monitor.pause();
                    self.handle_monitor_events(events);
                    self.add_log(T::log_paused(l));
                }
            }

            let mut needs_reapply = false;
            if let Some(idx) = move_up_idx {
                self.config.move_app_up(idx);
                needs_reapply = true;
            }
            if let Some(idx) = move_down_idx {
                self.config.move_app_down(idx);
                needs_reapply = true;
            }
            if let Some(ref name) = remove_name {
                // Release affinity if the removed app is currently active
                if self.monitor.current_vcache_app.as_deref() == Some(name) {
                    let events = self.monitor.release_all();
                    self.handle_monitor_events(events);
                }
                self.monitor.active_apps.remove(name);
                self.config.remove_app(name);
                needs_reapply = true;
            }
            if needs_reapply {
                let new_priority = self.monitor.resolve_priority_by_list(&self.config);
                if new_priority != self.monitor.current_vcache_app {
                    if let Some(name) = new_priority {
                        let events = self.monitor.switch_priority(&name);
                        self.handle_monitor_events(events);
                    }
                }
                self.config.save().ok();
            }

            if ui.button(T::btn_add_app(l)).clicked() {
                self.register_from_file_dialog();
            }

            ui.add_space(8.0);
            ui.separator();

            // Running processes
            ui.strong(T::running_processes(l));
            ui.label(T::search_hint(l));

            if self.last_process_refresh.elapsed() > std::time::Duration::from_secs(5) {
                self.cached_processes = process::enumerate_processes();
                self.last_process_refresh = std::time::Instant::now();
            }

            ui.horizontal(|ui| {
                ui.label("🔍");
                ui.text_edit_singleline(&mut self.filter_text);
            });

            let registered_names: Vec<String> =
                self.config.apps.iter().map(|a| a.name.clone()).collect();
            let unregistered: Vec<process::ProcessInfo> = self
                .cached_processes
                .iter()
                .filter(|p| !registered_names.contains(&p.name))
                .cloned()
                .collect();
            let filtered = ProcessFilter::apply(&unregistered, &self.filter_text);

            let mut register_proc: Option<process::ProcessInfo> = None;

            for proc in filtered.iter().take(20) {
                ui.horizontal(|ui| {
                    if ui.button(T::btn_register(l)).clicked() {
                        register_proc = Some((*proc).clone());
                    }
                    ui.label(&proc.name);
                });
            }

            if let Some(proc) = register_proc {
                self.register_from_process(&proc);
            }

            ui.add_space(8.0);
            ui.separator();

            // Log
            ui.strong(T::log_title(l));
            egui::ScrollArea::vertical()
                .max_height(120.0)
                .stick_to_bottom(true)
                .show(ui, |ui| {
                    for entry in &self.log_entries {
                        ui.label(entry);
                    }
                });
        });
    }
}
