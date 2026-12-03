# Installation Guide

This guide covers installing vampirat-anti-dpi.

## Prerequisites

- Rust 1.75 or later
- `cargo`

## From Source (All Platforms)

```bash
git clone https://github.com/vampirat666/vampirat-anti-dpi.git
cd vampirat-anti-dpi
cargo build --release
```

The binary will be available at `target/release/vampirat-anti-dpi`.

To install globally:

```bash
cargo install --path .
# or manually
sudo cp target/release/vampirat-anti-dpi /usr/local/bin/
```

## Arch Linux

A `PKGBUILD` file is provided. You can build from the AUR:

```bash
cd vampirat-anti-dpi
yay -S .
```

Or build manually:

```bash
makepkg -si
```

## Other Linux Distributions

The build process is the same as for any other Rust project:

```bash
git clone https://github.com/vampirat666/vampirat-anti-dpi.git
cd vampirat-anti-dpi
cargo build --release
```

Note: You may need to install additional dependencies depending on your distribution.

## Windows

```bash
git clone https://github.com/vampirat666/vampirat-anti-dpi.git
cd vampirat-anti-dpi
cargo build --release
```

The binary will be available at `target\release\vampirat-anti-dpi.exe`.

## macOS

```bash
git clone https://github.com/vampirat666/vampirat-anti-dpi.git
cd vampirat-anti-dpi
cargo build --release
```

The binary will be available at `target/release/vampirat-anti-dpi`.

## Troubleshooting

### Build Fails with Missing Dependencies

```bash
# Install Rust toolchain
rustup update
```

### Permission Errors When Installing

```bash
# You may need elevated privileges
sudo cargo install --path .
```

## Uninstall

```bash
cargo uninstall vampirat-anti-dpi
# or manually
sudo rm /usr/local/bin/vampirat-anti-dpi
```
