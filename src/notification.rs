use tracing::warn;

pub struct Notifier {
    enabled: bool,
}

impl Notifier {
    pub fn new(enabled: bool) -> Self {
        Self { enabled }
    }

    pub fn notify_vcache_applied(&self, app_name: &str) {
        self.send("V-Cache最適化", &format!("{} にV-Cacheを適用しました", app_name));
    }

    pub fn notify_vcache_released(&self, app_name: &str) {
        self.send("V-Cache解放", &format!("{} のV-Cacheを解放しました", app_name));
    }

    pub fn notify_error(&self, message: &str) {
        self.send("vcache-controller エラー", message);
    }

    fn send(&self, title: &str, body: &str) {
        if !self.enabled {
            return;
        }

        #[cfg(target_os = "windows")]
        {
            use winrt_notification::{Duration, Toast};
            let result = Toast::new(Toast::POWERSHELL_APP_ID)
                .title(title)
                .text1(body)
                .duration(Duration::Short)
                .show();

            if let Err(e) = result {
                warn!("Toast notification failed: {}", e);
            }
        }
    }
}
