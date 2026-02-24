use anyhow::Result;
use serde::{Serialize, Deserialize};
use serde_json::json;
use std::fs::File;
use std::io::Write;
use std::path::Path;
use chrono::Local;

use crate::system::SystemInfo;
use crate::pci::PciDeviceInfo;
use crate::accelerator::AcceleratorDetails;

#[derive(Serialize, Deserialize, Debug)]
pub struct Recommendation {
    pub device: String,
    pub vendor: String,
    pub model: String,
    pub suggested_driver: String,
    pub manual_steps: Vec<String>,
    pub reference_url: Option<String>,
}

pub fn write_json(
    path: &Path,
    system: &SystemInfo,
    pci_devices: &[PciDeviceInfo],
    accelerators: &[AcceleratorDetails],
    recommendations: &[Recommendation],
) -> Result<()> {
    let profile = json!({
        "system": system,
        "pci_devices": pci_devices,
        "accelerators": accelerators,
        "recommendations": recommendations,
        "generated_at": Local::now().to_rfc3339(),
    });

    let file = File::create(path)?;
    serde_json::to_writer_pretty(file, &profile)?;
    Ok(())
}

pub fn write_readme(
    path: &Path,
    pci_devices: &[PciDeviceInfo],
    accelerators: &[AcceleratorDetails],
    recommendations: &[Recommendation],
) -> Result<()> {
    let mut content = String::new();

    content.push_str("Hardware Probe Results\n");
    content.push_str("======================\n\n");
    content.push_str("This system has generated a detailed hardware profile at:\n");
    content.push_str("/etc/simhw-config.json\n\n");

    content.push_str("Detected Devices:\n");
    content.push_str("-----------------\n");
    for pci in pci_devices.iter().filter(|d| !d.device_type.contains("Bridge")) {
        content.push_str(&format!("- {}: {} [vendor={:#04x}, device={:#04x}]\n",
            pci.address, pci.device_type, pci.vendor_id, pci.device_id));
    }

    content.push_str("\nAccelerators:\n");
    content.push_str("-------------\n");
    for acc in accelerators {
        match acc {
            AcceleratorDetails::Gpu(g) => {
                content.push_str(&format!("- GPU: VRAM = {:?} bytes, Driver = {:?}\n", g.vram_bytes, g.driver));
            }
            AcceleratorDetails::Fpga(f) => {
                content.push_str(&format!("- FPGA: Interface = {}, Model = {:?}\n", f.interface, f.model));
            }
            AcceleratorDetails::Npu(n) => {
                content.push_str(&format!("- NPU: Cores = {:?}, Driver = {:?}\n", n.cores, n.driver));
            }
        }
    }

    content.push_str("\nDriver Installation Recommendations:\n");
    content.push_str("-----------------------------------\n");
    for rec in recommendations {
        content.push_str(&format!("\nDevice: {}\n", rec.device));
        content.push_str(&format!("  Suggested driver: {}\n", rec.suggested_driver));
        content.push_str("  Steps:\n");
        for step in &rec.manual_steps {
            content.push_str(&format!("    - {}\n", step));
        }
        if let Some(url) = &rec.reference_url {
            content.push_str(&format!("  Reference: {}\n", url));
        }
    }

    content.push_str("\nNote: Some devices may require manual driver installation.\n");
    content.push_str("Please refer to vendor documentation for detailed instructions.\n");

    let mut file = File::create(path)?;
    file.write_all(content.as_bytes())?;
    Ok(())
}

pub fn generate_recommendations(
    pci_devices: &[PciDeviceInfo],
    accelerators: &[AcceleratorDetails],
) -> Vec<Recommendation> {
    let mut recs = Vec::new();

    for pci in pci_devices {
        if pci.device_type.contains("GPU") {
            let vendor_str = format!("{:#04x}", pci.vendor_id);
            let (driver, steps, url) = match pci.vendor_id {
                0x10de => ( // NVIDIA
                    "nvidia-driver",
                    vec![
                        "Download driver from https://www.nvidia.com/Download/index.aspx".to_string(),
                        "Run: sudo sh NVIDIA-Linux-*.run".to_string(),
                        "Verify: nvidia-smi".to_string(),
                    ],
                    Some("https://www.nvidia.com/Download/index.aspx".to_string()),
                ),
                0x1002 => ( // AMD
                    "amdgpu / ROCm",
                    vec![
                        "Install ROCm from https://rocmdocs.amd.com/".to_string(),
                        "Or use open-source driver: sudo apt install mesa-opencl-icd".to_string(),
                    ],
                    Some("https://rocmdocs.amd.com/".to_string()),
                ),
                0x8086 => ( // Intel
                    "intel-media-driver",
                    vec![
                        "Install Intel graphics driver: sudo apt install intel-media-va-driver".to_string(),
                        "For OpenCL: sudo apt install intel-opencl-icd".to_string(),
                    ],
                    Some("https://dgpu-docs.intel.com/".to_string()),
                ),
                _ => (
                    "generic",
                    vec!["Check vendor documentation for driver installation.".to_string()],
                    None,
                ),
            };

            recs.push(Recommendation {
                device: format!("GPU at {}", pci.address),
                vendor: vendor_str,
                model: format!("{:#04x}:{:#04x}", pci.vendor_id, pci.device_id),
                suggested_driver: driver.to_string(),
                manual_steps: steps,
                reference_url: url,
            });
        } else if pci.device_type.contains("FPGA") {
            let vendor_str = format!("{:#04x}", pci.vendor_id);
            let (driver, steps, url) = match pci.vendor_id {
                0x10ee => ( // Xilinx
                    "Xilinx Vivado / XRT",
                    vec![
                        "Download Vivado from Xilinx website (requires account)".to_string(),
                        "Install XRT (Xilinx Runtime) and flash card".to_string(),
                        "Verify: xbutil examine".to_string(),
                    ],
                    Some("https://www.xilinx.com/support/download.html".to_string()),
                ),
                0x1172 | 0x8086 => ( // Intel / Altera
                    "Intel Quartus / OPAE",
                    vec![
                        "Download Quartus Prime from Intel FPGA website".to_string(),
                        "Install OPAE (Open Programmable Acceleration Engine)".to_string(),
                        "Verify: fpgainfo".to_string(),
                    ],
                    Some("https://www.intel.com/content/www/us/en/software/programmable/quartus-prime/download.html".to_string()),
                ),
                _ => (
                    "openFPGALoader / Yosys",
                    vec![
                        "Consider using open-source tools: openFPGALoader, Yosys, nextpnr".to_string(),
                        "Check if your FPGA is supported by the open-source toolchain".to_string(),
                    ],
                    Some("https://github.com/trabucayre/openFPGALoader".to_string()),
                ),
            };
            recs.push(Recommendation {
                device: format!("FPGA at {}", pci.address),
                vendor: vendor_str,
                model: format!("{:#04x}:{:#04x}", pci.vendor_id, pci.device_id),
                suggested_driver: driver.to_string(),
                manual_steps: steps,
                reference_url: url,
            });
        }
    }

    // 为 NPU 添加默认建议（未匹配到具体 vendor 时）
    for acc in accelerators {
        match acc {
            AcceleratorDetails::Npu(_n) => {
                recs.push(Recommendation {
                    device: "NPU".to_string(),
                    vendor: "Unknown".to_string(),
                    model: "Unknown".to_string(),
                    suggested_driver: "Check vendor documentation".to_string(),
                    manual_steps: vec!["Install NPU driver from vendor (e.g., Intel OpenVINO, NVIDIA TensorRT)".to_string()],
                    reference_url: None,
                });
            }
            _ => {}
        }
    }

    recs
}