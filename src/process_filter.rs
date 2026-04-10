use crate::process::ProcessInfo;

const SYSTEM_PROCESSES: &[&str] = &[
    "svchost.exe",
    "csrss.exe",
    "lsass.exe",
    "services.exe",
    "smss.exe",
    "wininit.exe",
    "winlogon.exe",
    "dwm.exe",
    "conhost.exe",
    "fontdrvhost.exe",
    "spoolsv.exe",
    "searchindexer.exe",
    "securityhealthservice.exe",
    "sgrmbroker.exe",
    "dashost.exe",
    "ctfmon.exe",
    "taskhostw.exe",
    "runtimebroker.exe",
    "shellexperiencehost.exe",
    "startmenuexperiencehost.exe",
    "textinputhost.exe",
    "systemsettingsbroker.exe",
    "applicationframehost.exe",
    "system",
    "registry",
    "idle",
    "memory compression",
    "wudfhost.exe",
    "wmiprvse.exe",
    "dllhost.exe",
    "sihost.exe",
    "explorer.exe",
];

pub struct ProcessFilter;

impl ProcessFilter {
    pub fn apply<'a>(processes: &'a [ProcessInfo], text_filter: &str) -> Vec<&'a ProcessInfo> {
        let filter_lower = text_filter.to_lowercase();

        let mut filtered: Vec<&ProcessInfo> = processes
            .iter()
            .filter(|p| {
                let name_lower = p.name.to_lowercase();
                if SYSTEM_PROCESSES.iter().any(|s| name_lower == *s) {
                    return false;
                }
                if !p.has_window && filter_lower.is_empty() {
                    return false;
                }
                if !filter_lower.is_empty() && !name_lower.contains(&filter_lower) {
                    return false;
                }
                true
            })
            .collect();

        filtered.sort_by(|a, b| b.has_window.cmp(&a.has_window));
        filtered
    }
}
