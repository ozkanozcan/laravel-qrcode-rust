//! The Laravel Rust integration: provider, config section, container, responses and view functions.
#![cfg(feature = "laravel")]

use laravel::foundation::ApplicationBuilder;
use laravel::testing::prelude::*;
use laravel_qrcode::{Color, ErrorCorrection, QrCodeConfig, QrCodeFactory, QrCodeServiceProvider, Style};

fn configure() -> ApplicationBuilder {
    Application::configure()
        .for_testing(env!("CARGO_MANIFEST_DIR"))
        .with_providers(|providers| {
            providers.add(QrCodeServiceProvider);
        })
}

fn create() -> Application {
    configure().create()
}

#[laravel::test]
async fn the_config_section_has_the_documented_defaults() {
    let app = configure().create();
    let section = app.config().section::<QrCodeConfig>().clone();

    assert_eq!(section.size, 300);
    assert_eq!(section.margin, 4);
    assert_eq!(section.error_correction, ErrorCorrection::Medium);
    assert_eq!(section.foreground, Color::BLACK);
    assert_eq!(section.background, Color::WHITE);
    assert_eq!(section.style, Style::Square);
}

#[laravel::test]
async fn the_config_section_reads_the_environment() {
    let app = configure()
        .with_envs([
            ("QRCODE_SIZE", "128"),
            ("QRCODE_MARGIN", "1"),
            ("QRCODE_ERROR_CORRECTION", "H"),
            ("QRCODE_FOREGROUND", "#112233"),
            ("QRCODE_BACKGROUND", "#ffffff00"),
            ("QRCODE_STYLE", "dot"),
            ("QRCODE_ENCODING", "ISO-8859-1"),
        ])
        .create();
    let section = app.config().section::<QrCodeConfig>().clone();

    assert_eq!(section.size, 128);
    assert_eq!(section.margin, 1);
    assert_eq!(section.error_correction, ErrorCorrection::High);
    assert_eq!(section.foreground, Color::rgb(0x11, 0x22, 0x33));
    assert_eq!(section.background, Color::TRANSPARENT);
    assert_eq!(section.style, Style::Dot);

    let svg = section.builder().svg("x").unwrap();

    assert!(svg.contains("width=\"128\""));
    assert!(svg.contains("fill=\"#112233\""));
}

#[laravel::test(app = create)]
async fn the_factory_is_resolved_and_applies_the_config(app: Application) -> laravel::Result<()> {
    let factory = app.resolve::<QrCodeFactory>().await;
    let svg = factory.make().size(64).svg("x")?;

    assert!(svg.contains("width=\"64\""));
    assert!(
        svg.contains("viewBox=\"0 0 29 29\""),
        "the default 4 module margin applies"
    );

    Ok(())
}

#[laravel::test(app = create)]
async fn the_svg_response_has_the_right_content_type_and_body(app: Application) -> laravel::Result<()> {
    let factory = app.resolve::<QrCodeFactory>().await;
    let response = factory.make().svg_response("https://laravel.com/rust")?;

    assert_eq!(response.status(), 200);
    assert_eq!(response.headers()["content-type"], "image/svg+xml");

    let body = axum::body::to_bytes(response.into_http().into_body(), usize::MAX)
        .await
        .map_err(|error| laravel::Error::from(std::io::Error::other(error)))?;

    assert!(body.starts_with(b"<?xml"));

    Ok(())
}

#[cfg(feature = "png")]
#[laravel::test(app = create)]
async fn the_png_response_has_the_right_content_type_and_body(app: Application) -> laravel::Result<()> {
    let factory = app.resolve::<QrCodeFactory>().await;
    let response = factory.make().size(200).png_response("hello")?;

    assert_eq!(response.headers()["content-type"], "image/png");

    let body = axum::body::to_bytes(response.into_http().into_body(), usize::MAX)
        .await
        .map_err(|error| laravel::Error::from(std::io::Error::other(error)))?;

    assert_eq!(&body[..8], b"\x89PNG\r\n\x1a\n");

    Ok(())
}

#[cfg(feature = "minijinja")]
mod views {
    use super::*;
    use laravel::view::view;

    fn with_views() -> Application {
        configure()
            .with_views(|views, _| {
                views.namespace("qr", concat!(env!("CARGO_MANIFEST_DIR"), "/tests/views"));
            })
            .create()
    }

    #[laravel::test(app = with_views)]
    async fn the_qrcode_function_renders_inline_svg_that_is_not_escaped(app: Application) -> laravel::Result<()> {
        let _ = &app;
        let html = view("qr::demo", ()).render()?.into_string();

        assert!(html.contains("<svg xmlns=\"http://www.w3.org/2000/svg\""), "{html}");
        assert!(html.contains("width=\"120\" height=\"120\""));
        assert!(html.contains("fill=\"#ff0000\""));
        assert!(
            html.contains("viewBox=\"0 0 27 27\""),
            "a version 2 code (25 modules) plus a 1 module margin"
        );
        assert!(!html.contains("&lt;svg"));

        Ok(())
    }

    #[laravel::test(app = with_views)]
    async fn the_qrcode_uri_function_renders_a_data_uri(app: Application) -> laravel::Result<()> {
        let _ = &app;
        let html = view("qr::demo", ()).render()?.into_string();

        assert!(html.contains("<img src=\"data:image/svg+xml;base64,"), "{html}");

        Ok(())
    }

    #[laravel::test(app = with_views)]
    async fn a_bad_argument_fails_the_render(app: Application) -> laravel::Result<()> {
        let _ = &app;

        assert!(view("qr::broken", ()).render().is_err());

        Ok(())
    }
}
