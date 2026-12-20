{
  description = "lasergraph-show-control";
  inputs = {
    nixpkgs.url = "github:NixOS/nixpkgs/nixpkgs-unstable";
    flake-utils.url = "github:numtide/flake-utils";
    rust-overlay.url = "github:oxalica/rust-overlay";
  };

  outputs = {
    nixpkgs,
    rust-overlay,
    flake-utils,
    ...
  }:
    flake-utils.lib.eachDefaultSystem (
      system: let
        overlays = [(import rust-overlay)];
        pkgs = import nixpkgs {
          inherit system overlays;
        };
        rustToolchain = builtins.fromTOML (builtins.readFile ./rust-toolchain.toml);
        rust = pkgs.rust-bin.stable.${rustToolchain.toolchain.channel}.default;
        # Preserved for future use in nix build
        # cargo = builtins.fromTOML (builtins.readFile ./Cargo.toml);
        # GPUI on Linux links fontconfig (requires freetype), xcb, and
        # xkbcommon, and loads Vulkan and Wayland at runtime. macOS needs none.
        linuxLibs = with pkgs; [
          fontconfig
          freetype
          libxcb
          libxkbcommon
          vulkan-loader
          wayland
        ];
      in {
        devShells.default = pkgs.mkShell {
          buildInputs =
            [
              pkgs.pkg-config
              rust
              pkgs.watchexec
            ]
            ++ pkgs.lib.optionals pkgs.stdenv.hostPlatform.isLinux linuxLibs;

          shellHook = pkgs.lib.optionalString pkgs.stdenv.hostPlatform.isLinux ''
            export LD_LIBRARY_PATH="$LD_LIBRARY_PATH:${pkgs.lib.makeLibraryPath linuxLibs}"
          '';
        };
      }
    );
}
