use hardware_query::{HardwareInfo, GPUInfo, FPGAInfo, NPUInfo};

#[derive(Serialize, Deserialize, Debug)]
struct AcceleratorInfo {
    gpus: Vec<GpuDetails>,
    fpgas: Vec<FpgaDetails>,
    npus: Vec<NpuDetails>,
}

#[derive(Serialize, Deserialize, Debug)]
struct GpuDetails {
    vendor: String,
    model: String,
    memory_gb: f32,
    compute_units: u32,
    driver_version: Option<String>,
};

pub fn detect_accelerators() -> AcceleratorInfo {
    // hardware_query::HardwareInfo::query() 会收集所有硬件信息 [citation:4]
    let hw_info = HardwareInfo::query().expect("未找到硬件信息");

    // GPU 信息
    let gpus = hw_info.gpus.iter().map(|gpu| GpuDetails {
        vendor: gpu.vendor.to_string(),
        model: gpu.model_name.to_string(),
        memory_gb: gpu.memory_gb,
        compute_units: gpu.compute_units,
        driver_version: gpu.driver_version.map(|s| s.to_string()),
    }).collect();

    // FPGA 信息
    let fpgas = hw_info.fpgas.iter().map(|fpga| FpgaDetails {
        vendor: format!("{:?}", fpga.vendor()),
        family: format!("{:?}", fpga.family()),
        interface: format!("{:?}", fpga.interface()),
        model: fpga.model_name.to_string(),
    }).collect();

    // NPU 信息
    let npus = hw_info.npus.iter().map(|npu| NpuDetails {
        vendor: format!("{:?}", npu.vendor()),
        architecture: format!("{:?}", npu.architecture()),
        model: npu.model_name.to_string(),
        cores: npu.cores(),
    }).collect();

    AcceleratorInfo { gpus, fpgas, npus }
}