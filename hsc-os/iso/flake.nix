{
  description = "HSC-OS NixOS ISO";

  inputs = {
    nixpkgs.url = "github:NixOS/nixpkgs/nixos-unstable";
  };

  outputs = { self, nixpkgs }: {
    nixosConfigurations.hsc-iso = nixpkgs.lib.nixosSystem {
      system = "x86_64-linux";
      modules = [
        ./hsc-iso.nix
      ];
    };
  };
}