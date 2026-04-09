pub mod autostart;
pub mod config;
pub mod cpu_topology;
pub mod monitor;
pub mod notification;
pub mod process;
pub mod process_filter;
pub mod tray;
pub mod ui;

use config::AppConfig;
use cpu_topology::CpuTopology;
use ui::VCacheApp;

fn main() {
    tracing_subscriber::fmt::init();

    // Multi-instance check
    #[cfg(target_os = "windows")]
    {
        use windows::Win32::System::Threading::CreateMutexW;
        use windows::core::HSTRING;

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
    tracing::info!("CPU: {} | V-Cache mask: 0x{:X}", topology.model_name, topology.vcache_core_mask);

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
        Box::new(|_cc| Ok(Box::new(app))),
    ).unwrap();
}
