{
  inputs = {
    nixpkgs.url = "github:NixOS/nixpkgs/nixos-unstable";
    rust-overlay= {
      url = "github:oxalica/rust-overlay";
      inputs.nixpkgs.follows = "nixpkgs";
    };
    flake-utils.url = "github:numtide/flake-utils";
  };
  outputs = { self, nixpkgs, flake-utils, ... } @ inputs:
    flake-utils.lib.eachDefaultSystem (system:
      let
        pkgs = import nixpkgs {
          overlays = [ (import inputs.rust-overlay) ];
          inherit system;
        };
        buildInputs = with pkgs; [];
        nativeBuildInputs = with pkgs; [
          (rust-bin.stable."1.85.1".default.override {
            extensions = ["rust-analyzer" "rust-src" "rustfmt"];
          })
        ];
      in
      {
        devShells.default = pkgs.mkShell {
          inherit buildInputs nativeBuildInputs;
        };
      }
    );
}
