# Changelog

All notable changes to this project are documented here. The format follows
[Keep a Changelog](https://keepachangelog.com/en/1.1.0/) and the project follows
[Semantic Versioning](https://semver.org/) (0.x releases may change the API between minor versions).

## [0.1.5] - 2026-12-25

### Changed

- Accept Laravel Rust 0.5 as well as 0.1 to 0.4 (`laravel-rust = ">=0.1, <0.6"`). No code changes; the package builds
  and its tests pass on 0.5.

## [0.1.4] - 2026-12-18

### Changed

- The `laravel` feature now accepts Laravel Rust 0.4 as well as 0.1 to 0.3 (`laravel-rust = ">=0.1, <0.5"`). No
  code changes; the package builds and its tests pass on 0.4.

## [0.1.3] - 2026-12-09

### Changed

- The `laravel` feature now accepts Laravel Rust 0.3 as well as 0.1 and 0.2 (`laravel-rust = ">=0.1, <0.4"`). No
  code changes; the package builds and its tests pass on 0.3.

## [0.1.2] - 2026-12-05

### Changed

- The `laravel` feature now accepts Laravel Rust 0.2 as well as 0.1 (`laravel-rust = ">=0.1, <0.3"`). No code
  changes; the package builds and its tests pass on both lines.

## [0.1.1] - 2026-12-02

### Changed

- README states that this is a community package, not an official Laravel package, and links to the full list of OzSuite packages.

## [0.1.0] - 2026-12-02

First release, a Rust counterpart of the PHP package `simplesoftwareio/simple-qrcode`.

### Added

- `QrCode` fluent builder: size, margin, error correction, foreground and background color (with alpha),
  encoding (UTF-8, ISO-8859-1, ASCII), module style (square or dot) and a forced version.
- SVG output (document, inline element and `data:` URI) and PNG output (bytes and `data:` URI, `png` feature).
- Logo merge into PNG output, with automatic error correction `H` and a size limit.
- `payload` helpers: email, phone, SMS, geo, Bitcoin, Wi-Fi and vCard.
- Typed `Error` for oversized data, bad options, too-small PNG sizes and bad logos.
- `laravel` feature (default): `QrCodeConfig` section with `QRCODE_*` variables, `QrCodeServiceProvider`,
  `QrCodeFactory` singleton and `svg_response` / `png_response` helpers.
- `minijinja` feature (default): `qrcode(..)` and `qrcode_uri(..)` view functions.
