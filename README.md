# Instinct Link

A native Mac app: one window with a chat and a files panel next to it. Written in Rust and drawn
with GPUI — no browser engine, no Electron.

- Arabic interface, right to left.
- IBM Plex Sans Arabic is carried inside the app (SIL OFL, `crates/il-ui/assets/fonts/OFL.txt`).
- Dark, with a switchable accent colour.
- Universal: the same source builds for Apple Silicon and Intel.

## Status — milestone 1

The window, the two-pane layout, the empty state, the composer and the files panel, drawn from the
approved design sample in `docs/design/`. Messages and files live in memory only: there is no
network code, no GitHub connection and no account handling in this build.

Not in yet: choosing files from disk, dropping files onto the panel, the real transport, and the
app icon. The attach button is a placeholder until the file picker lands.

## Build

```sh
cargo test -p il-core                      # no window, no GPU, no display server
cargo run -p il-app                        # the window
cargo build --release --target aarch64-apple-darwin
cargo build --release --target x86_64-apple-darwin
```

`rust-toolchain.toml` pins the channel. Builds also run in GitHub Actions
(`.github/workflows/build.yml`): core tests on Linux, then both Mac architectures.

## Layout

```
crates/il-core   the layout maths, the theme, the words, the file names — no UI, no OS
crates/il-ui     the window: title bar, chat column, files panel (gpui)
crates/il-app    the binary: logging, then the window
docs/design/     the approved layout sample this window follows
```

The split follows the Hub's Rust build: the window knows nothing about disks, and the core is
tested without a display server.

## Data

This repository holds the app only. No data, no tokens, no secrets. Anything a person sends through
the app belongs in their own private repository, never here.
