use crate::i18n::{Locale, T};
use tracing::warn;

pub struct Notifier {
    enabled: bool,
}

impl Notifier {
    pub fn new(enabled: bool) -> Self {
        Self { enabled }
    }

    pub fn notify_vcache_applied(&self, app_name: &str, locale: Locale) {
        self.send(T::notify_applied_title(locale), app_name);
    }

    pub fn notify_vcache_released(&self, app_name: &str, locale: Locale) {
        self.send(T::notify_released_title(locale), app_name);
    }

    pub fn notify_error(&self, message: &str, locale: Locale) {
        self.send(T::notify_error_title(locale), message);
    }

    fn send(&self, title: &str, body: &str) {
        if !self.enabled {
            return;
        }

        let result = notify_rust::Notification::new()
            .summary(title)
            .body(body)
            .timeout(notify_rust::Timeout::Milliseconds(5000))
            .show();

        if let Err(e) = result {
            warn!("Toast notification failed: {}", e);
        }
    }
}
