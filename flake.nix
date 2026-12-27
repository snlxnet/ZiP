{
  inputs = {
    nixpkgs.url = "github:NixOS/nixpkgs/nixpkgs-26.11";
    utils.url = "github:numtide/flake-utils";
  };

  outputs = { self, nixpkgs, utils }:
    utils.lib.eachDefaultSystem (system:
      let
        pkgs = import nixpkgs { inherit system; };
        pkg = pkgs.rustPlatform.buildRustPackage rec {
          pname = "zip-notes";
          version = "0.1.0";
          src = ./.;
          cargoLock.lockFile = ./Cargo.lock;
        };
      in
      {
        devShell = with pkgs; mkShell {
          buildInputs = [
            cargo
            rustc
            rustfmt
            rustPackages.clippy
            rust-analyzer
            bacon
          ];
        };
        packages.default = pkg;
        packages.wincross =
        let
          cross = pkgs.pkgsCross.mingw-msvcrt-x86_64;
        in
        cross.rustPlatform.buildRustPackage {
          pname = "zip-notes";
          version = "0.1.0";
          src = ./.;
          cargoLock.lockFile = ./Cargo.lock;
        };
      }
    );
}
