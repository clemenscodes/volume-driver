{
  inputs = {
    nixpkgs = {
      url = "github:NixOS/nixpkgs/nixos-unstable";
    };
  };
  outputs =
    {
      self,
      nixpkgs,
    }:
    let
      system = "x86_64-linux";
      packages = nixpkgs.legacyPackages.${system};
      inherit (packages) callPackage;
      flake_packages = self.packages.${system};
    in
    {
      packages = {
        ${system} = import ./nix/flake/packages { inherit callPackage; };
      };
      checks = {
        ${system} = import ./nix/flake/checks {
          inherit callPackage;
          inherit (flake_packages) driver;
        };
      };
      formatter = {
        ${system} = callPackage ./nix/flake/formatter { };
      };
    };
}
