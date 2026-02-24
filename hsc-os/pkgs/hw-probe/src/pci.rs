// hsc-os/pkgs/hw-probe/src/pci.rs

use anyhow::Result;
use serde::{Deserialize, Serialize}; // 添加缺失的导入
use std::fs;
use std::path::Path;

#[derive(Debug, Serialize, Deserialize)]
pub struct PciDeviceInfo {
    pub address: String,
    pub vendor_id: String,
    pub device_id: String,
    pub class_id: String,
    pub vendor_name: Option<String>,
    pub device_name: Option<String>,
    pub class_name: Option<String>,
    pub driver: Option<String>,
}

pub fn enumerate_pci_devices() -> Result<Vec<PciDeviceInfo>> {
    let mut devices = Vec::new();
    let pci_root = Path::new("/sys/bus/pci/devices");
    
    if !pci_root.exists() {
        return Ok(devices);
    }
    
    for entry in fs::read_dir(pci_root)? {
        let entry = entry?;
        let device_path = entry.path();
        let address = entry.file_name().to_string_lossy().to_string();
        
        // 读取设备 ID
        let vendor_id = device_path.join("vendor")
            .exists()
            .then(|| fs::read_to_string(&device_path.join("vendor")).ok())
            .flatten()
            .map(|s| s.trim().to_string())
            .unwrap_or_else(|| "Unknown".to_string());
        
        let device_id = device_path.join("device")
            .exists()
            .then(|| fs::read_to_string(&device_path.join("device")).ok())
            .flatten()
            .map(|s| s.trim().to_string())
            .unwrap_or_else(|| "Unknown".to_string());
        
        let class_id = device_path.join("class")
            .exists()
            .then(|| fs::read_to_string(&device_path.join("class")).ok())
            .flatten()
            .map(|s| s.trim().to_string())
            .unwrap_or_else(|| "Unknown".to_string());
        
        // 检查是否有驱动
        let driver = device_path.join("driver")
            .exists()
            .then(|| fs::read_to_string(&device_path.join("driver")).ok())
            .flatten()
            .map(|s| s.trim().to_string());
        
        // 尝试从 pci.ids 获取设备名称
        let (vendor_name, device_name, class_name) = get_pci_names(&vendor_id, &device_id, &class_id);
        
        devices.push(PciDeviceInfo {
            address,
            vendor_id,
            device_id,
            class_id,
            vendor_name,
            device_name,
            class_name,
            driver,
        });
    }
    
    Ok(devices)
}

fn get_pci_names(vendor_id: &str, device_id: &str, class_id: &str) -> (Option<String>, Option<String>, Option<String>) {
    // 尝试从 /usr/share/misc/pci.ids 读取 PCI 设备信息
    let pci_ids_path = Path::new("/usr/share/misc/pci.ids");
    if !pci_ids_path.exists() {
        return (None, None, None);
    }
    
    if let Ok(pci_ids) = fs::read_to_string(pci_ids_path) {
        let mut vendor_name = None;
        let mut device_name = None;
        let mut class_name = None;
        
        // 查找供应商名称
        for line in pci_ids.lines() {
            if line.starts_with(vendor_id) {
                if let Some(name) = line.split_whitespace().nth(1) {
                    vendor_name = Some(name.to_string());
                }
                break;
            }
        }
        
        // 查找设备名称
        if vendor_name.is_some() {
            let mut found_vendor = false;
            for line in pci_ids.lines() {
                if line.starts_with(vendor_id) {
                    found_vendor = true;
                    continue;
                }
                
                if found_vendor {
                    // 检查是否是设备行（以两个空格开头）
                    if line.starts_with("  ") && line.starts_with(&format!("  {}", device_id)) {
                        if let Some(name) = line.split_whitespace().nth(1) {
                            device_name = Some(name.to_string());
                        }
                        break;
                    }
                    
                    // 如果遇到新的供应商，停止查找
                    if !line.starts_with("  ") && !line.starts_with("\t") {
                        break;
                    }
                }
            }
        }
        
        // 查找类别名称
        for line in pci_ids.lines() {
            if line.starts_with("C ") && line[2..].starts_with(class_id) {
                if let Some(name) = line.split_whitespace().nth(1) {
                    class_name = Some(name.to_string());
                }
                break;
            }
        }
        
        return (vendor_name, device_name, class_name);
    }
    
    (None, None, None)
}