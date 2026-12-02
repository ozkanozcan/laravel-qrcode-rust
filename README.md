# laravel-qrcode

> Part of **OzSuite**, open-source packages for Laravel Rust by Özkan Özcan. See [all OzSuite packages](#ozsuite-packages).

QR code generation for [Laravel Rust](https://laravel.com/rust): a fluent builder that renders SVG and PNG, data-type
helpers, a config section, view functions and response helpers. It is the Rust counterpart of the PHP package
[`simplesoftwareio/simple-qrcode`](https://www.simplesoftwareio.com/docs/v4/simple-qrcode). The builder works without
the framework too.

> **Beta notice.** Laravel Rust (`laravel-rust` 0.1.x) is in beta and its API may change before 1.0. All framework
> code in this crate lives in the `integration` module behind the `laravel` feature, so a framework change only
> touches that layer. The core builder does not depend on the framework.

## Installation

```shell
cargo add laravel-qrcode
```

Without Laravel Rust, SVG only (smallest build):

```shell
cargo add laravel-qrcode --no-default-features
```

## Register the provider

Laravel Rust has no package auto-discovery. Add the provider in `src/app.rs`:

```rust
use laravel::Application;
use laravel_qrcode::QrCodeServiceProvider;

Application::configure().with_providers(|providers| {
    providers.add(QrCodeServiceProvider);
})
```

The provider registers the `qrcode` config section, a `QrCodeFactory` singleton and the view functions.

## Configuration

Defaults come from the environment. Put them in `.env`:

| Variable | Default | Meaning |
| --- | --- | --- |
| `QRCODE_SIZE` | `300` | Image side in pixels. |
| `QRCODE_MARGIN` | `4` | Quiet zone in modules. |
| `QRCODE_ERROR_CORRECTION` | `M` | `L`, `M`, `Q` or `H`. |
| `QRCODE_FOREGROUND` | `#000000` | Dark module color (`#rgb`, `#rrggbb`, `#rrggbbaa`). |
| `QRCODE_BACKGROUND` | `#ffffff` | Background color, `#ffffff00` for transparent. |
| `QRCODE_ENCODING` | `UTF-8` | `UTF-8`, `ISO-8859-1` or `ASCII`. |
| `QRCODE_STYLE` | `square` | `square` or `dot`. |

Defaults differ from the PHP package on purpose: a 4 module quiet zone (the QR specification) instead of 0, error
correction `M` instead of `L`, and 300 pixels instead of 100.

To change one field in code use `config.section_mut::<QrCodeConfig>()`.

## Usage in Laravel Rust

Return an image from a handler:

```rust
use laravel::container::Inject;
use laravel::http::Response;
use laravel_qrcode::QrCodeFactory;

async fn qr(factory: Inject<QrCodeFactory>) -> laravel::Result<Response> {
    Ok(factory.make().size(240).svg_response("https://laravel.com/rust")?)
}

async fn qr_png(factory: Inject<QrCodeFactory>) -> laravel::Result<Response> {
    Ok(factory.make().png_response("https://laravel.com/rust")?)
}
```

`svg_response` sends `image/svg+xml`, `png_response` sends `image/png`.

In a MiniJinja view (the `minijinja` feature, on by default):

```html
{{ qrcode(url, size=160, color="#1d4ed8") }}
<img src="{{ qrcode_uri(url, margin=1) }}" alt="QR code">
```

`qrcode` inlines the `<svg>` element unescaped, `qrcode_uri` returns an SVG `data:` URI. Keyword arguments override the
configured defaults: `size`, `margin`, `ec`, `color`, `background`, `style`, `encoding`. A bad value fails the render.

## Usage in plain Rust

```rust
use laravel_qrcode::{Color, ErrorCorrection, QrCode, Style, payload};

let svg = QrCode::new()
    .size(256)
    .margin(2)
    .error_correction(ErrorCorrection::High)
    .foreground(Color::from_hex("#1d4ed8")?)
    .style(Style::Dot)
    .svg("https://laravel.com/rust")?;

let png: Vec<u8> = QrCode::new().size(400).png(payload::wifi("Office", "s3cret"))?;

// Logo in the middle of a PNG (error correction rises to H automatically).
let with_logo = QrCode::new().size(500).logo(std::fs::read("logo.png")?).png("https://example.com")?;
```

PNG output is exactly `size` pixels square: modules use the largest whole-pixel scale that fits and leftover pixels
widen the quiet zone. A size below one pixel per module is an `Error::SizeTooSmall`. SVG scales to any size.

### Data helpers

| PHP | Rust |
| --- | --- |
| `QrCode::email($to, $subject, $body)` | `payload::email(to, Some(subject), Some(body))` |
| `QrCode::phoneNumber($n)` | `payload::phone(n)` |
| `QrCode::SMS($n, $msg)` | `payload::sms(n, Some(msg))` |
| `QrCode::geo($lat, $lon)` | `payload::geo(lat, lon)` |
| `QrCode::wiFi([...])` | `payload::Wifi::new(ssid).password(..).hidden(true)` or `payload::wifi(ssid, password)` |
| `QrCode::BTC($addr, $amount)` | `payload::bitcoin(addr, Some(amount), None, None)` |
| (none) | `payload::VCard::new(first, last).phone(..).email(..)` |

Not ported: gradients, per-eye colors, rounded styles other than `dot`, and the EPS format. Logo merge works for PNG
only; SVG output ignores the logo.

## Feature flags

| Feature | Default | Adds |
| --- | --- | --- |
| `png` | yes | PNG output and logo merge, through the small [`png`](https://crates.io/crates/png) crate. |
| `laravel` | yes | Config section, provider, factory, response helpers. |
| `minijinja` | yes | `qrcode(..)` and `qrcode_uri(..)` view functions (needs `laravel`). |

Encoding is done by the [`qrcode`](https://crates.io/crates/qrcode) crate with its default image/SVG features turned
off. This crate draws the modules itself, so there is no `image` dependency tree.

## Testing

```shell
cargo test
cargo test --no-default-features
```

Tests round-trip generated SVG and PNG output through the pure-Rust decoder `rqrr`. No external service is used. The
integration tests boot a testing `Application` with the provider.

## OzSuite packages

OzSuite is a family of open-source packages for Laravel Rust, maintained by Özkan Özcan.

| Crate | What it does |
|---|---|
| [laravel-telegram](https://crates.io/crates/laravel-telegram) | Telegram Bot notification channel |
| [laravel-whatsapp](https://crates.io/crates/laravel-whatsapp) | WhatsApp Business Cloud API notification channel |
| [laravel-twilio](https://crates.io/crates/laravel-twilio) | Twilio SMS, MMS, WhatsApp and voice notifications |
| [laravel-netgsm](https://crates.io/crates/laravel-netgsm) | NetGSM SMS notifications (Turkey) |
| [laravel-iletimerkezi](https://crates.io/crates/laravel-iletimerkezi) | İleti Merkezi SMS notifications (Turkey) |
| **laravel-qrcode** | QR codes as SVG or PNG |
| [laravel-barcode](https://crates.io/crates/laravel-barcode) | 1D barcodes: Code 128, EAN, UPC and more |
| [laravel-sqids](https://crates.io/crates/laravel-sqids) | Short, unique ids with Sqids |
| [laravel-hashids](https://crates.io/crates/laravel-hashids) | Hashids, compatible with PHP vinkla/hashids |
| [laravel-captcha](https://crates.io/crates/laravel-captcha) | reCAPTCHA, Cloudflare Turnstile and hCaptcha |
| [laravel-geoip](https://crates.io/crates/laravel-geoip) | IP geolocation with MaxMind, ipinfo and ip-api |
| [laravel-breadcrumbs](https://crates.io/crates/laravel-breadcrumbs) | Breadcrumbs with HTML and JSON-LD output |
| [laravel-slug](https://crates.io/crates/laravel-slug) | URL slugs for models, Turkish-aware |

## License

MIT. See [LICENSE](LICENSE).
