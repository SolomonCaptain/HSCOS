// hsc-os/pkgs/hw-probe/src/network.rs

use anyhow::Result;
use serde::{Deserialize, Serialize}; // 添加缺失的导入
use std::fs;
use std::net::Ipv6Addr;
use std::path::Path;

#[derive(Debug, Serialize, Deserialize)]
pub struct NetworkInfo {
    pub interface: String,
    pub mac_address: Option<String>,
    pub ipv4_addresses: Vec<String>,
    pub ipv6_addresses: Vec<String>,
    pub speed: Option<u64>,
    pub duplex: Option<String>,
    pub is_up: bool,
}

pub fn enumerate_network_info() -> Result<Vec<NetworkInfo>> {
    let mut interfaces = Vec::new();
    let net_root = Path::new("/sys/class/net");
    
    if !net_root.exists() {
        return Ok(interfaces);
    }
    
    for entry in fs::read_dir(net_root)? {
        let entry = entry?;
        let interface_name = entry.file_name().to_string_lossy().to_string();
        let interface_path = entry.path();
        
        // 检查接口是否启用
        let operstate_path = interface_path.join("operstate");
        let is_up = operstate_path.exists()
            && fs::read_to_string(&operstate_path)
                .map(|s| s.trim() == "up")
                .unwrap_or(false);
        
        // 读取 MAC 地址
        let mac_address = interface_path.join("address")
            .exists()
            .then(|| fs::read_to_string(&interface_path.join("address")).ok())
            .flatten()
            .map(|s| s.trim().to_string());
        
        // 读取速度
        let speed = interface_path.join("speed")
            .exists()
            .then(|| fs::read_to_string(&interface_path.join("speed")).ok())
            .flatten()
            .and_then(|s| s.trim().parse::<u64>().ok());
        
        // 读取双工模式
        let duplex = interface_path.join("duplex")
            .exists()
            .then(|| fs::read_to_string(&interface_path.join("duplex")).ok())
            .flatten()
            .map(|s| s.trim().to_string());
        
        // 读取 IPv4 地址
        let mut ipv4_addresses = Vec::new();
        let addr_path = interface_path.join("address");
        if addr_path.exists() {
            if let Ok(addrs) = fs::read_dir(&interface_path.join("address")) {
                for addr_entry in addrs {
                    if let Ok(addr_entry) = addr_entry {
                        if let Some(addr_file) = addr_entry.file_name().to_str() {
                            if addr_file.starts_with("ipv4") {
                                if let Ok(addr) = fs::read_to_string(addr_entry.path()) {
                                    ipv4_addresses.push(addr.trim().to_string());
                                }
                            }
                        }
                    }
                }
            }
        }
        
        // 读取 IPv6 地址
        let mut ipv6_addresses = Vec::new();
        if let Ok(addrs) = fs::read_dir(&interface_path.join("address")) {
            for addr_entry in addrs {
                if let Ok(addr_entry) = addr_entry {
                    if let Some(addr_file) = addr_entry.file_name().to_str() {
                        if addr_file.starts_with("ipv6") {
                            if let Ok(addr) = fs::read_to_string(addr_entry.path()) {
                                ipv6_addresses.push(addr.trim().to_string());
                            }
                        }
                    }
                }
            }
        }
        
        interfaces.push(NetworkInfo {
            interface: interface_name,
            mac_address,
            ipv4_addresses,
            ipv6_addresses,
            speed,
            duplex,
            is_up,
        });
    }
    
    Ok(interfaces)
}

fn format_ipv6(hex_addr: &str) -> Option<String> {
    // 将十六进制 IPv6 地址转换为标准格式
    if hex_addr.len() != 32 {
        return None;
    }
    
    let mut parts = Vec::new();
    for i in (0..32).step_by(4) {
        let part = &hex_addr[i..i+4];
        parts.push(part);
    }
    
    let addr_str = parts.join(":");
    
    // 尝试解析为 IPv6 地址
    match addr_str.parse::<Ipv6Addr>() {
        Ok(addr) => Some(addr.to_string()),
        Err(_) => None,
    }
}