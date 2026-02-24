// hsc-os/pkgs/hw-probe/src/cpu.rs

use anyhow::Result;
use serde::{Deserialize, Serialize}; // 添加缺失的导入
use std::fs;
use std::path::Path;

#[derive(Debug, Serialize, Deserialize)]
pub struct CpuInfo {
    pub model: String,
    pub vendor: String,
    pub cores: u32,
    pub threads: u32,
    pub frequency: Option<f32>,
    pub caches: Vec<CacheInfo>,
    pub features: Vec<String>,
}

#[derive(Debug, Serialize, Deserialize)]
pub struct CacheInfo {
    pub level: u32,
    pub size: Option<u64>,
    pub type_: String,
    pub cores_per_cache: Option<u32>,
}

pub fn enumerate_cpu_info() -> Result<CpuInfo> {
    let mut model = String::from("Unknown");
    let mut vendor = String::from("Unknown");
    let mut cores = 0u32;
    let mut threads = 0u32;
    let mut frequency = None;
    let mut caches = Vec::new();
    let mut features = Vec::new();
    
    // 从 /proc/cpuinfo 读取 CPU 信息
    if let Ok(cpuinfo) = fs::read_to_string("/proc/cpuinfo") {
        for line in cpuinfo.lines() {
            if line.starts_with("model name") {
                if let Some(value) = line.split(':').nth(1) {
                    model = value.trim().to_string();
                }
            } else if line.starts_with("vendor_id") {
                if let Some(value) = line.split(':').nth(1) {
                    vendor = value.trim().to_string();
                }
            } else if line.starts_with("cpu cores") {
                if let Some(value) = line.split(':').nth(1) {
                    if let Ok(core_count) = value.trim().parse::<u32>() {
                        cores = core_count;
                    }
                }
            } else if line.starts_with("siblings") {
                if let Some(value) = line.split(':').nth(1) {
                    if let Ok(thread_count) = value.trim().parse::<u32>() {
                        threads = thread_count;
                    }
                }
            } else if line.starts_with("cpu MHz") {
                if let Some(value) = line.split(':').nth(1) {
                    if let Ok(mhz) = value.trim().parse::<f32>() {
                        frequency = Some(mhz);
                    }
                }
            } else if line.starts_with("flags") || line.starts_with("Features") {
                if let Some(value) = line.split(':').nth(1) {
                    features = value.split_whitespace()
                        .map(|s| s.to_string())
                        .collect();
                }
            }
        }
    }
    
    // 从 /sys/devices/system/cpu 读取缓存信息
    let cpu_root = Path::new("/sys/devices/system/cpu");
    if cpu_root.exists() {
        // 读取第一个 CPU 的缓存信息作为代表
        if let Ok(cpu0) = fs::read_dir(cpu_root.join("cpu0/cache")) {
            for entry in cpu0.flatten() {
                let cache_path = entry.path();
                let cache_name = entry.file_name().to_string_lossy().to_string(); // 修复生命周期问题
                
                // 解析缓存级别和类型
                if cache_name.starts_with("index") {
                    if let Ok(_index) = cache_name[5..].parse::<u32>() { // 添加下划线前缀
                        let level = cache_path.join("level")
                            .exists()
                            .then(|| fs::read_to_string(&cache_path.join("level")).ok())
                            .flatten()
                            .and_then(|s| s.trim().parse::<u32>().ok())
                            .unwrap_or(0);
                        
                        let size = cache_path.join("size")
                            .exists()
                            .then(|| fs::read_to_string(&cache_path.join("size")).ok())
                            .flatten()
                            .and_then(|s| {
                                let size_str = s.trim();
                                let (value, unit) = size_str.split_at(size_str.len() - 1);
                                value.parse::<u64>().ok().map(|v| {
                                    match unit {
                                        "K" => v * 1024,
                                        "M" => v * 1024 * 1024,
                                        "G" => v * 1024 * 1024 * 1024,
                                        _ => v,
                                    }
                                })
                            });
                        
                        let type_ = cache_path.join("type")
                            .exists()
                            .then(|| fs::read_to_string(&cache_path.join("type")).ok())
                            .flatten()
                            .map(|s| s.trim().to_string())
                            .unwrap_or_else(|| "Unknown".to_string());
                        
                        let cores_per_cache = cache_path.join("shared_cpu_list")
                            .exists()
                            .then(|| fs::read_to_string(&cache_path.join("shared_cpu_list")).ok())
                            .flatten()
                            .and_then(|s| {
                                // 解析 CPU 列表，例如 "0-7" 表示 8 个核心共享此缓存
                                if s.contains('-') {
                                    let parts: Vec<&str> = s.trim().split('-').collect();
                                    if parts.len() == 2 {
                                        let start = parts[0].parse::<u32>().ok()?;
                                        let end = parts[1].parse::<u32>().ok()?;
                                        Some(end - start + 1)
                                    } else {
                                        None
                                    }
                                } else {
                                    // 单个 CPU
                                    Some(1)
                                }
                            });
                        
                        caches.push(CacheInfo {
                            level,
                            size,
                            type_,
                            cores_per_cache,
                        });
                    }
                }
            }
        }
    }
    
    Ok(CpuInfo {
        model,
        vendor,
        cores,
        threads,
        frequency,
        caches,
        features,
    })
}