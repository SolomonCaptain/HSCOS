// hsc-os/pkgs/hw-probe/src/storage.rs

use anyhow::Result;
use serde::{Deserialize, Serialize};
use std::fs;
use std::path::Path;
use std::process::Command;

#[derive(Debug, Serialize, Deserialize)]
pub struct StorageInfo {
    pub name: String,
    pub model: Option<String>,
    pub serial: Option<String>,
    pub size: Option<u64>,
    pub rotation_rate: Option<u32>,
    pub temperature: Option<f32>,
    pub partitions: Vec<PartitionInfo>,
}

#[derive(Debug, Serialize, Deserialize)]
pub struct PartitionInfo {
    pub name: String,
    pub size: Option<u64>,
    pub filesystem: Option<String>,
    pub mount_point: Option<String>,
    pub is_boot: bool,
}

pub fn enumerate_storage_info() -> Result<Vec<StorageInfo>> {
    let mut storage_devices = Vec::new();
    let block_root = Path::new("/sys/block");
    
    if !block_root.exists() {
        return Ok(storage_devices);
    }
    
    for entry in fs::read_dir(block_root)? {
        let entry = entry?;
        let device_name = entry.file_name().to_string_lossy().to_string();
        let device_path = entry.path();
        
        // 跳过虚拟设备
        if device_name.starts_with("loop") || device_name.starts_with("ram") {
            continue;
        }
        
        // 读取设备信息
        let size = device_path.join("size")
            .exists()
            .then(|| fs::read_to_string(&device_path.join("size")).ok())
            .flatten()
            .and_then(|s| s.trim().parse::<u64>().ok())
            .map(|sectors| sectors * 512); // 转换为字节
        
        // 读取设备模型和序列号
        let model = device_path.join("device/model")
            .exists()
            .then(|| fs::read_to_string(&device_path.join("device/model")).ok())
            .flatten()
            .map(|s| s.trim().to_string());
        
        let serial = device_path.join("device/serial")
            .exists()
            .then(|| fs::read_to_string(&device_path.join("device/serial")).ok())
            .flatten()
            .map(|s| s.trim().to_string());
        
        // 使用 smartctl 获取旋转速率和温度
        let rotation_rate = get_rotation_rate(&device_name);
        let temperature = get_temperature(&device_name);
        
        // 读取分区信息
        let partitions = get_partitions(&device_name);
        
        storage_devices.push(StorageInfo {
            name: device_name,
            model,
            serial,
            size,
            rotation_rate,
            temperature,
            partitions,
        });
    }
    
    Ok(storage_devices)
}

fn get_rotation_rate(device_name: &str) -> Option<u32> {
    let output = Command::new("smartctl")
        .arg("-i")
        .arg(format!("/dev/{}", device_name))
        .output();
    
    if let Ok(output) = output {
        if output.status.success() {
            let output_str = String::from_utf8_lossy(&output.stdout);
            for line in output_str.lines() {
                if line.contains("Rotation Rate:") {
                    if let Some(rate_str) = line.split(':').nth(1) {
                        let rate_str = rate_str.trim();
                        let rate = rate_str.split_whitespace()
                            .next()
                            .and_then(|s| s.parse::<u32>().ok());
                        
                        return rate;
                    }
                }
            }
        }
    }
    
    None
}

fn get_temperature(device_name: &str) -> Option<f32> {
    let output = Command::new("smartctl")
        .arg("-a")
        .arg(format!("/dev/{}", device_name))
        .output();
    
    if let Ok(output) = output {
        if output.status.success() {
            let output_str = String::from_utf8_lossy(&output.stdout);
            for line in output_str.lines() {
                if line.contains("Temperature:") {
                    if let Some(temp_str) = line.split(':').nth(1) {
                        let temp_str = temp_str.trim();
                        let temp = temp_str.split_whitespace()
                            .next()
                            .and_then(|s| s.parse::<f32>().ok());
                        
                        return temp;
                    }
                }
            }
        }
    }
    
    None
}

fn get_partitions(device_name: &str) -> Vec<PartitionInfo> {
    let mut partitions = Vec::new();
    // 修复：先创建一个变量来延长 String 的生命周期
    let device_path_str = format!("/sys/block/{}/", device_name);
    let device_path = Path::new(&device_path_str);
    
    // 读取分区信息
    if let Ok(entries) = fs::read_dir(device_path) {
        for entry in entries.flatten() {
            // 修复：立即转换为 String 以延长生命周期
            let partition_name = entry.file_name().to_string_lossy().to_string();
            
            // 只处理分区
            if !partition_name.starts_with(&format!("{}{}", device_name, "p")) && 
               !partition_name.starts_with(&format!("{}{}", device_name, ".")) {
                continue;
            }
            
            let partition_path = entry.path();
            
            // 读取分区大小
            let size = partition_path.join("size")
                .exists()
                .then(|| fs::read_to_string(&partition_path.join("size")).ok())
                .flatten()
                .and_then(|s| s.trim().parse::<u64>().ok())
                .map(|sectors| sectors * 512); // 转换为字节
            
            // 检查是否为启动分区
            let is_boot = check_is_boot(&partition_name);
            
            // 获取文件系统和挂载点
            let (filesystem, mount_point) = get_filesystem_and_mount(&partition_name);
            
            partitions.push(PartitionInfo {
                name: partition_name,
                size,
                filesystem,
                mount_point,
                is_boot,
            });
        }
    }
    
    partitions
}

fn check_is_boot(partition_name: &str) -> bool {
    // 使用 lsblk 检查是否为启动分区
    let output = Command::new("lsblk")
        .arg("-o")
        .arg("NAME,MOUNTPOINT")
        .arg("-l")
        .output();
    
    if let Ok(output) = output {
        if output.status.success() {
            let output_str = String::from_utf8_lossy(&output.stdout);
            return output_str.lines()
                .any(|line| line.contains(partition_name) && line.contains("/boot"));
        }
    }
    
    false
}

fn get_filesystem_and_mount(partition_name: &str) -> (Option<String>, Option<String>) {
    // 使用 lsblk 获取文件系统和挂载点
    let output = Command::new("lsblk")
        .arg("-o")
        .arg("NAME,FSTYPE,MOUNTPOINT")
        .arg("-l")
        .output();
    
    if let Ok(output) = output {
        if output.status.success() {
            let output_str = String::from_utf8_lossy(&output.stdout);
            for line in output_str.lines() {
                if line.starts_with(partition_name) {
                    let parts: Vec<&str> = line.split_whitespace().collect();
                    if parts.len() >= 3 {
                        let filesystem = if parts.len() > 1 && !parts[1].is_empty() {
                            Some(parts[1].to_string())
                        } else {
                            None
                        };
                        
                        let mount_point = if parts.len() > 2 && !parts[2].is_empty() {
                            Some(parts[2].to_string())
                        } else {
                            None
                        };
                        
                        return (filesystem, mount_point);
                    }
                }
            }
        }
    }
    
    (None, None)
}