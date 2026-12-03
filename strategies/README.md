# Strategy Repository for vampirat-anti-dpi

This directory contains ready-made DPI evasion strategies specifically configured for the Russian Federation.

## Available Strategies

### Telegram
- **telegram-dpi-evasion**: Optimized for Telegram traffic evasion using fragmentation, port randomization, and header obfuscation.

### YouTube
- **youtube-dpi-evasion**: HTTP-based evasion for YouTube streaming with domain fallback and TLS fingerprint modification.

### WhatsApp
- **whatsapp-dpi-evasion**: TLS-focused evasion for WhatsApp with randomization and packet fragmentation.

## Strategy Format

Each strategy is defined in a JSON file with the following structure:

```json
{
  "name": "strategy-name",
  "description": "Human-readable description",
  "region": "RU",
  "type": "http|tls|udp|mixed",
  "targets": ["domain1.com", "*.domain2.com"],
  "strategies": [
    {
      "name": "technique-name",
      "description": "What this technique does",
      "enabled": true,
      "order": 1
    }
  ],
  "zapret2_config": {
    "filter": "name",
    "mode": "blacklist",
    "blacklist": ["domains"],
    "rewrite": "rewrite"
  },
  "version": "1.0.0"
}
```

## Strategy Types

- **HTTP**: Optimized for HTTP/HTTPS traffic
- **TLS**: Focuses on TLS layer evasion
- **UDP**: For UDP-based protocols
- **Mixed**: Combines multiple techniques

## Usage

Strategies can be:
1. Installed locally (in this directory)
2. Fetched from remote repositories
3. Custom-defined by users

## Contributing

To add a new strategy:
1. Create a JSON file with the strategy definition
2. Ensure it follows the format above
3. Test against actual targets
4. Submit for review

## License

All strategies are MIT licensed.
