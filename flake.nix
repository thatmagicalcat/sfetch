{
  description = "Development environment with OpenSSL";

  inputs = {
    nixpkgs.url = "github:NixOS/nixpkgs/nixos-unstable";
    flake-utils.url = "github:numtide/flake-utils";
  };

  outputs = { self, nixpkgs, flake-utils }:
    flake-utils.lib.eachDefaultSystem (system:
      let
        pkgs = import nixpkgs { inherit system; };
      in
      {
        devShells.default = pkgs.mkShell {
          # Tools needed at build time (like pkg-config)
          nativeBuildInputs = with pkgs; [
            pkg-config
          ];

          # Libraries needed at runtime/link time
          buildInputs = with pkgs; [
            openssl
          ];

          # Environment variables to help compilers/linkers find OpenSSL
          shellHook = ''
            export OPENSSL_DIR="${pkgs.openssl.dev}"
            export OPENSSL_LIB_DIR="${pkgs.openssl.out}/lib"
            export OPENSSL_INCLUDE_DIR="${pkgs.openssl.dev}/include"
            
            # Often required for Rust crates (openssl-sys) to find the system library
            export PKG_CONFIG_PATH="${pkgs.openssl.dev}/lib/pkgconfig"
            
            echo "Environment loaded: OpenSSL is ready."
          '';
        };
      }
    );
}
