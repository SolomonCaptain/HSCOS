use sysinfo::{System, SystemExt, CpuExt, DiskExt, NetworkExt};
use serde::{Serialize, Deserialize};

#[derive(Serialize, Deserialize, Debug)]
struct SystemInfo {
    cpu: CpuInfo,
    memory: MemoryInfo,
    disks: Vec<DiskInfo>,
    networks: Vec<NetworkInfo>,
}

#[derive(Serialize, Deserialize, Debug)]
struct CpuInfo {
    brand: String,
    vendor: String,
    cores: usize,
    frequency: u64,
}

pub fn collect_system_info() -> SystemInfo {
    let mut sys = System::new_all();
    sys.refresh_all();

    // CPU 信息
    let cpu_info = CpuInfo {
        brand: sys.global_cpu_info().brand().to_string(),
        vendor: sys.global_cpu_info().vendor_id().to_string(),
        cores: sys.cpus().len(),
        frequency: sys.global_cpu_info().frequency(),
    };

    // 内存信息
    let memory_info = MemoryInfo {
        total: sys.total_memory(),
        available: sys.available_memory(),
        free: sys.free_memory(),
    };

    // 磁盘信息
    let disks_info = sys.disks().iter().map(|disk| DiskInfo {
        name: disk.name().to_string_lossy().to_string(),
        type_: format!("{:?}", disk.type_()),
        total_space: disk.total_space(),
        available_space: disk.available_space(),
    }).collect();

    // 网络接口信息
    let networks = sys.networks().iter().map(|(name, data)| NetworkInfo {
        name: name.clone(),
        ip_networks: data.ip_networks().iter().map(|ip| ip.to_string()).collect(),
        mac_addr: data.mac_addr().to_string(),
    }).collect();

    SystemInfo {
        cpu: cpu_info,
        memory: memory_info,
        disks,
        networks: networks,
    }
}