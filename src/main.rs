use vcache_controller::config::AppConfig;
use vcache_controller::cpu_topology::CpuTopology;
use vcache_controller::ui::VCacheApp;

fn main() {
    tracing_subscriber::fmt::init();

    // Multi-instance check
    #[cfg(target_os = "windows")]
    {
        use windows::core::HSTRING;
        use windows::Win32::System::Threading::CreateMutexW;

        let mutex_name = HSTRING::from("Global\\vcache-controller");
        unsafe {
            let handle = CreateMutexW(None, true, &mutex_name);
            match handle {
                Ok(_h) => {
                    if windows::Win32::Foundation::GetLastError().0 == 183 {
                        // ERROR_ALREADY_EXISTS
                        tracing::info!("Another instance is already running");
                        return;
                    }
                    // Keep mutex handle alive (intentionally not closing)
                }
                Err(_) => {
                    tracing::warn!("Failed to create mutex");
                }
            }
        }
    }

    // Detect CPU topology
    let topology = CpuTopology::detect();
    tracing::info!(
        "CPU: {} | V-Cache mask: 0x{:X}",
        topology.model_name,
        topology.vcache_core_mask
    );

    // Load config
    let config = AppConfig::load();

    // Create app
    let app = VCacheApp::new(topology, config);

    // Run eframe
    let options = eframe::NativeOptions {
        viewport: egui::ViewportBuilder::default()
            .with_inner_size([500.0, 600.0])
            .with_title("vcache-controller"),
        ..Default::default()
    };

    eframe::run_native(
        "vcache-controller",
        options,
        Box::new(|cc| {
            // Load Japanese font from Windows
            let mut fonts = egui::FontDefinitions::default();
            let font_path = std::path::Path::new(r"C:\Windows\Fonts\meiryo.ttc");
            if let Ok(font_data) = std::fs::read(font_path) {
                fonts.font_data.insert(
                    "meiryo".to_owned(),
                    std::sync::Arc::new(egui::FontData::from_owned(font_data)),
                );
                fonts
                    .families
                    .get_mut(&egui::FontFamily::Proportional)
                    .unwrap()
                    .insert(0, "meiryo".to_owned());
                fonts
                    .families
                    .get_mut(&egui::FontFamily::Monospace)
                    .unwrap()
                    .insert(0, "meiryo".to_owned());
            }
            cc.egui_ctx.set_fonts(fonts);

            Ok(Box::new(app))
        }),
    )
    .unwrap();
}
