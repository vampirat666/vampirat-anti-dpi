# vampirat-anti-dpi

A CLI tool for managing [zapret2](https://github.com/bol-van/zapret2) DPI evasion configurations.

![Rust](https://img.shields.io/badge/Rust-1.75+-orange.svg?style=for-the-badge&logo=rust)
![License](https://img.shields.io/badge/License-MIT-blue.svg?style=for-the-badge)
![Status](https://img.shields.io/badge/Status-Early%20Alpha-red.svg?style=for-the-badge)

> **⚠️ Alpha Status**: This is a work-in-progress project. The CLI framework is functional, but most features are placeholders that need implementation.

## Overview

vampirat-anti-dpi provides a unified interface for managing zapret2 DPI evasion configurations and strategies. It's built in Rust and aims to be cross-platform compatible.

## Quick Start

### Installation

```bash
git clone https://github.com/vampirat666/vampirat-anti-dpi.git
cd vampirat-anti-dpi
cargo build --release
```

The binary will be available at `target/release/vampirat-anti-dpi`.

### Basic Commands

```bash
vampirat-anti-dpi --help
vampirat-anti-dpi list
vampirat-anti-dpi search <query>
vampirat-anti-dpi config --help
```

## Commands

### General

| Command | Description |
|---------|-------------|
| `install` | Install strategies or zapret2 |
| `uninstall` | Remove strategies or zapret2 |
| `list` | List strategies |
| `search` | Search repository |
| `test` | Test strategies |
| `configure` | Manage configuration |
| `status` | Show system status |
| `update` | Update database |

### zapret2 Management

| Command | Description |
|---------|-------------|
| `zapret install` | Install zapret2 package |
| `zapret remove` | Remove zapret2 |
| `zapret start` | Start zapret2 service |
| `zapret stop` | Stop zapret2 service |
| `zapret restart` | Restart zapret2 service |
| `zapret reload` | Reload zapret2 configuration |
| `zapret status` | Show zapret2 service status |
| `zapret profiles` | List available zapret2 profiles |
| `zapret set-profile <name>` | Set active profile |
| `zapret get-profile` | Show current profile |
| `zapret apply-strategy <name> -t <target>` | Apply strategy to targets |

## Configuration

Configuration is stored in `~/.config/vampirat-anti-dpi/config.json`.

Environment variables:

- `VAMPIRAT_ANTI_DPI_LOG_LEVEL`: Set log level (trace, debug, info, warn, error)
- `VAMPIRAT_ANTI_DPI_CONFIG`: Override config file path
- `VAMPIRAT_ANTI_DPI_REPOSITORY`: Custom strategy repository URL

Example configuration:

```json
{
  "general": {
    "log_level": "info",
    "show_progress": true
  },
  "zapret": {
    "path": null,
    "profile": "default"
  },
  "repository": {
    "url": "https://example.com/v1/strategies"
  }
}
```

## Project Structure

```
src/
├── main.rs          # Entry point
├── lib.rs           # Library root
├── cli.rs           # Command parsing
├── config.rs        # Configuration management
├── strategies.rs    # Strategy framework
├── zapret.rs        # zapret2 integration
└── ui.rs            # Terminal UI
```

## Development

### Prerequisites

- Rust 1.75+
- `cargo`

### Building

```bash
cargo build --release
```

### Testing

```bash
cargo test
```

## Status and Roadmap

### Implemented ✅

- Project structure and build system
- CLI command framework (clap)
- Configuration loading and environment variable support
- Basic logging

### In Progress 🔧

- Strategy discovery from remote repositories
- Strategy testing framework

### Implemented ✅

- Project structure and build system
- CLI command framework (clap)
- Configuration loading and environment variable support
- Basic logging
- Package manager detection (pacman/yay)
- zapret2 service control (start/stop/reload/status)
- zapret2 installation via package managers
- Profile management

### Not Yet Implemented 🚧

- Interactive terminal UI
- Strategy repository API
- Actual DPI evasion functionality

## Platform Support

| Platform | Status |
|----------|--------|
| Linux | ⚠️ Developed on Arch Linux only |

**Note**: This project was developed and tested only on Linux (Arch Linux). Compatibility with other operating systems is unverified and may require modifications.

## License

This project is licensed under the MIT License - see the [LICENSE](LICENSE) file for details.

## Contributing

Contributions are welcome! This is an early-stage project, so feedback and contributions of any kind are appreciated.

## Acknowledgments

- [zapret2](https://github.com/bol-van/zapret2) - DPI evasion framework
