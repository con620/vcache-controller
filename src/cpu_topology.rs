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

        let total_cores = num_logical_cores();

        // Detect L3 cache info from CPUID (for display)
        let (vcache_l3_mb, _) = detect_l3_from_cpuid(&cpuid);

        // Try OS-level V-Cache detection first (accurate per-CCD mask),
        // fall back to heuristic based on core count
        let vcache_mask = if is_x3d {
            detect_vcache_mask_from_os().unwrap_or_else(|| {
                warn!("OS cache topology unavailable, using core count heuristic");
                compute_vcache_mask(true, total_cores)
            })
        } else {
            0
        };

        // All cores have V-Cache if the mask covers every logical core
        let all_cores_mask = if total_cores >= 64 {
            u64::MAX
        } else {
            (1u64 << total_cores) - 1
        };
        let all_cores_vcache = vcache_mask != 0 && vcache_mask == all_cores_mask;

        info!(
            "CPU: {} | X3D: {} | VM: {} | V-Cache mask: 0x{:X} | L3: {}MB | all_vcache: {}",
            model_name, is_x3d, is_vm, vcache_mask, vcache_l3_mb, all_cores_vcache
        );

        Self {
            model_name,
            is_x3d,
            is_vm,
            total_cores,
            vcache_core_mask: vcache_mask,
            vcache_l3_size_mb: vcache_l3_mb,
            all_cores_vcache,
        }
    }

    /// Allow manual override of V-Cache core mask
    pub fn with_manual_mask(mut self, mask: u64) -> Self {
        self.vcache_core_mask = mask;
        self
    }
}

/// Detect V-Cache core mask via Windows GetLogicalProcessorInformation.
///
/// Queries L3 cache entries from the OS. L3 caches >= 64MB are assumed to be
/// V-Cache CCDs. Returns the combined processor mask for all V-Cache L3 groups.
#[cfg(target_os = "windows")]
fn detect_vcache_mask_from_os() -> Option<u64> {
    use windows::Win32::System::SystemInformation::{
        GetLogicalProcessorInformation, RelationCache, SYSTEM_LOGICAL_PROCESSOR_INFORMATION,
    };

    unsafe {
        // First call to get required buffer size
        let mut size: u32 = 0;
        let _ = GetLogicalProcessorInformation(None, &mut size);

        if size == 0 {
            return None;
        }

        let count = size as usize / std::mem::size_of::<SYSTEM_LOGICAL_PROCESSOR_INFORMATION>();
        let mut buffer = vec![SYSTEM_LOGICAL_PROCESSOR_INFORMATION::default(); count];

        if GetLogicalProcessorInformation(Some(buffer.as_mut_ptr()), &mut size).is_err() {
            return None;
        }

        let mut vcache_mask: u64 = 0;
        let mut max_l3_size: u32 = 0;

        for info in &buffer {
            if info.Relationship == RelationCache {
                let cache = info.Anonymous.Cache;
                if cache.Level == 3 {
                    info!(
                        "L3 cache: {} MB, processor mask: 0x{:X}",
                        cache.Size / (1024 * 1024),
                        info.ProcessorMask
                    );
                    if cache.Size > max_l3_size {
                        max_l3_size = cache.Size;
                    }
                    // V-Cache L3 is >= 64MB (96MB on 9800X3D, 64MB on 7800X3D)
                    if cache.Size >= 64 * 1024 * 1024 {
                        vcache_mask |= info.ProcessorMask as u64;
                    }
                }
            }
        }

        if vcache_mask != 0 {
            info!("OS-detected V-Cache mask: 0x{:X}", vcache_mask);
            Some(vcache_mask)
        } else {
            None
        }
    }
}

#[cfg(not(target_os = "windows"))]
fn detect_vcache_mask_from_os() -> Option<u64> {
    None
}

/// Heuristic fallback: compute V-Cache core mask from core count.
///
/// Single-CCD X3D (<=16 logical cores): all cores have V-Cache.
/// Dual-CCD X3D (>16 logical cores): assume CCD0 (first half) has V-Cache.
pub fn compute_vcache_mask(is_x3d: bool, total_logical_cores: u32) -> u64 {
    if !is_x3d {
        return 0;
    }

    let vcache_cores = if total_logical_cores > 16 {
        total_logical_cores / 2
    } else {
        total_logical_cores
    };

    if vcache_cores >= 64 {
        u64::MAX
    } else {
        (1u64 << vcache_cores) - 1
    }
}

fn detect_hypervisor(cpuid: &CpuId<raw_cpuid::CpuIdReaderNative>) -> bool {
    cpuid.get_hypervisor_info().is_some()
}

fn num_logical_cores() -> u32 {
    std::thread::available_parallelism()
        .map(|p| p.get() as u32)
        .unwrap_or(1)
}

fn detect_l3_from_cpuid(cpuid: &CpuId<raw_cpuid::CpuIdReaderNative>) -> (u32, bool) {
    // Try to get L3 cache size from CPUID cache parameters
    if let Some(caches) = cpuid.get_cache_parameters() {
        let mut max_l3_kb: u32 = 0;
        for cache in caches {
            let cache_level: u8 = cache.level();
            if cache_level == 3 {
                let ways = cache.associativity();
                let partitions = cache.physical_line_partitions();
                let line_size = cache.coherency_line_size();
                let sets = cache.sets();
                let size_kb = ((ways * partitions * line_size * sets) / 1024) as u32;
                if size_kb > max_l3_kb {
                    max_l3_kb = size_kb;
                }
            }
        }
        if max_l3_kb > 0 {
            let size_mb = max_l3_kb / 1024;
            // V-Cache CPUs have 96MB (9800X3D) or 64MB (7800X3D) L3
            let is_vcache = size_mb >= 64;
            return (size_mb, is_vcache);
        }
    }
    (0, false)
}
