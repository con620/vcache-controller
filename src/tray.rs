use crate::i18n::{Locale, T};
use tray_icon::menu::{CheckMenuItem, Menu, MenuEvent, MenuId, MenuItem, PredefinedMenuItem};
use tray_icon::{Icon, TrayIcon, TrayIconBuilder};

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
    pub fn new(
        autostart_checked: bool,
        locale: Locale,
    ) -> Result<Self, Box<dyn std::error::Error>> {
        let menu = Menu::new();

        let show_window = MenuItem::new(T::tray_open_window(locale), true, None);
        let release_all = MenuItem::new(T::tray_release_all(locale), true, None);
        let autostart =
            CheckMenuItem::new(T::tray_autostart(locale), true, autostart_checked, None);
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
            format!(
                "{} {}",
                T::tray_tooltip_active(locale),
                app_name.unwrap_or("")
            )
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

fn create_idle_icon() -> Icon {
    let size = 16;
    let mut rgba = vec![0u8; size * size * 4];
    for pixel in rgba.chunks_exact_mut(4) {
        pixel[0] = 128;
        pixel[1] = 128;
        pixel[2] = 128;
        pixel[3] = 255;
    }
    Icon::from_rgba(rgba, size as u32, size as u32).unwrap()
}

fn create_active_icon() -> Icon {
    let size = 16;
    let mut rgba = vec![0u8; size * size * 4];
    for pixel in rgba.chunks_exact_mut(4) {
        pixel[0] = 0;
        pixel[1] = 200;
        pixel[2] = 0;
        pixel[3] = 255;
    }
    Icon::from_rgba(rgba, size as u32, size as u32).unwrap()
}
