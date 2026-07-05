{
  description = "Ambiente de desenvolvimento para projeto Rust com iced";

  inputs = {
    nixpkgs.url = "github:NixOS/nixpkgs/nixos-unstable";
    rust-overlay.url = "github:oxalica/rust-overlay";
  };

  outputs =
    {
      self,
      nixpkgs,
      rust-overlay,
      ...
    }:
    let
      system = "x86_64-linux";
      pkgs = import nixpkgs {
        inherit system;
        overlays = [ (import rust-overlay) ];
      };

      # Toolchain do Rust vindo do rust-overlay, com os componentes
      # que o rust-analyzer, clippy e rustfmt precisam.
      rustToolchain = pkgs.rust-bin.stable.latest.default.override {
        extensions = [
          "rust-src"
          "rust-analyzer"
          "clippy"
          "rustfmt"
        ];
      };

      # Bibliotecas de sistema que o iced carrega em tempo de execução
      # (janela, teclado, renderização gráfica via OpenGL/Vulkan).
      runtimeLibs = with pkgs; [
        libGL
        libxkbcommon
        vulkan-loader
        wayland
        libX11
        libXcursor
        libXi
        libXrandr
      ];
    in
    {
      devShells.${system}.default = pkgs.mkShell {
        buildInputs = [
          rustToolchain
          pkgs.pkg-config
          pkgs.fontconfig
        ];

        LD_LIBRARY_PATH = pkgs.lib.makeLibraryPath runtimeLibs;
        RUST_BACKTRACE = 1;
        shellHook = "
           export SHELL=$(which zsh)
           exec zsh
         ";
      };
    };
}
