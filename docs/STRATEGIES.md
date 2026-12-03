# Strategy Management Guide

This guide explains how to discover, test, and manage anti-DPI strategies with vampirat-anti-dpi-anti-dpi.

## Strategy Types

vampirat-anti-dpi-anti-dpi supports several types of anti-DPI strategies:

### HTTP Strategies
- **http-fooling**: HTTP request/response manipulation
- **http-header-casing**: Header case randomization
- **http-method-case**: HTTP method case manipulation
- **http-pseudo-headers**: Pseudo-header injection

### TLS Strategies
- **tls-client-hello**: TLS client hello manipulation
- **tls-session-resumption**: TLS session resumption handling
- **tls-jitter**: TLS packet jitter insertion
- **tls-faking**: TLS header faking

### UDP Strategies
- **udp-relay**: UDP relay techniques
- **udp-faking**: UDP packet faking
- **udp-length**: UDP length manipulation

### Mixed Strategies
- **circular**: Circular strategy rotation
- **repeater**: Strategy repetition with variations
- **condition**: Conditional strategy selection

## Strategy Discovery

### Search for Strategies

```bash
# Search by keyword
vampirat-anti-dpi search http

# Search with description filter
vampirat-anti-dpi search --description-only http

# Limit results
vampirat-anti-dpi search tls -n 10

# Filter by platform
vampirat-anti-dpi search mixed --os linux

# Filter by type
vampirat-anti-dpi search --type http --type tls
```

### List Available Strategies

```bash
# Show all available strategies
vampirat-anti-dpi list --available

# Show installed strategies
vampirat-anti-dpi list --installed

# Show both with details
vampirat-anti-dpi list --verbose
```

### Get Strategy Details

```bash
# Get detailed information
vampirat-anti-dpi show <strategy-name>
```

## Installing Strategies

### Install Single Strategy

```bash
vampirat-anti-dpi install <strategy-name>
```

### Install from Local Path

```bash
vampirat-anti-dpi install -p /path/to/strategy
```

### Install with Latest Version

```bash
vampirat-anti-dpi install --latest <strategy-name>
```

### Install Multiple Strategies

```bash
vampirat-anti-dpi install strategy1 strategy2 strategy3
```

### Install All Available

```bash
vampirat-anti-dpi install --all
```

### Install with Force

```bash
vampirat-anti-dpi install --force <strategy-name>
```

## Testing Strategies

### Basic Test

```bash
vampirat-anti-dpi test <strategy-name> -t example.com
```

### Test Against Multiple Targets

```bash
vampirat-anti-dpi test <strategy-name> \
  -t example.com \
  -t test.com \
  -t another.com
```

### Test with Custom Mode

```bash
# Quick test (minimal)
vampirat-anti-dpi test <strategy-name> --mode quick

# Full test (comprehensive)
vampirat-anti-dpi test <strategy-name> --mode full

# Stress test (high load)
vampirat-anti-dpi test <strategy-name> --mode stress
```

### Test with Timeout

```bash
vampirat-anti-dpi test <strategy-name> --timeout 60
```

### Continuous Testing

```bash
vampirat-anti-dpi test <strategy-name> --continuous
```

### JSON Output

```bash
vampirat-anti-dpi test <strategy-name> --json
```

## Strategy Configuration

### Create Custom Profile

```bash
vampirat-anti-dpi configure \
  --key strategy.name \
  --value "custom-strategy"
```

### Configure Strategy Options

```bash
vampirat-anti-dpi configure \
  --key strategy.options.timeout \
  --value "30"
```

### Load Configuration from File

```bash
vampirat-anti-dpi configure -f strategy-config.json
```

### Reset Configuration

```bash
vampirat-anti-dpi configure --reset
```

## Strategy Lifecycle

### Remove Strategy

```bash
vampirat-anti-dpi uninstall <strategy-name>
```

### Purge Strategy and Config

```bash
vampirat-anti-dpi uninstall --purge <strategy-name>
```

### Uninstall Without Removing zapret2

```bash
vampirat-anti-dpi uninstall --no-remove-zapret <strategy-name>
```

## Advanced Topics

### Custom Strategy Repository

```json
{
  "repository": {
    "url": "https://your-custom-repo.com/strategies"
  }
}
```

### Whitelist/Blacklist Strategies

```json
{
  "repository": {
    "whitelist": ["strategy1", "strategy2"],
    "blacklist": ["strategy3"]
  }
}
```

### Custom Strategy Paths

```json
{
  "repository": {
    "custom_paths": [
      "/path/to/custom-strategies"
    ]
  }
}
```

### Parallel Operations

```json
{
  "repository": {
    "max_parallel": 8
  }
}
```

## Strategy Examples

### HTTP Strategy Example

```json
{
  "name": "http-fooling",
  "title": "HTTP Fooling",
  "description": "HTTP request manipulation for DPI evasion",
  "strategy_type": "http",
  "platforms": ["linux", "freebsd", "windows"],
  "dependencies": ["zapret2>=1.0.0"],
  "version": "1.0.0"
}
```

### TLS Strategy Example

```json
{
  "name": "tls-fallback",
  "title": "TLS Fallback",
  "description": "TLS fallback strategy",
  "strategy_type": "tls",
  "platforms": ["linux", "freebsd"],
  "dependencies": ["zapret2>=1.0.0"],
  "version": "1.0.0"
}
```

### Mixed Strategy Example

```json
{
  "name": "mixed-mode",
  "title": "Mixed Mode",
  "description": "Multi-protocol strategy",
  "strategy_type": "mixed",
  "platforms": ["linux", "freebsd", "windows", "darwin"],
  "dependencies": ["zapret2>=1.0.0"],
  "version": "1.0.0"
}
```

## Troubleshooting

### Strategy Not Found

```bash
# Verify strategy name
vampirat-anti-dpi search <strategy-name>

# Check available strategies
vampirat-anti-dpi list --available
```

### Strategy Installation Fails

```bash
# Check dependencies
vampirat-anti-dpi list --verbose

# Force installation
vampirat-anti-dpi install --force <strategy-name>
```

### Strategy Test Fails

```bash
# Try different modes
vampirat-anti-dpi test <strategy-name> --mode full

# Increase timeout
vampirat-anti-dpi test <strategy-name> --timeout 120

# Check target connectivity
ping example.com
```

## Best Practices

1. **Test Before Deploying**: Always test strategies in a controlled environment
2. **Start Simple**: Begin with basic strategies before complex ones
3. **Monitor Performance**: Watch for performance degradation
4. **Keep Updated**: Regularly update strategy database
5. **Backup Configurations**: Keep copies of working configurations
