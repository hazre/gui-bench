# A dev shell for building and running the apps and the runner on NixOS: nixpkgs'
# stdenv sets PKG_CONFIG_PATH and the linker paths for every build tool here, so
# the -sys crates (webkit2gtk, gbm, xkbcommon, pixman) find their libraries.
#
#   nix-shell shell.nix --run 'cd apps/tauri && cargo build --release'
#
# nixpkgs' cargo does not read rust-toolchain.toml (that is rustup's job); a
# current stable toolchain builds every app here.
let
  nixpkgs = builtins.getFlake "nixpkgs";
  pkgs = nixpkgs.legacyPackages.${builtins.currentSystem};
in
pkgs.mkShell {
  nativeBuildInputs = with pkgs; [
    rustc
    cargo
    gcc
    binutils
    pkg-config
    nodejs
    python3
    rustup
  ];

  buildInputs = with pkgs; [
    wayland
    wayland-protocols
    libxkbcommon
    libdrm
    libgbm
    mesa
    libGL
    vulkan-loader
    pixman
    fontconfig
    freetype
    openssl
    zlib
    gtk3
    webkitgtk_4_1
    libsoup_3
  ];

  # rustup carries the nightly toolchain `rust-toolchain.toml` pins, which
  # lorelei needs (`#![feature(portable_simd)]` and the nightly `TypeId` API).
  shellHook = ''
    export RUSTUP_HOME="$HOME/.rustup"
    export CARGO_HOME="$HOME/.cargo"
  '';

  LD_LIBRARY_PATH = pkgs.lib.makeLibraryPath (with pkgs; [
    vulkan-loader
    wayland
    libxkbcommon
    libgbm
    libdrm
    mesa
    libGL
    pixman
    fontconfig
    freetype
    gtk3
    webkitgtk_4_1
    libsoup_3
  ]);
}
