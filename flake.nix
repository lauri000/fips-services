{
  inputs.nixpkgs.url = "github:NixOS/nixpkgs/nixpkgs-unstable";

  # Update the upstream daemon with `nix flake update fips`.
  inputs.fips = {
    url = "github:jmcorgan/fips";
    inputs.nixpkgs.follows = "nixpkgs";
  };

  outputs =
    {
      self,
      nixpkgs,
      fips,
    }:
    let
      systems = [
        "aarch64-darwin"
        "x86_64-linux"
      ];
    in
    {
      packages = nixpkgs.lib.genAttrs systems (system: {
        inherit (fips.packages.${system}) fips;
      });

      checks = self.packages;

      devShells = nixpkgs.lib.genAttrs systems (
        system:
        let
          pkgs = nixpkgs.legacyPackages.${system};
        in
        {
          default = pkgs.mkShell {
            packages = [
              pkgs.just
              pkgs.rustc
              pkgs.cargo
              pkgs.rustfmt
              pkgs.clippy

              self.packages.${system}.fips
              pkgs.nak
              pkgs.jq
              pkgs.bash
            ];
          };
        }
      );
    };
}
