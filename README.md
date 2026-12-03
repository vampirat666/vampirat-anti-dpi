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

| Command | Description |
|---------|-------------|
| `install` | Install strategies |
| `uninstall` | Remove strategies |
| `list` | List strategies |
| `search` | Search repository |
| `test` | Test strategies |
| `configure` | Manage configuration |
| `status` | Show system status |
| `update` | Update database |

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
- zapret2 integration

### Not Yet Implemented 🚧

- Interactive terminal UI
- Package manager integration (yay, pacman, apt)
- Strategy repository API
- Actual DPI evasion functionality

## Platform Support

| Platform | Build Status | Notes |
|----------|-------------|-------|
| Linux | ✅ | Tested on Arch Linux |
| FreeBSD | ✅ | Builds successfully |
| Windows | ✅ | Builds successfully |
| macOS | ? | Builds, untested |
| OpenBSD | ? | Builds, untested |

**Note**: This project was primarily developed and tested on Arch Linux. Support for other platforms is based on the build system and may require adjustments for full functionality.

## License

This project is licensed under the MIT License - see the [LICENSE](LICENSE) file for details.

## Contributing

Contributions are welcome! This is an early-stage project, so feedback and contributions of any kind are appreciated.

## Acknowledgments

- [zapret2](https://github.com/bol-van/zapret2) - DPI evasion framework
