{ pkgs, modulesPath, lib, ... }:

{
  # 1. 导入官方最小化安装 ISO 的基础配置
  imports = [
    "${modulesPath}/installer/cd-dvd/installation-cd-minimal.nix"
  ];

  # 2. 在此处添加你的自定义配置
  # 设置 ISO 的系统主机名
  networking.hostName = "hsc-os";

  # 启用你的仿真计算相关服务
  systemd.services.sim-scheduler = {
    description = "Simulation Scheduler";
    wantedBy = [ "multi-user.target" ];
    serviceConfig = {
      ExecStart = "${pkgs.sim-scheduler}/bin/sim-scheduler";
      Restart = "always";
    };
  };

  # 添加你的自研软件包到系统
  environment.systemPackages = with pkgs; [
    sim-scheduler      # 仿真调度器
    custom-tcp         # 定制 TCP 协议工具
    hw-probe           # 硬件探测工具
  ];

  # 3. 确保内核支持你的硬件（根据需要调整）
  boot.kernelPackages = pkgs.linuxPackages_latest;  # 使用最新内核

  # 4. 可选：添加必要的固件（如果需要）
  hardware.enableRedistributableFirmware = true;

  # 5. 确保 ISO 能正确挂载常见文件系统
  boot.supportedFilesystems = lib.mkForce [ "btrfs" "reiserfs" "vfat" "f2fs" "xfs" "ntfs" "ext4" ];

  # 6. 设置默认的 bash 环境（符合你的目标）
  users.users.root.shell = pkgs.bash;
  environment.shells = with pkgs; [ bash ];
}