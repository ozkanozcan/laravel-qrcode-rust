//! Generates QR codes from the container's configured defaults and writes them to disk.
//!
//! ```shell
//! QRCODE_SIZE=400 cargo run --example generate
//! ```
//!
//! In a real application the provider is registered in `src/app.rs` and a handler returns
//! `factory.make().svg_response(..)?` or `png_response(..)?`; this example boots a minimal
//! application and saves the images instead.

use laravel::Application;
use laravel_qrcode::{Color, QrCodeFactory, QrCodeServiceProvider, payload};

#[tokio::main]
async fn main() -> laravel::Result<()> {
    let app = Application::configure()
        .with_providers(|providers| {
            providers.add(QrCodeServiceProvider);
        })
        .create();

    app.scope(async || {
        let factory = laravel::resolve::<QrCodeFactory>().await?;

        let link = factory.make().svg("https://laravel.com/rust")?;
        std::fs::write("link.svg", link)?;

        let wifi = factory
            .make()
            .foreground(Color::from_hex("#1d4ed8")?)
            .png(payload::wifi("Office", "correct horse battery staple"))?;
        std::fs::write("wifi.png", wifi)?;

        Ok::<_, laravel::Error>(())
    })
    .await?;

    println!("Wrote link.svg and wifi.png");

    Ok(())
}
