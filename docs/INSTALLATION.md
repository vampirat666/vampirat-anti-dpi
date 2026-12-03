# Installation Guide

This guide covers installing vampirat-anti-dpi-anti-dpi on different platforms.

## Prerequisites

### Required Dependencies

- **Rust 1.75+** (for building from source)
- **Git** (for version control)
- **cargo** (Rust package manager)

### Optional Dependencies

- **zapret2** (for full functionality)
- **yay** (on Arch Linux for AUR packages)

## Platform-Specific Installation

### Arch Linux

#### Using yay (Recommended)

```bash
# Add the repository to your AUR helper
yay -S vampirat-anti-dpi
```

Or clone and build manually:

```bash
git clone https://github.com/yourusername/vampirat-anti-dpi-anti-dpi.git
cd vampirat-anti-dpi-anti-dpi
yay -S .
```

#### Manual Installation

```bash
# Install dependencies
sudo pacman -S rust cargo

# Build from source
cargo install --path .

# Or manually compile
cargo build --release
sudo cp target/release/vampirat-anti-dpi /usr/local/bin/
```

### Ubuntu/Debian

```bash
# Install Rust
curl --proto '=https' --tlsv1.2 -sSf https://sh.rustup.rs | sh

# Build from source
cargo install --path .

# Or use the binary
wget https://github.com/yourusername/vampirat-anti-dpi-anti-dpi/releases/latest/download/vampirat-anti-dpi-linux-x86_64
chmod +x vampirat-anti-dpi-linux-x86_64
sudo cp vampirat-anti-dpi-linux-x86_64 /usr/local/bin/vampirat-anti-dpi
```

### Fedora

```bash
# Install Rust
sudo dnf install rust cargo

# Build from source
cargo install --path .
```

### CentOS/RHEL

```bash
# Install Rust from official repositories
curl --proto '=https' --tlsv1.2 -sSf https://sh.rustup.rs | sh

# Build from source
cargo install --path .
```

### FreeBSD

```bash
# Install Rust
pkg install rust

# Build from source
cargo install --path .
```

### OpenBSD

```bash
# Install Rust
pkg_add rust

# Build from source
cargo install --path .
```

### Windows

```powershell
# Install Rust via rustup
winget install Rustlang.Rustup

# Install vampirat-anti-dpi-anti-dpi
cargo install vampirat-anti-dpi
```

## Installing zapret2

vampirat-anti-dpi-anti-dpi works with zapret2 for actual DPI evasion. Install zapret2 separately:

### Arch Linux

```bash
# Using yay
yay -S zapret2

# Or using pacman (if available in official repos)
sudo pacman -S zapret2
```

### From Source

```bash
# Clone zapret2 repository
git clone https://github.com/bol-van/zapret2.git
cd zapret2

# Build (requires lua/jit)
./build.sh
```

### From Pre-built Packages

Download pre-built packages from the [zapret2 releases page](https://github.com/bol-van/zapret2/releases).

## Configuration

After installation, configure vampirat-anti-dpi-anti-dpi:

```bash
# Create config directory
mkdir -p ~/.config/vampirat-anti-dpi

# Copy example config
cp /path/to/vampirat-anti-dpi/config.example.json ~/.config/vampirat-anti-dpi/config.json

# Edit configuration
nano ~/.config/vampirat-anti-dpi/config.json
```

### Common Configuration Options

```json
{
  "general": {
    "log_level": "info"
  },
  "zapret": {
    "profile": "default"
  },
  "repository": {
    "url": "https://api.vampirat-anti-dpi.dev/v1/strategies"
  }
}
```

## Verification

Verify installation:

```bash
# Check version
vampirat-anti-dpi --version

# Check help
vampirat-anti-dpi help

# Test basic command
vampirat-anti-dpi list
```

## Troubleshooting

### Installation Fails with Permission Errors

```bash
# Run with elevated privileges (Linux)
sudo cargo install --path .
```

### Missing Dependencies

```bash
# Install missing Rust components
rustup component add rust-src

# Or install via package manager
sudo apt install rust-src  # Debian/Ubuntu
```

### Command Not Found

```bash
# Ensure binary is in PATH
export PATH="$HOME/.cargo/bin:$PATH"

# Or add to ~/.bashrc
echo 'export PATH="$HOME/.cargo/bin:$PATH"' >> ~/.bashrc
```

## Updating

### Using Package Manager

```bash
# Arch Linux
yay -S vampirat-anti-dpi

# Or
sudo pacman -S vampirat-anti-dpi
```

### Manual Update

```bash
cd /path/to/vampirat-anti-dpi
git pull
cargo build --release
sudo cp target/release/vampirat-anti-dpi /usr/local/bin/vampirat-anti-dpi
```

## Post-Installation

### Set Up Default Profile

```bash
# Create default profile configuration
vampirat-anti-dpi configure --key profile --value "default"
```

### Test Strategy Discovery

```bash
# Search for available strategies
vampirat-anti-dpi search http
```

### Configure zapret2 Integration

```bash
# Set zapret2 path (if not in PATH)
vampirat-anti-dpi configure --key zapret.path --value "/path/to/zapret2"
```

## Uninstall

### Arch Linux

```bash
yay -R vampirat-anti-dpi
```

### Manual Removal

```bash
# Remove binary
sudo rm /usr/local/bin/vampirat-anti-dpi

# Remove configuration
rm -rf ~/.config/vampirat-anti-dpi

# Remove source (if cloned)
rm -rf vampirat-anti-dpi-anti-dpi
```
