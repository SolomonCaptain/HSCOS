// hsc-os/pkgs/hw-probe/src/system.rs

use anyhow::Result;
use serde::{Deserialize, Serialize}; // 添加缺失的导入
use std::fs;
use std::process::Command;

#[derive(Debug, Serialize, Deserialize)]
pub struct SystemInfo {
    pub hostname: String,
    pub os_name: String,
    pub os_version: String,
    pub kernel_version: String,
    pub uptime: u64,
    pub boot_time: u64,
}

pub fn enumerate_system_info() -> Result<SystemInfo> {
    // 获取主机名
    let hostname = Command::new("hostname")
        .output()
        .map(|o| String::from_utf8_lossy(&o.stdout).trim().to_string())
        .unwrap_or_else(|_| "Unknown".to_string());
    
    // 获取操作系统信息
    let (os_name, os_version) = get_os_info();
    
    // 获取内核版本
    let kernel_version = Command::new("uname")
        .arg("-r")
        .output()
        .map(|o| String::from_utf8_lossy(&o.stdout).trim().to_string())
        .unwrap_or_else(|_| "Unknown".to_string());
    
    // 获取系统运行时间和启动时间
    let (uptime, boot_time) = get_uptime_and_boot_time();
    
    Ok(SystemInfo {
        hostname,
        os_name,
        os_version,
        kernel_version,
        uptime,
        boot_time,
    })
}

fn get_os_info() -> (String, String) {
    // 尝试从 /etc/os-release 读取操作系统信息
    if let Ok(os_release) = fs::read_to_string("/etc/os-release") {
        let mut name = String::from("Unknown");
        let mut version = String::from("Unknown");
        
        for line in os_release.lines() {
            if line.starts_with("NAME=") {
                if let Some(value) = line.split('=').nth(1) {
                    name = value.trim_matches('"').to_string();
                }
            } else if line.starts_with("VERSION=") {
                if let Some(value) = line.split('=').nth(1) {
                    version = value.trim_matches('"').to_string();
                }
            }
        }
        
        return (name, version);
    }
    
    (String::from("Unknown"), String::from("Unknown"))
}

fn get_uptime_and_boot_time() -> (u64, u64) {
    // 从 /proc/uptime 读取系统运行时间
    let uptime = fs::read_to_string("/proc/uptime")
        .map(|contents| {
            contents
                .split_whitespace()
                .next()
                .and_then(|s| s.parse::<f64>().ok())
                .map(|seconds| seconds as u64)
                .unwrap_or(0)
        })
        .unwrap_or(0);
    
    // 从 /proc/stat 读取启动时间
    let boot_time = fs::read_to_string("/proc/stat")
        .map(|contents| {
            for line in contents.lines() {
                if line.starts_with("btime") {
                    if let Some(time_str) = line.split_whitespace().nth(1) {
                        return time_str.parse::<u64>().unwrap_or(0);
                    }
                }
            }
            0
        })
        .unwrap_or(0);
    
    (uptime, boot_time)
}