# Strategy Management (Planned)

This document outlines the planned strategy management features.

> **Note**: Strategy discovery and management features are currently placeholder implementations and are not yet functional.

## Strategy Types (Planned)

The project intends to support different types of anti-DPI strategies:

- **HTTP**: HTTP-specific evasion techniques
- **TLS**: TLS/SSL-specific techniques
- **UDP**: UDP-based strategies
- **Mixed**: Multi-protocol strategies
- **Custom**: User-defined strategies

## Planned Commands

### Search Strategies

```bash
vampirat-anti-dpi search <query>
vampirat-anti-dpi search --description-only <query>
vampirat-anti-dpi search -n <limit>
vampirat-anti-dpi search --os <platform>
vampirat-anti-dpi search --type <strategy-type>
```

### List Strategies

```bash
vampirat-anti-dpi list --installed
vampirat-anti-dpi list --available
vampirat-anti-dpi list --verbose
vampirat-anti-dpi list --format json
```

### Install Strategies

```bash
vampirat-anti-dpi install <strategy-name>
vampirat-anti-dpi install -p <path>
vampirat-anti-dpi install --latest <strategy-name>
vampirat-anti-dpi install --all
vampirat-anti-dpi install --force <strategy-name>
```

### Test Strategies

```bash
vampirat-anti-dpi test <strategy-name> -t <target>
vampirat-anti-dpi test <strategy-name> --mode <quick|full|stress>
vampirat-anti-dpi test <strategy-name> --timeout <seconds>
vampirat-anti-dpi test <strategy-name> --continuous
vampirat-anti-dpi test <strategy-name> --json
```

### Configure Strategies

```bash
vampirat-anti-dpi configure --key <key> --value <value>
vampirat-anti-dpi configure -f <file>
vampirat-anti-dpi configure --reset
```

### Uninstall Strategies

```bash
vampirat-anti-dpi uninstall <strategy-name>
vampirat-anti-dpi uninstall --purge <strategy-name>
```

## Configuration

### Strategy Repository

```json
{
  "repository": {
    "url": "https://api.example.com/v1/strategies",
    "check_updates": true,
    "max_parallel": 4,
    "custom_paths": [],
    "whitelist": [],
    "blacklist": []
  }
}
```

## Status

| Feature | Status |
|---------|--------|
| Strategy Discovery | 🚧 Not Implemented |
| Strategy Testing | 🚧 Not Implemented |
| Strategy Repository | 🚧 Not Implemented |
| Strategy Installation | 🔧 Framework Only |
| Strategy Configuration | ✅ Implemented (placeholder) |
