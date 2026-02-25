// hsc-os/pkgs/hw-probe/src/main.rs

use anyhow::{Context, Result};
use clap::{Parser, Subcommand};
use serde::{Deserialize, Serialize};
use std::fs;
use std::path::{Path, PathBuf};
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
    All {
        /// 指定输出文件路径（可选），默认为configuration.nix同级目录下的hardware_info.json
        #[arg(short, long, value_name = "FILE")]
        output: Option<String>,

        /// 是否输出到文件，默认为false
        #[arg(short = 'F', long = "file", default_value = "false")]
        file: bool,
    },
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

// 查找configuration.nix文件的位置
fn find_config_dir() -> Option<PathBuf> {
    // 常见的NixOS配置目录
    let common_paths = vec![
        PathBuf::from("/etc/nixos"),
        PathBuf::from("/home/nixos"),
        PathBuf::from("/home/user"),
        std::env::current_dir().ok()?,
    ];
    
    for path in common_paths {
        let config_path = path.join("configuration.nix");
        if config_path.exists() {
            return Some(path);
        }
    }
    
    // 如果找不到，尝试从当前目录向上查找
    let current_dir = std::env::current_dir().ok()?;
    let mut dir = current_dir.as_path();
    
    // 最多向上查找5层目录
    for _ in 0..5 {
        let config_path = dir.join("configuration.nix");
        if config_path.exists() {
            return Some(dir.to_path_buf());
        }
        
        // 移动到父目录
        dir = dir.parent()?;
    }
    
    None
}

// 获取默认输出文件路径
fn get_default_output_path() -> PathBuf {
    // 尝试找到configuration.nix的位置
    if let Some(config_dir) = find_config_dir() {
        return config_dir.join("hardware_info.json");
    }
    
    // 如果找不到，使用当前目录
    std::env::current_dir()
        .unwrap_or_else(|_| PathBuf::from("/tmp"))
        .join("hardware_info.json")
}

// 写入文件
fn write_to_file(path: &Path, content: &str) -> Result<()> {
    // 确保目标目录存在
    if let Some(parent) = path.parent() {
        if !parent.exists() {
            fs::create_dir_all(parent).context("无法创建输出目录")?;
        }
    }
    
    // 写入文件
    fs::write(path, content).context("无法写入输出文件")?;
    Ok(())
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
    
    // 用于存储输出选项
    let mut output_option: Option<String> = None;
    let mut file_option: bool = false;
    
    match cli.command {
        Commands::All { file, output } => {
            // 保存输出选项
            output_option = output;
            file_option = file;
            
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
    
    // 将硬件信息序列化为 JSON
    let json_output = serde_json::to_string_pretty(&hw_info)?;
    
    // 根据用户选择输出到文件或标准输出
    if file_option || output_option.is_some() {
        let output_path = if let Some(path) = output_option {
            PathBuf::from(path)
        } else {
            get_default_output_path()
        };
        
        write_to_file(&output_path, &json_output)?;
        eprintln!("硬件信息已成功写入文件: {}", output_path.display());
    } else {
        println!("{}", json_output);
    }
    
    Ok(())
}