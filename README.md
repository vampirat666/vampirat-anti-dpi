# vampirat-anti-dpi - Anti-DPI Strategy Discovery and Management Tool

A console interface for [`zapret2`](https://github.com/bol-van/zapret2) with cross-platform strategy discovery, inspired by `pnpm` and `pip`.

![Rust](https://img.shields.io/badge/Rust-1.75+-orange.svg?style=for-the-badge&logo=rust)
![License](https://img.shields.io/badge/License-MIT-blue.svg?style=for-the-badge)
![Platform](https://img.shields.io/badge/Platform-Linux%20%7C%20FreeBSD%20%7C%20Windows-blue.svg?style=for-the-badge)

## Features

- **Strategy Discovery**: Automatically discover and test anti-DPI strategies
- **Unified Interface**: Consistent CLI inspired by `pnpm` and `pip`
- **Cross-Platform**: Support for Linux, FreeBSD, OpenBSD, and Windows
- **Package Management**: Install strategies via `yay` (Arch Linux) or other package managers
- **Interactive UI**: Terminal-based interactive interface for strategy management
- **zapret2 Integration**: Native support for zapret2 DPI evasion tool

## Installation

### Arch Linux (via yay)

```bash
yay -S vampirat-anti-dpi
```

### From Source

```bash
git clone https://github.com/yourusername/vampirat-anti-dpi.git
cd vampirat-anti-dpi
cargo install --path .
```

### Direct Binary

Download pre-built binaries from the [releases page](https://github.com/yourusername/vampirat-anti-dpi/releases).

## Quick Start

### Install a Strategy

```bash
vampirat-anti-dpi nstall <strategy-name>
```

### Search for Strategies

```bash
vampirat-anti-dpi earch <query>
```

### Test a Strategy

```bash
vampirat-anti-dpi est <strategy-name> -t <target-domain>
```

### List Available Strategies

```bash
vampirat-anti-dpi ist
```

### Update Package Database

```bash
vampirat-anti-dpi pdate
```

## Commands

| Command | Description |
|---------|-------------|
| `install` | Install anti-DPI strategies or zapret2 |
| `uninstall` | Remove strategies |
| `list` | List available and installed strategies |
| `search` | Search for strategies in the repository |
| `test` | Test a strategy against targets |
| `configure` | Configure anti-DPI settings |
| `status` | Show current status |
| `update` | Update package database |
| `help` | Display help information |

## Usage Examples

### Install All Available Strategies

```bash
vampirat-anti-dpi nstall --all
```

### Install Latest Version

```bash
vampirat-anti-dpi nstall --latest strategy-name
```

### Test Against Multiple Targets

```bash
vampirat-anti-dpi est strategy-name -t example.com -t test.com -t another.com
```

### Configure zapret2 Profile

```bash
vampirat-anti-dpi onfigure --key profile --value "custom-profile"
```

### Show Status

```bash
vampirat-anti-dpi tatus --verbose
```

## Interactive UI

Run `vampirat-anti-dpi` without arguments to enter the interactive terminal UI:

```bash
vampirat-anti-dpi

# Shortcuts:
#   q         Quit
#   ?         Toggle help
#   /         Search
#   Tab       Switch tab
#   j/Down    Move down
#   k/Up      Move up
#   Space     Select
```

## Configuration

Configuration is stored in `~/.config/vampirat-anti-dpi/config.json`:

```json
{
  "general": {
    "log_level": "info",
    "show_progress": true,
    "colors": true
  },
  "zapret": {
    "path": null,
    "profile": "default"
  },
  "repository": {
    "url": "https://api.example.com/v1/strategies"
  }
}
```

Environment variables can also be used:

- `VAMPIRAT_ANTI_DPI_LOG_LEVEL`: Set log level
- `VAMPIRAT_ANTI_DPI_CONFIG`: Override config file path
- `VAMPIRAT_ANTI_DPI_REPOSITORY`: Custom repository URL

## Strategy Types

vampirat-anti-dpi supports different types of anti-DPI strategies:

- **HTTP**: HTTP-specific evasion techniques
- **TLS**: TLS/SSL-specific techniques
- **UDP**: UDP-based strategies
- **Mixed**: Multi-protocol strategies
- **Custom**: User-defined strategies

## Platform Support

| Platform | Status |
|----------|--------|
| Linux (x86_64) | ✅ Full |
| Linux (ARM64) | ✅ Full |
| FreeBSD | ✅ Full |
| OpenBSD | ✅ Full |
| Windows | ✅ Full |
| macOS | ❌ Not supported |

## Architecture

vampirat-anti-dpi consists of several core components:

```
src/
├── main.rs          # Entry point
├── lib.rs           # Library root
├── cli.rs           # Command-line interface
├── config.rs        # Configuration management
├── strategies.rs    # Strategy management
├── zapret.rs        # zapret2 integration
└── ui.rs            # Terminal UI
```

## Development

### Prerequisites

- Rust 1.75 or later
- `cargo`
- Git

### Building

```bash
cargo build --release
```

### Testing

```bash
cargo test
```

### Running Tests with zapret2

```bash
cargo test --features debug-tracing
```

## License

This project is licensed under the MIT License.

## Contributing

Contributions are welcome! Please read the [contributing guidelines](CONTRIBUTING.md) before submitting pull requests.

## Acknowledgments

- [zapret2](https://github.com/bol-van/zapret2) for the excellent DPI evasion framework
- [pnpm](https://pnpm.io/) and [pip](https://pip.pypa.io/) for CLI inspiration
- [ratatui](https://ratatui.rs/) for the terminal UI framework

## References

- [zapret2 Documentation](https://github.com/bol-van/zapret2/blob/master/docs/manual.en.md)
- [zapret2 GitHub](https://github.com/bol-van/zapret2)
