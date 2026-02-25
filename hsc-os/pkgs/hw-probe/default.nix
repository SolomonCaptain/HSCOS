{ lib, rustPlatform, fetchFromGitHub, pkg-config, openssl, udev, stdenv, darwin }:

rustPlatform.buildRustPackage rec {
  pname = "hw-probe";
  version = "0.1.0";

  src = ./.;
  cargoLock = {
    lockFile = ./Cargo.lock;
  };

  cargoHash = "sha256-0b67l771vg2q3pgbrqx754zvcrsl3ljjs6vav55hcsydzb559172";

  nativeBuildInputs = [ pkg-config ];

  buildInputs = [ openssl udev ] 
    ++ lib.optionals stdenv.isDarwin [ 
      darwin.apple_sdk.frameworks.Security 
      darwin.apple_sdk.frameworks.SystemConfiguration 
    ];

  # 硬件探测通常需要 root 权限
  meta = with lib; {
    description = "Hardware probe tool for heterogeneous computing systems";
    homepage = "https://github.com/hsc-os/hw-probe";
    license = licenses.mit;
    maintainers = [ ];
    platforms = platforms.unix;
  };
}