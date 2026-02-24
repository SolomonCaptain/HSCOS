use serde_json::json;
use std::fs::File;
use std::io::Write;
use std::path::Path;

#[derive(Serialize, Deserialize, Debug)]
struct HardwareProfile {
    system: SystemInfo,
    pci_devices: Vec<PciDeviceInfo>,
    accelerators: AcceleratorInfo,
    recommendations: Vec<Recommendation>,
    generation_at: String,
}

#[derive(Serialize, Deserialize, Debug)]
struct Recommendation {
    device: String,
    vendor: String,
    model: String,
    suggested_driver: String,
    manual_steps: Vec<String>,
    reference_url: Option<String>,
}

pub fn generate_hardware_profile(output_path: &Path) -> Result<(), Box<dyn std::error::Error>> {
    // 收集所有硬件信息
    let system = collect_system_info();
    let pci_devices = enumerate_pci_devices();
    let accelerators = detect_accelerators();

    // 生成建议
    let mut recommendations = Vec::new();

    // 为 GPU 生成建议
    for gpu in &accelerators.gpus {
        let (driver, steps) = match gpu.vendor.as_str() {
            "NVIDIA" => ("nvidia-driver", vec![
                "Download NVIDIA driver from "https://www.nvidia.com/Download/index.aspx".to_string(),
                "Run the installer: sudo sh NVIDIA-Linux-*.run".to_string(),
                "Verify with: nvidia-smi".to_string(),
            ]),
            "AMD" => ("amdgpu", vec![
                "Install AMD ROCm from https://rocmdocs.amd.com/".to_string(),
                "Or use open-source driver: sudo apt install mesa-opencl-icd".to_string(),
            ]),
            _ => ("generic", vec!["No specific recommendation".to_string()]),
        };

        recommendations.push(Recommendation {
            device: format!("GPU: {}", gpu.model),
            vendor: gpu.vendor.clone(),
            model: gpu.model.clone(),
            suggested_driver: driver.to_string(),
            manual_steps: steps,
            reference_url: None,
        });
    }

    // 为FPGA生成建议
    for fpga in &accelerators.fpgas {
        let (vendor, steps) = match fpga.vendor.as_str() {
            "Xilinx" => ("Xilinx Vivado/Vitis", vec![
                "Download Vivado from Xilinx website".to_string(),
                "Install cable drivers: sudo <Vivado>/data/xicom/cable_drivers/lin64/install_script/install_drivers".to_string(),
            ]),
            "Intel" => ("Intel Quartus", vec![
                "Download Quartus Prime from Intel FPGA website".to_string(),
                "Install USB Blaster drivers".to_string(),
            ]),
            _ => ("openFPGALoader", vec![
                "Consider using open-source tools: openFPGALoader, Yosys".to_string(),
            ]),
        };

        recommendations.push(Recommendation {
            device: format!("FPGA: {} {}", fpga.vendor, fpga.model),
            vendor: fpga.vendor.clone(),
            model: fpga.model.clone(),
            suggested_driver: vendor.to_string(),
            manual_steps: steps,
            reference_url: None,
        });
    }

    // 构建完整的硬件描述文件
    let profile = HardwareProfile {
        system,
        pci_devices,
        accelerators,
        recommendations,
        generated_at: chrono::Local::now().to_rfc3339(),
    };
    
    // 输出JSON
    let json = serde_json::to_string_pretty(&profile)?;
    let mut file = File::create(output_path)?;
    file.write_all(json.as_bytes())?;
    
    println!("Hardware profile generated at: {}", output_path.display());
    println!("Please review the recommendations and install required drivers manually.");
    
    Ok(())
}