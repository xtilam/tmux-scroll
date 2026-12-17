{
  description = "tmux 3.8 with the cursor-offset patch";

  inputs.nixpkgs.url = "github:NixOS/nixpkgs/nixos-unstable";

  outputs =
    { self, nixpkgs }:
    let
      systems = [
        "x86_64-linux"
        "aarch64-linux"
        "x86_64-darwin"
        "aarch64-darwin"
      ];

      forAllSystems = f: nixpkgs.lib.genAttrs systems (system: f nixpkgs.legacyPackages.${system});

      mkTmux = pkgs: pkgs.callPackage ./package.nix { };
    in
    {
      packages = forAllSystems (pkgs: {
        default = mkTmux pkgs;
        tmux-cursor-offset = mkTmux pkgs;
      });

      overlays.default = final: _prev: {
        tmux = mkTmux final;
      };

      homeManagerModules.default =
        { pkgs, lib, ... }:
        {
          programs.tmux.package = lib.mkForce (
            self.packages.${pkgs.stdenv.hostPlatform.system}.default
          );
        };
    };
}
