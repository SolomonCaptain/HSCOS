// 在 main.rs 中
fn main() -> Result<(), Box<dyn std::error::Error>> {
    let args: Vec<String> = std::env::args().collect();
    let output_path = args.get(1)
        .map(|s| Path::new(s))
        .unwrap_or_else(|| Path::new("/etc/simhw-config.json"));
    
    // 必须以root权限运行才能访问PCI配置空间[citation:1]
    if !nix::unistd::Uid::effective().is_root() {
        eprintln!("Warning: Some hardware information may require root privileges.");
        eprintln!("Consider running with: sudo {} [output_path]", args[0]);
    }
    
    generate_hardware_profile(output_path)?;
    
    // 同时生成一个人类可读的说明文件
    generate_readme(output_path.with_extension("txt"))?;
    
    Ok(())
}

fn generate_readme(path: &Path) -> Result<(), Box<dyn std::error::Error>> {
    let mut content = String::from(
        "Hardware Detection Results\n\
         =========================\n\n\
         This system has generated a hardware profile at: /etc/simhw-config.json\n\n\
         To enable all hardware acceleration features, you need to install\n\
         vendor-specific drivers manually. Please refer to the 'recommendations'\n\
         section in the JSON file for guidance.\n\n\
         After installing drivers, you can verify with:\n\
         - GPU: nvidia-smi (NVIDIA) or rocm-smi (AMD)\n\
         - FPGA: lspci -v | grep -i xilinx\n\
         - NPU: check /sys/class/accelerators/\n"
    );
    
    std::fs::write(path, content)?;
    Ok(())
}