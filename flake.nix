{
  description = "A devShell example";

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
        pkgs = import nixpkgs {
          inherit system overlays;
        };
        buildInputs = with pkgs; [
          rust-bin.beta.latest.default
          # iced dependencies
          expat
          fontconfig
          freetype
          freetype.dev
          libGL
          pkg-config
          libx11
          libxcursor
          libxi
          libxrandr
          wayland
          libxkbcommon
        ];

      in
      {
        devShells.default =
          with pkgs;
          mkShell {
            inherit buildInputs;
            LD_LIBRARY_PATH = builtins.foldl' (a: b: "${a}:${b}/lib") "${pkgs.vulkan-loader}/lib" buildInputs;
            RUST_SRC_PATH = "${rustPlatform.rustLibSrc}";
            RUST_BACKTRACE = 1;
            shellHook = "
                  export SHELL=$(which zsh)
                  exec zsh
                ";
          };
      }
    );
}
