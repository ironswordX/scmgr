use sinf::system::{System, RefreshKind, CpuRefreshKind, MemoryRefreshKind};
use hardware_query::{HardwareInfo, HardwareQueryError, GPUType};

#[derive(Debug)]
pub struct OSDistroInfo {
    pub id: String,
    pub id_like: Vec<String>
}
#[derive(Debug)]
pub struct OSInfo {
    pub kernel: String,
    pub os: String,
    pub distro: OSDistroInfo
}
pub fn os_info() -> Result<OSInfo, sinf::Error> {
    Ok(OSInfo {
        kernel: System::kernel_version()?,
        os: format!("{} {}", System::name()?, System::os_version()?),
        distro: OSDistroInfo {
            id: System::distribution_id(),
            id_like: System::distribution_id_like()
        }
    })
}

#[derive(Debug)]
pub struct CPULogicalCoreFreqInfo {
    pub min_mhz: Option<u64>,
    pub max_mhz: Option<u64>
}
#[derive(Debug)]
pub struct CPULogicalCoreInfo {
    pub index: usize,
    pub governor: Option<String>,
    pub freq: CPULogicalCoreFreqInfo
}
#[derive(Debug)]
pub struct CPUCoreCount {
    pub physical: u32,
    pub logical: u32
}
#[derive(Debug)]
pub struct CPUInfo {
    pub name: String,
    pub brand: String,
    pub core_count: CPUCoreCount,
    pub logical_cores: Vec<CPULogicalCoreInfo>
}
pub fn cpu_info() -> Result<CPUInfo, Box<dyn std::error::Error>> {
    let mut sys: System = System::new_with_specifics(RefreshKind::nothing().with_cpu(CpuRefreshKind::everything()))?;
    sys.refresh_cpu_all();

    let mut logical_cores: Vec<CPULogicalCoreInfo> = Vec::new();
    for (index, cpu) in sys.cpu_details().per_cpu.iter().enumerate() {
        logical_cores.push(CPULogicalCoreInfo {
            index,
            governor: cpu.governor.clone(),
            freq: CPULogicalCoreFreqInfo { min_mhz: cpu.min_frequency_mhz, max_mhz: cpu.max_frequency_mhz }
        })
    }
    
    let details: HardwareInfo = HardwareInfo::query()?;
    Ok(CPUInfo {
        name: details.cpu.model_name,
        brand: details.cpu.brand,
        core_count: CPUCoreCount { physical: details.cpu.physical_cores, logical: details.cpu.logical_cores },
        logical_cores
    })
}

#[derive(Debug)]
pub struct MemInfo {
    pub physical_size: u64,
    pub swap_size: u64,
    pub total_size: u64,
}
pub fn mem_info() -> Result<MemInfo, sinf::Error> {
    let mut sys: System = System::new_with_specifics(RefreshKind::nothing().with_memory(MemoryRefreshKind::everything()))?;
    sys.refresh_memory();

    Ok(MemInfo { physical_size: sys.total_memory(), swap_size: sys.total_swap(), total_size: sys.total_memory() + sys.total_swap() })
}

#[derive(Debug)]
pub struct GPUInfo {
    pub vendor: String,
    pub model: String,
    pub vram: u64,
}
pub fn gpu_info() -> Result<Vec<GPUInfo>, HardwareQueryError> {
    Ok(
        HardwareInfo::query()?.gpus().iter().filter(|gpu | gpu.r#gpu_type == GPUType::Discrete).map(|gpu| GPUInfo {
            vendor: gpu.vendor.to_string(),
            model: gpu.model_name.to_string(),
            vram: gpu.memory_mb * 1024 * 1024,
        }).collect()
    )
}

#[derive(Debug)]
pub struct DeviceInfo {
    pub os: OSInfo,
    pub cpu: CPUInfo,
    pub mem: MemInfo,
    pub gpu: Vec<GPUInfo>
}
pub fn device_info() -> Result<DeviceInfo, Box<dyn std::error::Error>> {
    Ok(DeviceInfo { os: self::os_info()?, cpu: self::cpu_info()?, mem: self::mem_info()?, gpu: self::gpu_info()? })
}