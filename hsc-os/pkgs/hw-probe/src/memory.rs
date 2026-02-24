// hsc-os/pkgs/hw-probe/src/memory.rs

use anyhow::Result;
use serde::{Deserialize, Serialize}; // 添加缺失的导入
use std::fs;
use std::path::Path;

#[derive(Debug, Serialize, Deserialize)]
pub struct MemoryInfo {
    pub total_memory: u64,
    pub available_memory: u64,
    pub dimms: Vec<DimmInfo>,
}

#[derive(Debug, Serialize, Deserialize)]
pub struct DimmInfo {
    pub slot: String,
    pub size_bytes: Option<u64>,
    pub dimm_type: Option<String>,
    pub manufacturer: Option<String>,
}

pub fn enumerate_memory_info() -> Result<MemoryInfo> {
    let mut total_memory = 0u64;
    let mut available_memory = 0u64;
    let mut dimms = Vec::new();

    // 读取总内存和可用内存
    if let Ok(meminfo) = fs::read_to_string("/proc/meminfo") {
        for line in meminfo.lines() {
            if line.starts_with("MemTotal:") {
                if let Some(value) = line.split_whitespace().nth(1) {
                    if let Ok(kb) = value.parse::<u64>() {
                        total_memory = kb * 1024; // 转换为字节
                    }
                }
            } else if line.starts_with("MemAvailable:") {
                if let Some(value) = line.split_whitespace().nth(1) {
                    if let Ok(kb) = value.parse::<u64>() {
                        available_memory = kb * 1024; // 转换为字节
                    }
                }
            }
        }
    }

    // 读取 DIMM 信息
    let dimm_root = Path::new("/sys/devices/system/edac/mc");
    if dimm_root.exists() {
        for entry in fs::read_dir(dimm_root)? {
            let entry = entry?;
            let mc_path = entry.path();
            
            // 查找 DIMM 信息
            for dimm_entry in fs::read_dir(&mc_path)? {
                let dimm_entry = dimm_entry?;
                let dimm_path = dimm_entry.path();
                
                if dimm_path.file_name()
                    .and_then(|n| n.to_str())
                    .map(|n| n.starts_with("dimm"))
                    .unwrap_or(false) {
                    
                    let slot = dimm_path.file_name()
                        .and_then(|n| n.to_str())
                        .unwrap_or("unknown")
                        .to_string();
                    
                    let size_bytes = dimm_path.join("size_bytes")
                        .exists()
                        .then(|| fs::read_to_string(&dimm_path.join("size_bytes")).ok())
                        .flatten()
                        .and_then(|s| s.trim().parse::<u64>().ok());
                    
                    let dimm_type = dimm_path.join("dimm_type")
                        .exists()
                        .then(|| fs::read_to_string(&dimm_path.join("dimm_type")).ok())
                        .flatten()
                        .map(|s| s.trim().to_string());
                    
                    let manufacturer = dimm_path.join("manufacturer")
                        .exists()
                        .then(|| fs::read_to_string(&dimm_path.join("manufacturer")).ok())
                        .flatten()
                        .map(|s| s.trim().to_string());
                    
                    dimms.push(DimmInfo {
                        slot,
                        size_bytes,
                        dimm_type,
                        manufacturer,
                    });
                }
            }
        }
    }

    Ok(MemoryInfo {
        total_memory,
        available_memory,
        dimms,
    })
}