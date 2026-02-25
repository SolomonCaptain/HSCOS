{ config, pkgs, hsc-pkgs, ... }:

{
    imports = [
        # 配置模块
    ];

    # 系统基础配置
    networking.hostName = "hsc-os"; # 主机名
    time.timeZone = "Asia/Shanghai"; # 时区

    # 启用 flake
    nix.settings.experimental-features = [ "nix-command" "flakes" ];

    # 添加自定义包到系统
    nixpkgs.overlays = [
        (final: prev: {
            hw-probe = hsc-pkgs.hw-probe;
            # 其他自定义包
        })
    ];

    # 系统包
    environment.systemPackages = with pkgs; [
        vim
        git
        curl
        wget
        hw-probe
        # 其他常用工具
    ];

    # 定期硬件检测服务
    systemd.services.hw-probe-periodic = {
        description = "Periodic hardware detection service";
        startAt = "weekly";
        serviceConfig = {
            Type = "oneshot";
            ExecStart = "${pkgs.hw-probe}/bin/hw-probe all --file";
        };
    };

    # 系统版本
    system.stateVersion = "25.11";
}