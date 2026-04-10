use std::path::PathBuf;
use tracing::{info, warn};

#[derive(Debug, Clone)]
pub struct ProcessInfo {
    pub pid: u32,
    pub name: String,
    pub path: Option<PathBuf>,
    pub has_window: bool,
}

#[derive(Debug, Clone, Copy, PartialEq)]
pub enum AffinityResult {
    Success,
    AccessDenied,
    ProcessNotFound,
    Failed,
}

#[cfg(target_os = "windows")]
mod win {
    use super::*;
    use std::collections::HashSet;
    use windows::Win32::Foundation::{CloseHandle, BOOL, HWND, LPARAM, TRUE};
    use windows::Win32::System::Diagnostics::ToolHelp::{
        CreateToolhelp32Snapshot, Process32FirstW, Process32NextW, PROCESSENTRY32W,
        TH32CS_SNAPPROCESS,
    };
    use windows::Win32::System::ProcessStatus::GetModuleFileNameExW;
    use windows::Win32::System::Threading::{
        GetProcessAffinityMask, OpenProcess, SetProcessAffinityMask, PROCESS_QUERY_INFORMATION,
        PROCESS_SET_INFORMATION, PROCESS_VM_READ,
    };
    use windows::Win32::UI::WindowsAndMessaging::{
        EnumWindows, GetWindowThreadProcessId, IsWindowVisible,
    };

    pub fn enumerate_processes() -> Vec<ProcessInfo> {
        let mut processes = Vec::new();
        let windowed_pids = get_windowed_pids();

        unsafe {
            let snapshot = match CreateToolhelp32Snapshot(TH32CS_SNAPPROCESS, 0) {
                Ok(h) => h,
                Err(e) => {
                    warn!("CreateToolhelp32Snapshot failed: {}", e);
                    return processes;
                }
            };

            let mut entry = PROCESSENTRY32W {
                dwSize: std::mem::size_of::<PROCESSENTRY32W>() as u32,
                ..Default::default()
            };

            if Process32FirstW(snapshot, &mut entry).is_ok() {
                loop {
                    let name = String::from_utf16_lossy(
                        &entry.szExeFile[..entry
                            .szExeFile
                            .iter()
                            .position(|&c| c == 0)
                            .unwrap_or(entry.szExeFile.len())],
                    );
                    let pid = entry.th32ProcessID;
                    let path = get_process_path(pid);
                    let has_window = windowed_pids.contains(&pid);

                    processes.push(ProcessInfo {
                        pid,
                        name,
                        path,
                        has_window,
                    });

                    if Process32NextW(snapshot, &mut entry).is_err() {
                        break;
                    }
                }
            }

            let _ = CloseHandle(snapshot);
        }

        processes
    }

    fn get_process_path(pid: u32) -> Option<PathBuf> {
        unsafe {
            let handle =
                OpenProcess(PROCESS_QUERY_INFORMATION | PROCESS_VM_READ, false, pid).ok()?;

            let mut buf = [0u16; 1024];
            let len = GetModuleFileNameExW(handle, None, &mut buf);
            let _ = CloseHandle(handle);

            if len > 0 {
                Some(PathBuf::from(String::from_utf16_lossy(
                    &buf[..len as usize],
                )))
            } else {
                None
            }
        }
    }

    fn get_windowed_pids() -> HashSet<u32> {
        let mut pids = HashSet::new();
        let pids_ptr: *mut HashSet<u32> = &mut pids;

        unsafe {
            let _ = EnumWindows(Some(enum_windows_callback), LPARAM(pids_ptr as isize));
        }

        pids
    }

    unsafe extern "system" fn enum_windows_callback(hwnd: HWND, lparam: LPARAM) -> BOOL {
        let pids = &mut *(lparam.0 as *mut HashSet<u32>);
        if IsWindowVisible(hwnd).as_bool() {
            let mut pid = 0u32;
            GetWindowThreadProcessId(hwnd, Some(&mut pid));
            if pid != 0 {
                pids.insert(pid);
            }
        }
        TRUE
    }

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

    pub fn set_affinity(pid: u32, mask: u64) -> AffinityResult {
        unsafe {
            let handle = match OpenProcess(
                PROCESS_SET_INFORMATION | PROCESS_QUERY_INFORMATION,
                false,
                pid,
            ) {
                Ok(h) => h,
                Err(_) => return AffinityResult::AccessDenied,
            };

            let result = SetProcessAffinityMask(handle, mask as usize);
            let _ = CloseHandle(handle);

            if result.is_ok() {
                info!("Set affinity for PID {} to 0x{:X}", pid, mask);
                AffinityResult::Success
            } else {
                warn!("SetProcessAffinityMask failed for PID {}", pid);
                AffinityResult::Failed
            }
        }
    }

    pub fn reset_affinity(pid: u32, original_mask: Option<u64>) -> AffinityResult {
        unsafe {
            let handle = match OpenProcess(
                PROCESS_SET_INFORMATION | PROCESS_QUERY_INFORMATION,
                false,
                pid,
            ) {
                Ok(h) => h,
                Err(_) => return AffinityResult::ProcessNotFound,
            };

            let mask = match original_mask {
                Some(m) => m as usize,
                None => {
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

    pub fn is_process_alive(pid: u32) -> bool {
        unsafe {
            match OpenProcess(PROCESS_QUERY_INFORMATION, false, pid) {
                Ok(handle) => {
                    let _ = CloseHandle(handle);
                    true
                }
                Err(_) => false,
            }
        }
    }
}

#[cfg(target_os = "windows")]
pub use win::*;

#[cfg(not(target_os = "windows"))]
pub fn enumerate_processes() -> Vec<ProcessInfo> {
    Vec::new()
}
#[cfg(not(target_os = "windows"))]
pub fn get_affinity(_pid: u32) -> Option<u64> {
    None
}
#[cfg(not(target_os = "windows"))]
pub fn set_affinity(_pid: u32, _mask: u64) -> AffinityResult {
    AffinityResult::Failed
}
#[cfg(not(target_os = "windows"))]
pub fn reset_affinity(_pid: u32, _original_mask: Option<u64>) -> AffinityResult {
    AffinityResult::Failed
}
#[cfg(not(target_os = "windows"))]
pub fn is_process_alive(_pid: u32) -> bool {
    false
}
