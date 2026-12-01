# Building and running on NixOS

The repository assumes rustup: `rust-toolchain.toml` pins `nightly-2026-04-16`,
`just build` calls `cargo`, and the apps and the runner link against the system
graphics libraries. On NixOS none of that is on the path. These are the commands
the Blinc app and the runner were built and run with here.

`nix shell` puts the tools on `PATH` but not their libraries on the linker's
search path, so the two environment variables below stand in for a dev shell.

## Build an app

```sh
nix shell nixpkgs#rustc nixpkgs#cargo nixpkgs#gcc nixpkgs#binutils \
          nixpkgs#pkg-config nixpkgs#fontconfig nixpkgs#freetype \
          nixpkgs#libxkbcommon nixpkgs#wayland nixpkgs#vulkan-loader \
  --command bash -c 'cd apps/blinc && cargo build --release'
```

nixpkgs' `cargo` does not read `rust-toolchain.toml` (that is rustup's job), so
the pinned nightly is not used; a current stable toolchain builds every app
here.

## Build the runner

The runner links `pixman-1`, `xkbcommon` and `gbm` from smithay and gbm-sys, and
their build scripts need `pkg-config` to find them:

```sh
nix shell nixpkgs#rustc nixpkgs#cargo nixpkgs#gcc nixpkgs#binutils \
          nixpkgs#pkg-config nixpkgs#pixman nixpkgs#libxkbcommon \
          nixpkgs#libgbm nixpkgs#libdrm nixpkgs#wayland \
          nixpkgs#wayland-protocols nixpkgs#mesa nixpkgs#libGL \
          nixpkgs#vulkan-loader \
  --command bash -c '
    export PKG_CONFIG_PATH=/nix/store/…-pixman/lib/pkgconfig:/nix/store/…-libxkbcommon/lib/pkgconfig:/nix/store/…-mesa-libgbm/lib/pkgconfig
    export RUSTFLAGS="-L native=/nix/store/…-pixman/lib -L native=/nix/store/…-libxkbcommon/lib -L native=/nix/store/…-mesa-libgbm/lib"
    cd runner && cargo build --release'
```

`nix build --no-link --print-out-paths nixpkgs#pixman` (and the two others)
gives the paths for the variables.

`shell.nix` does the same in one step and adds webkitgtk for the Tauri app:

```sh
nix-shell shell.nix --run 'just build'
```

Lorelei needs its own nightly (`apps/lorelei` pins none; the upstream revision
pins `nightly-2026-10-17`, and `bough` uses nightly `TypeId` APIs that neither
the repository's pin nor the current nightly has):

```sh
nix-shell shell.nix --run '
  rustup toolchain install nightly-2026-10-17 --profile minimal
  cd apps/lorelei &&
  RUSTC=$(rustup which --toolchain nightly-2026-10-17 rustc) cargo build --release'
```

## Run a matrix

fakeland loads `libEGL`/`libGL` through the GLVND loader and Vulkan through the
loader, so the session and the app it launches need them at run time:

```sh
nix shell nixpkgs#vulkan-loader nixpkgs#wayland nixpkgs#libxkbcommon \
          nixpkgs#libgbm nixpkgs#mesa nixpkgs#libglvnd nixpkgs#fontconfig \
          nixpkgs#freetype \
  --command bash -c '
    export LD_LIBRARY_PATH=$(nix build --no-link --print-out-paths nixpkgs#libglvnd)/lib:…
    env -u DISPLAY -u WAYLAND_DISPLAY \
      runner/target/release/gui-bench --scenarios app,list --frameworks blinc \
      --rows 30,10000 --quick --allow-noisy-host --out results/blinc'
```

`--allow-noisy-host` is only for a machine whose CPU governor is not
`performance`; the reports mark a disturbed run.

## Blinc

The app runs with `BLINC_KEEP_ALIVE=0`, which the runner sets for it
(`runner/src/frameworks.rs`). Without it an idle Wayland window presents at the
refresh rate and never settles, and the measurements that wait for a still
window time out. The reason and the other workarounds are in `IDIOMS.md`.

## The explorer

The explorer is a Leptos app: cargo-leptos builds the server and the wasm frontend, and needs
`wasm-bindgen` and `sass` on `PATH` (it does not fetch them here). The pinned nightly comes from
rustup, which the nix `cargo` is not:

```sh
nix shell nixpkgs#cargo-leptos nixpkgs#rustup nixpkgs#gcc nixpkgs#binutils \
          nixpkgs#pkg-config nixpkgs#openssl nixpkgs#zlib nixpkgs#fontconfig \
          nixpkgs#wasm-bindgen-cli nixpkgs#dart-sass nixpkgs#binaryen \
  --command bash -c '
    rustup target add wasm32-unknown-unknown
    cd explorer && cargo leptos build --release'

cd explorer
LEPTOS_SITE_ROOT=target/site LEPTOS_SITE_ADDR=127.0.0.1:3080 \
  ./target/release/explorer-server --results ../results --fonts ../plots/fonts
```

The plots take a Python with matplotlib; `plots/all.py` writes them into `<run>/plots/` and
`<run>/summary.csv`.
