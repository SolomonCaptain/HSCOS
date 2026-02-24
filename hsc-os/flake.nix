{
  description = "Development environment for hetero simulation calculation OS";

  inputs = {
    nixpkgs.url = "github:NixOS/nixpkgs/master";
    rust-overlay = {
      url = "github:oxalica/rust-overlay";
      inputs.nixpkgs.follows = "nixpkgs";
    };
    flake-utils.url = "github:numtide/flake-utils";
  };

  outputs = { self, nixpkgs, rust-overlay, flake-utils, ... }:
    flake-utils.lib.eachDefaultSystem (system:
      let
        overlays = [ (import rust-overlay) ];
        pkgs = import nixpkgs {
          inherit system overlays;
        };

        # 选择 nightly 工具链，并添加常用扩展
        rustToolchain = pkgs.rust-bin.nightly.latest.default.override {
          extensions = [ "rust-src" "rust-analyzer" "clippy" "rustfmt" ];
        };

        # 项目可能需要的系统库路径（后续按需添加）
        libPath = with pkgs; lib.makeLibraryPath [
          # 例如： openssl.dev udev.dev
        ];
      in
      {
        devShells.default = pkgs.mkShell {
          buildInputs = with pkgs; [
            # ---- Rust 工具链（由 overlay 直接提供） ----
            rustToolchain

            # ---- 系统构建工具 ----
            pkg-config      # 用于查找系统库
            clang           # 某些 Rust 包需要 C 编译器（如 bindgen）
            gcc             # 链接器
            cmake           # 构建系统

            # ---- 项目可能需要的系统库（按需添加） ----
            # 例如：openssl.dev
            # udev.dev
          ];

          shellHook = ''
            # 设置 Rust 源码路径（供 rust-analyzer 使用）
            export RUST_SRC_PATH="${rustToolchain}/lib/rustlib/src/rust/library"

            # 如果使用 bindgen，设置 clang 库路径
            export LIBCLANG_PATH="${pkgs.llvmPackages.libclang.lib}/lib"

            echo ""
            echo "🔧 Rust nightly development environment loaded."
            echo "   Rust version: $(rustc --version)"
            echo "   Cargo version: $(cargo --version)"
            echo ""
          '';

          # 让 Rust 程序在运行时能找到动态库（如需）
          LD_LIBRARY_PATH = libPath;
        };
      });
}