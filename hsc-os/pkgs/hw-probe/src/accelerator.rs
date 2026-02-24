// hsc-os/pkgs/hw-probe/src/accelerator.rs

use anyhow::Result;
use serde::{Deserialize, Serialize}; // 添加缺失的导入
use std::fs;
use std::path::Path;

#[derive(Debug, Serialize, Deserialize)]
pub struct AcceleratorInfo {
    pub name: String,
    pub vendor: Option<String>,
    pub device_id: Option<String>,
    pub driver: Option<String>,
    pub details: Option<GpuDetails>,
}

#[derive(Debug, Serialize, Deserialize)]
pub struct GpuDetails {
    pub model: Option<String>,
    pub vram_size: Option<u64>,
    pub clock_speed: Option<u32>,
    pub temperature: Option<f32>,
    pub power_usage: Option<f32>,
}

pub fn enumerate_accelerators() -> Result<Vec<AcceleratorInfo>> {
    let mut accelerators = Vec::new();
    let pci_root = Path::new("/sys/bus/pci/devices");
    
    if !pci_root.exists() {
        return Ok(accelerators);
    }
    
    for entry in fs::read_dir(pci_root)? {
        let entry = entry?;
        let device_path = entry.path();
        
        // 检查是否为 GPU 设备
        if let Some(class) = device_path.join("class")
            .exists()
            .then(|| fs::read_to_string(&device_path.join("class")).ok())
            .flatten()
            .map(|s| s.trim().to_string()) {
            
            // VGA 兼容控制器 (0x0300) 或 3D 控制器 (0x0302)
            if class == "0x0300" || class == "0x0302" {
                let device_name = entry.file_name().to_string_lossy().to_string();
                
                // 读取设备信息
                let vendor = device_path.join("vendor")
                    .exists()
                    .then(|| fs::read_to_string(&device_path.join("vendor")).ok())
                    .flatten()
                    .map(|s| s.trim().to_string());
                
                let device_id = device_path.join("device")
                    .exists()
                    .then(|| fs::read_to_string(&device_path.join("device")).ok())
                    .flatten()
                    .map(|s| s.trim().to_string());
                
                let driver = device_path.join("driver")
                    .exists()
                    .then(|| fs::read_to_string(&device_path.join("driver")).ok())
                    .flatten()
                    .map(|s| s.trim().to_string());
                
                // 获取 GPU 详细信息
                let details = extract_gpu_details(&device_path, &device_name).ok();
                
                accelerators.push(AcceleratorInfo {
                    name: device_name,
                    vendor,
                    device_id,
                    driver,
                    details,
                });
            }
        }
    }
    
    Ok(accelerators)
}

fn extract_gpu_details(sysfs_path: &Path, _address: &str) -> Result<GpuDetails> {
    let mut model = None;
    let mut vram_size = None;
    let clock_speed = None; // 移除 mut 修饰符
    let mut temperature = None;
    let mut power_usage = None;
    
    // 尝试从 DRM 子系统获取信息
    let drm_path = sysfs_path.join("drm");
    if drm_path.exists() {
        // 尝试读取 GPU 模型
        if let Ok(card) = fs::read_dir(&drm_path) {
            for entry in card.flatten() {
                let card_name = entry.file_name().to_string_lossy().to_string(); // 修复生命周期问题
                if card_name.starts_with("card") {
                    let card_path = entry.path();
                    
                    // 尝试读取设备名称
                    if let Ok(device_name) = fs::read_to_string(card_path.join("device/name")) {
                        model = Some(device_name.trim().to_string());
                    }
                    
                    // 尝试读取显存信息
                    if let Ok(mem_info) = fs::read_to_string(card_path.join("device/mem_info_vram_total")) {
                        if let Ok(vram) = mem_info.trim().parse::<u64>() {
                            vram_size = Some(vram);
                        }
                    }
                    
                    break;
                }
            }
        }
    }
    
    // 尝试从 hwmon 获取温度和功耗信息
    let hwmon_path = sysfs_path.join("hwmon");
    if hwmon_path.exists() {
        if let Ok(hwmon) = fs::read_dir(&hwmon_path) {
            for entry in hwmon.flatten() {
                let hwmon_device_path = entry.path();
                
                // 读取温度
                if let Ok(temp_input) = fs::read_to_string(hwmon_device_path.join("temp1_input")) {
                    if let Ok(temp) = temp_input.trim().parse::<f32>() {
                        temperature = Some(temp / 1000.0); // 转换为摄氏度
                    }
                }
                
                // 读取功耗
                if let Ok(power_input) = fs::read_to_string(hwmon_device_path.join("power1_input")) {
                    if let Ok(power) = power_input.trim().parse::<f32>() {
                        power_usage = Some(power / 1000000.0); // 转换为瓦特
                    }
                }
                
                break;
            }
        }
    }
    
    Ok(GpuDetails {
        model,
        vram_size,
        clock_speed,
        temperature,
        power_usage,
    })
}