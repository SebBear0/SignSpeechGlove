{
  description = "Project Development Shell";

  inputs = {
    nixpkgs.url = "github:NixOS/nixpkgs/nixos-unstable";
    rust-overlay.url = "github:oxalica/rust-overlay";
    flake-utils.url = "github:numtide/flake-utils";
  };

  outputs =
    {
      self,
      nixpkgs,
      rust-overlay,
      flake-utils,
      ...
    }:
    flake-utils.lib.eachDefaultSystem (
      system:
      let
        overlays = [ (import rust-overlay) ];
        pkgs = import nixpkgs { inherit system overlays; };

        vosk-lib = pkgs.stdenv.mkDerivation {
          pname = "vosk-api";
          version = "0.3.45";

          src =
            if system == "aarch64-linux" then
              pkgs.fetchurl {
                url = "https://github.com/alphacep/vosk-api/releases/download/v0.3.45/vosk-linux-aarch64-0.3.45.zip";
                sha256 = "sha256-R3fT/SWhIuY2f8D2D0tbyrD6I2bI69p8C9CgTq2X6lU=";
              }
            # Fallback for desktop/laptop if it's x86_64
            else
              pkgs.fetchurl {
                url = "https://github.com/alphacep/vosk-api/releases/download/v0.3.45/vosk-linux-x86_64-0.3.45.zip";
                sha256 = "sha256-u9yO2FxDl59kQxQoiXcOqVy/vFbP+1xdzXOvqHXF+7I=";
              };

          nativeBuildInputs = [ pkgs.unzip ];

          installPhase = ''
            mkdir -p $out/lib
            cp libvosk.so $out/lib/
          '';
        };

        rust-bin = pkgs.rust-bin.stable.latest.default.override {
          extensions = [
            "rust-src"
            "rust-analyzer"
          ];
        };

        # Libraries needed by the compiler (LIBRARY_PATH) and at runtime (LD_LIBRARY_PATH)
        runtimeLibs = with pkgs; [
          dbus
          alsa-lib
          openssl
          espeak-ng
          libclang.lib
          vosk-lib
          stdenv.cc.cc.lib
        ];
      in
      {
        devShells.default = pkgs.mkShell {
          nativeBuildInputs = [
            pkgs.pkg-config
            pkgs.cmake
            pkgs.clang
            pkgs.git
            rust-bin
          ];

          buildInputs = [
            pkgs.eza
            pkgs.fd
          ]
          ++ runtimeLibs;

          shellHook = ''
            alias ls=eza
            alias find=fd

            # Provide explicit environment variable hints for bindgen / cargo
            export LIBCLANG_PATH="${pkgs.libclang.lib}/lib"

            # Update LD_LIBRARY_PATH so the dynamic linker finds everything
            export LD_LIBRARY_PATH="${pkgs.lib.makeLibraryPath runtimeLibs}:$LD_LIBRARY_PATH"

            # Update LIBRARY_PATH so the compiler finds things during cargo build
            export LIBRARY_PATH="${pkgs.lib.makeLibraryPath runtimeLibs}:$LIBRARY_PATH"
          '';
        };
      }
    );
}
