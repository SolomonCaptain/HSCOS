{ pkgs, modulesPath, lib, ... }:

{
  # 1. 导入官方最小化安装 ISO 的基础配置
  imports = [
    "${modulesPath}/installer/cd-dvd/installation-cd-minimal.nix"
  ];

  # 2. 在此处添加你的自定义配置
  # 设置 ISO 的系统主机名
  networking.hostName = "hsc-os";

  # 启用 flakes
  nix.settings.experimental-features = [ "nix-command" "flakes" ];
  
  # 配置 flakes 注册表
  environment.etc."nix/registry.json".text = builtins.toJSON {
    flakes = [
      {
        from = {
          id = "hsc-pkgs";
          type = "path";
          path = ../pkgs;
        };
        to = {
          id = "hsc-pkgs";
          type = "path";
          path = ../pkgs;
        };
      }
    ];
  };

  # 添加自定义包到系统
  nixpkgs.overlays = [
    (final: prev: {
      hw-probe = pkgs.callPackage ../pkgs/hw-probe { };
      # 其他自定义包...
    })
  ];

  # 系统包
  environment.systemPackages = with pkgs; [
    vim
    wget
    curl
    git
    hw-probe  # 包含自定义 hw-probe
  ];

  # 自动硬件探测服务
  systemd.services.hw-probe-auto = {
    description = "Automatic hardware probe on installation";
    wantedBy = [ "multi-user.target" ];
    after = [ "network.target" ];
    serviceConfig = {
      Type = "oneshot";
      ExecStart = "${pkgs.hw-probe}/bin/hw-probe all --file";
      RemainAfterExit = true;
    };
  };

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