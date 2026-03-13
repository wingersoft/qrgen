# qrgen

A fast command-line tool to generate QR code images.

## Installation

Build from source:

```bash
cargo build --release
```

The binary will be available at `./target/release/qrgen`.

## Usage

```bash
qrgen -t "https://demo.com" -f qr.png
```

### Options

| Option | Description |
|--------|-------------|
| `-t, --text <TEXT>` | Text or URL to encode in the QR code |
| `-f, --file <FILE>` | Output file path (e.g., `qr.png`) |
| `-h, --help` | Print help information |

## Examples

Generate a QR code for a URL:

```bash
qrgen -t "https://example.com" -f website.png
```

Generate a QR code for plain text:

```bash
qrgen -t "Hello, World!" -f greeting.png
```

Generate a QR code for WiFi credentials:

```bash
qrgen -t "WIFI:T:WPA;S:MyNetwork;P:MyPassword;;" -f wifi.png
```

## License

MIT
