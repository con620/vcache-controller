use tracing::{info, warn};

const REG_KEY: &str = r"Software\Microsoft\Windows\CurrentVersion\Run";
const APP_NAME: &str = "vcache-controller";

#[cfg(target_os = "windows")]
pub fn is_autostart_enabled() -> bool {
    use windows::core::HSTRING;
    use windows::Win32::System::Registry::{
        RegOpenKeyExW, RegQueryValueExW, HKEY_CURRENT_USER, KEY_READ, REG_SZ,
    };

    unsafe {
        let mut key = Default::default();
        let reg_key = HSTRING::from(REG_KEY);
        if RegOpenKeyExW(HKEY_CURRENT_USER, &reg_key, 0, KEY_READ, &mut key).is_err() {
            return false;
        }

        let value_name = HSTRING::from(APP_NAME);
        let mut data_type = REG_SZ;
        let mut size = 0u32;
        RegQueryValueExW(
            key,
            &value_name,
            None,
            Some(&mut data_type),
            None,
            Some(&mut size),
        )
        .is_ok()
    }
}

#[cfg(target_os = "windows")]
pub fn set_autostart(enabled: bool) -> bool {
    use windows::core::HSTRING;
    use windows::Win32::System::Registry::{
        RegCreateKeyExW, RegDeleteValueW, RegSetValueExW, HKEY_CURRENT_USER, KEY_WRITE,
        REG_OPTION_NON_VOLATILE, REG_SZ,
    };

    unsafe {
        let mut key = Default::default();
        let reg_key = HSTRING::from(REG_KEY);
        if RegCreateKeyExW(
            HKEY_CURRENT_USER,
            &reg_key,
            0,
            None,
            REG_OPTION_NON_VOLATILE,
            KEY_WRITE,
            None,
            &mut key,
            None,
        )
        .is_err()
        {
            warn!("Failed to open registry key for autostart");
            return false;
        }

        let value_name = HSTRING::from(APP_NAME);

        if enabled {
            let exe_path = std::env::current_exe()
                .unwrap_or_default()
                .to_string_lossy()
                .to_string();
            let wide: Vec<u16> = exe_path.encode_utf16().chain(std::iter::once(0)).collect();
            let bytes: &[u8] =
                std::slice::from_raw_parts(wide.as_ptr() as *const u8, wide.len() * 2);

            if RegSetValueExW(key, &value_name, 0, REG_SZ, Some(bytes)).is_ok() {
                info!("Autostart enabled");
                true
            } else {
                warn!("Failed to set autostart registry value");
                false
            }
        } else {
            if RegDeleteValueW(key, &value_name).is_ok() {
                info!("Autostart disabled");
                true
            } else {
                warn!("Failed to delete autostart registry value");
                false
            }
        }
    }
}

#[cfg(not(target_os = "windows"))]
pub fn is_autostart_enabled() -> bool {
    false
}

#[cfg(not(target_os = "windows"))]
pub fn set_autostart(_enabled: bool) -> bool {
    false
}
