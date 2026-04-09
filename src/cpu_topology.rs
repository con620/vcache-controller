use raw_cpuid::CpuId;
use tracing::{info, warn};

#[derive(Debug, Clone)]
pub struct CpuTopology {
    pub model_name: String,
    pub is_x3d: bool,
    pub is_vm: bool,
    pub total_cores: u32,
    pub vcache_core_mask: u64,
    pub vcache_l3_size_mb: u32,
    pub all_cores_vcache: bool,
}

impl CpuTopology {
    pub fn detect() -> Self {
        let cpuid = CpuId::new();

        let model_name = cpuid
            .get_processor_brand_string()
            .map(|b| b.as_str().trim().to_string())
            .unwrap_or_else(|| "Unknown CPU".to_string());

        let is_x3d = model_name.contains("X3D");
        let is_vm = detect_hypervisor(&cpuid);

        if is_vm {
            warn!("Hypervisor detected - CPU topology may be inaccurate");
        }

        let (vcache_mask, vcache_l3_mb, total_cores, all_vcache) = if is_x3d {
            detect_vcache_topology()
        } else {
            (0u64, 0u32, num_logical_cores(), false)
        };

        info!(
            "CPU: {} | X3D: {} | VM: {} | V-Cache mask: 0x{:X} | L3: {}MB",
            model_name, is_x3d, is_vm, vcache_mask, vcache_l3_mb
        );

        Self {
            model_name,
            is_x3d,
            is_vm,
            total_cores,
            vcache_core_mask: vcache_mask,
            vcache_l3_size_mb: vcache_l3_mb,
            all_cores_vcache: all_vcache,
        }
    }
}

fn detect_hypervisor(cpuid: &CpuId) -> bool {
    cpuid.get_hypervisor_info().is_some()
}

fn num_logical_cores() -> u32 {
    std::thread::available_parallelism()
        .map(|p| p.get() as u32)
        .unwrap_or(1)
}

#[cfg(target_os = "windows")]
fn detect_vcache_topology() -> (u64, u32, u32, bool) {
    use windows::Win32::System::SystemInformation::{
        GetLogicalProcessorInformationEx, RelationCache, SYSTEM_LOGICAL_PROCESSOR_INFORMATION_EX,
    };

    let mut buffer_size: u32 = 0;
    unsafe {
        let _ = GetLogicalProcessorInformationEx(RelationCache, None, &mut buffer_size);
    }

    if buffer_size == 0 {
        warn!("GetLogicalProcessorInformationEx returned 0 size");
        return fallback_all_cores();
    }

    let mut buffer = vec![0u8; buffer_size as usize];
    let result = unsafe {
        GetLogicalProcessorInformationEx(
            RelationCache,
            Some(buffer.as_mut_ptr() as *mut SYSTEM_LOGICAL_PROCESSOR_INFORMATION_EX),
            &mut buffer_size,
        )
    };

    if result.is_err() {
        warn!("GetLogicalProcessorInformationEx failed");
        return fallback_all_cores();
    }

    let mut l3_caches: Vec<(u64, u32)> = Vec::new();
    let mut offset = 0usize;

    while offset < buffer_size as usize {
        let info = unsafe {
            &*(buffer.as_ptr().add(offset) as *const SYSTEM_LOGICAL_PROCESSOR_INFORMATION_EX)
        };

        if info.Relationship == RelationCache {
            let cache = unsafe { &info.Anonymous.Cache };
            if cache.Level == 3 {
                let group_mask = unsafe { &cache.Anonymous.GroupMasks[0] };
                let mask = group_mask.Mask as u64;
                let size_mb = (cache.CacheSize / (1024 * 1024)) as u32;
                l3_caches.push((mask, size_mb));
                info!("L3 cache found: mask=0x{:X}, size={}MB", mask, size_mb);
            }
        }

        offset += info.Size as usize;
    }

    if l3_caches.is_empty() {
        warn!("No L3 cache entries found");
        return fallback_all_cores();
    }

    let max_l3 = l3_caches.iter().map(|(_, s)| *s).max().unwrap_or(0);
    let all_same_size = l3_caches.iter().all(|(_, s)| *s == max_l3);

    let vcache_mask: u64 = l3_caches
        .iter()
        .filter(|(_, s)| *s == max_l3)
        .map(|(m, _)| *m)
        .fold(0u64, |acc, m| acc | m);

    let total_cores = num_logical_cores();

    (vcache_mask, max_l3, total_cores, all_same_size)
}

#[cfg(not(target_os = "windows"))]
fn detect_vcache_topology() -> (u64, u32, u32, bool) {
    fallback_all_cores()
}

fn fallback_all_cores() -> (u64, u32, u32, bool) {
    let cores = num_logical_cores();
    let mask = if cores >= 64 {
        u64::MAX
    } else {
        (1u64 << cores) - 1
    };
    (mask, 0, cores, true)
}
