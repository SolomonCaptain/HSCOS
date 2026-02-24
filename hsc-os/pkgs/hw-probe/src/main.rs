// hsc-os/pkgs/hw-probe/src/main.rs

use anyhow::{Context, Result};
use clap::{Parser, Subcommand};
use serde::{Deserialize, Serialize};
use std::fs;
use std::path::Path;
use std::process::Command;

// 声明模块
mod accelerator;
mod cpu;
mod memory;
mod network;
mod pci;
mod storage;
mod system;

// 使用相对路径导入模块
use accelerator::enumerate_accelerators;
use cpu::enumerate_cpu_info;
use memory::enumerate_memory_info;
use network::enumerate_network_info;
use pci::enumerate_pci_devices;
use storage::enumerate_storage_info;
use system::enumerate_system_info;

#[derive(Parser)]
#[command(name = "hw-probe")]
#[command(about = "硬件信息探测工具", long_about = None)]
struct Cli {
    #[command(subcommand)]
    command: Commands,
}

#[derive(Subcommand)]
enum Commands {
    /// 探测所有硬件信息
    All,
    /// 探测 CPU 信息
    Cpu,
    /// 探测内存信息
    Memory,
    /// 探测存储设备信息
    Storage,
    /// 探测网络设备信息
    Network,
    /// 探测 PCI 设备信息
    Pci,
    /// 探测加速器(GPU等)信息
    Accelerator,
    /// 探测系统信息
    System,
}

#[derive(Serialize, Deserialize, Debug)]
struct HardwareInfo {
    system: Option<system::SystemInfo>,
    cpu: Option<cpu::CpuInfo>,
    memory: Option<memory::MemoryInfo>,
    storage: Vec<storage::StorageInfo>,
    network: Vec<network::NetworkInfo>,
    pci: Vec<pci::PciDeviceInfo>,
    accelerators: Vec<accelerator::AcceleratorInfo>,
}

fn check_permissions() -> Result<bool> {
    // 检查是否为 root
    let uid = Command::new("id")
        .arg("-u")
        .output()
        .map(|o| String::from_utf8_lossy(&o.stdout).trim().to_string())
        .unwrap_or_else(|_| "1000".to_string());

    let is_root = uid == "0";

    if !is_root {
        eprintln!("警告：部分硬件信息需要 root 权限才能完整读取。");
        eprintln!("建议使用 sudo 运行此工具以获得最完整的信息。");
        
        // 检查哪些功能需要 root 权限
        let pci_root = Path::new("/sys/bus/pci/devices/");
        if pci_root.exists() {
            // 检查是否有无法读取的 PCI 设备
            let mut unreadable_devices = Vec::new();
            for entry in fs::read_dir(pci_root)? {
                let entry = entry?;
                let path = entry.path();
                let config_path = path.join("config");
                if config_path.exists() {
                    if fs::metadata(&config_path).map(|m| m.permissions().readonly()).unwrap_or(true) {
                        unreadable_devices.push(entry.file_name().to_string_lossy().to_string());
                    }
                }
            }
            
            if !unreadable_devices.is_empty() {
                eprintln!("以下 PCI 设备需要 root 权限才能读取完整信息:");
                for device in unreadable_devices {
                    eprintln!("  - {}", device);
                }
            }
        }
        
        // 检查网络接口信息
        let net_root = Path::new("/sys/class/net/");
        if net_root.exists() {
            let mut unreadable_interfaces = Vec::new();
            for entry in fs::read_dir(net_root)? {
                let entry = entry?;
                let path = entry.path();
                let speed_path = path.join("speed");
                if speed_path.exists() {
                    if fs::metadata(&speed_path).map(|m| m.permissions().readonly()).unwrap_or(true) {
                        unreadable_interfaces.push(entry.file_name().to_string_lossy().to_string());
                    }
                }
            }
            
            if !unreadable_interfaces.is_empty() {
                eprintln!("以下网络接口需要 root 权限才能读取速度信息:");
                for iface in unreadable_interfaces {
                    eprintln!("  - {}", iface);
                }
            }
        }
    }
    
    Ok(is_root)
}

fn main() -> Result<()> {
    let cli = Cli::parse();
    let _is_root = check_permissions().context("检查权限时出错")?;
    
    let mut hw_info = HardwareInfo {
        system: None,
        cpu: None,
        memory: None,
        storage: Vec::new(),
        network: Vec::new(),
        pci: Vec::new(),
        accelerators: Vec::new(),
    };
    
    match cli.command {
        Commands::All => {
            hw_info.system = Some(enumerate_system_info()?);
            hw_info.cpu = Some(enumerate_cpu_info()?);
            hw_info.memory = Some(enumerate_memory_info()?);
            hw_info.storage = enumerate_storage_info()?;
            hw_info.network = enumerate_network_info()?;
            hw_info.pci = enumerate_pci_devices()?;
            hw_info.accelerators = enumerate_accelerators()?;
        }
        Commands::Cpu => {
            hw_info.cpu = Some(enumerate_cpu_info()?);
        }
        Commands::Memory => {
            hw_info.memory = Some(enumerate_memory_info()?);
        }
        Commands::Storage => {
            hw_info.storage = enumerate_storage_info()?;
        }
        Commands::Network => {
            hw_info.network = enumerate_network_info()?;
        }
        Commands::Pci => {
            hw_info.pci = enumerate_pci_devices()?;
        }
        Commands::Accelerator => {
            hw_info.accelerators = enumerate_accelerators()?;
        }
        Commands::System => {
            hw_info.system = Some(enumerate_system_info()?);
        }
    }
    
    // 输出 JSON 格式的硬件信息
    println!("{}", serde_json::to_string_pretty(&hw_info)?);
    
    Ok(())
}