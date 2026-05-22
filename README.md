# Hexrs

Neural DSP-style metal amp simulator written in Rust.

This project is a realtime terminal-based audio amp model with:
- low-latency audio input → DSP processing → output
- analog-inspired preamp saturation
- simple tone stack and cabinet simulation
- boutique terminal UI with fast parameter controls
- low-tuned Korn-style test tone generator

## Getting started

1. Install Rust and Cargo.
2. Run `cargo build --release`.
3. Run `cargo run --release`.

## Controls

- `1` / `2` : gain
- `3` / `4` : drive
- `5` / `6` : bass
- `7` / `8` : mid
- `9` / `0` : treble
- `-` / `=` : presence
- `[` / `]` : output level
- `F1` / `F2` / `F3` : load preset slots 1-3
- `Shift+F1` / `Shift+F2` / `Shift+F3` : save current config to preset slots 1-3
- `k` : load Korn-style preset
- `t` : toggle test tone generator
- `q` or `Esc` : quit
