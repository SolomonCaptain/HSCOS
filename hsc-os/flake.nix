{
	description = "Development environment for hetero simulation calculation OS";
	
	inputs = {
		nixpkgs.url = "github:NixOS/nixpkgs/master";
		flake-utils.url = "github:numtide/flake-utils";
	};
	
	outputs = { self, nixpkgs, flake-utils, ... }:
    flake-utils.lib.eachDefaultSystem (system:
      let
        pkgs = nixpkgs.legacyPackages.${system};
        # 定义项目所需系统库的路径，后续用于 bindgen 等工具
        libPath = with pkgs; lib.makeLibraryPath [
          # 在此添加你的项目需要链接的C库，例如：
          # openssl.dev
          # udev.dev
          # alsa-lib.dev
        ];
      in
	  {
        devShells.default = pkgs.mkShell {
          buildInputs = with pkgs; [
            # ---- Rust 工具链 (通过 rustup) ----
            rustup          # 安装 rustup 本身

            # ---- 系统构建工具 ----
            pkg-config      # 用于查找系统库
            clang           # 某些 Rust 包需要 C 编译器 (如 bindgen)
            gcc             # 链接器

            # ---- 项目可能需要的系统库 (以开发头文件形式) ----
            # 例如，如果未来需要与 GPU 驱动交互：
            # libdrm.dev
            # 如果需要与 FPGA 通信：
            # udev.dev
          ];

		  # 设置环境变量，让编译器和工具能找到依赖
          shellHook = ''
            # 将 rustup 管理的 cargo 和 rustc 加入 PATH
            export PATH="$HOME/.cargo/bin:$PATH"

            # 告诉 pkg-config 去哪里找 .pc 文件（如需）
            export PKG_CONFIG_PATH="${pkgs.openssl.dev}/lib/pkgconfig"

            # 设置 bindgen 所需的 clang 系统库路径（如需）
            export LIBCLANG_PATH="${pkgs.llvmPackages.libclang.lib}/lib"

            # 将系统库路径加入编译器搜索路径（如需）
            export RUSTFLAGS="-L ${pkgs.stdenv.cc.libc}/lib"

            echo ""
            echo "🔧 Rust development environment loaded."
            echo "Run 'rustup default stable' to install the stable toolchain."
            echo ""
          '';

		  # 为了让 Rust 程序在运行时能找到动态库（如需）
          LD_LIBRARY_PATH = libPath;
        };
    });
}
