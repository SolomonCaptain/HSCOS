{
    description = "NixOS configuration for hsc-os";

    inputs = {
        nixpkgs.url = "github:NixOS/nixpkgs/nixos-unstable";

        hsc-pkgs = {
            url = "path:../pkgs";
            flake = false;
        };
    };

    outputs = { self, nixpkgs, hsc-pkgs, ... }: {
        nixosConfigurations.hsc-os = nixpkgs.lib.nixosSystem {
            system = "x86_64-linux";
            specialArgs = { inherit hsc-pkgs; };
            modules = [
                ./configuration.nix
            ];
        };
    };
}