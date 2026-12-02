//! Core behaviour: options, SVG structure, PNG output and decode round-trips with `rqrr`.

use laravel_qrcode::{Color, Encoding, Error, ErrorCorrection, QrCode, Style, payload};

/// Decodes a grayscale raster, one `u8` per pixel, and returns the single code's text.
fn decode_gray(width: usize, height: usize, pixels: &[u8]) -> String {
    let mut image = rqrr::PreparedImage::prepare_from_greyscale(width, height, |x, y| pixels[y * width + x]);
    let grids = image.detect_grids();

    assert_eq!(grids.len(), 1, "expected exactly one QR code in the image");

    grids[0].decode().expect("the code should decode").1
}

/// Renders the square-module SVG path to a grayscale raster so the SVG can be decoded too.
fn rasterize_svg(svg: &str, scale: usize) -> (usize, Vec<u8>) {
    let total: usize = svg
        .split("viewBox=\"0 0 ")
        .nth(1)
        .and_then(|rest| rest.split(' ').next())
        .and_then(|value| value.parse().ok())
        .expect("viewBox");
    let side = total * scale;
    let mut pixels = vec![255_u8; side * side];
    let path = svg
        .split(" d=\"")
        .nth(1)
        .and_then(|rest| rest.split('"').next())
        .expect("path data");

    for command in path.split('M').filter(|part| !part.is_empty()) {
        let (origin, rest) = command.split_once('h').expect("horizontal run");
        let (x, y) = origin.split_once(',').expect("origin");
        let (x, y): (usize, usize) = (x.parse().expect("x"), y.parse().expect("y"));
        let length: usize = rest
            .split('v')
            .next()
            .and_then(|value| value.parse().ok())
            .expect("run length");

        for py in y * scale..(y + 1) * scale {
            for px in x * scale..(x + length) * scale {
                pixels[py * side + px] = 0;
            }
        }
    }

    (side, pixels)
}

#[cfg(feature = "png")]
fn decode_png(bytes: &[u8]) -> (u32, u32, Vec<u8>) {
    let mut reader = png::Decoder::new(std::io::Cursor::new(bytes))
        .read_info()
        .expect("valid png");
    let mut buffer = vec![0; reader.output_buffer_size().expect("size")];
    let frame = reader.next_frame(&mut buffer).expect("frame");

    assert_eq!(reader.output_color_type().0, png::ColorType::Rgba);

    let gray = buffer[..frame.buffer_size()]
        .as_chunks::<4>()
        .0
        .iter()
        .map(|p| p[0])
        .collect();

    (frame.width, frame.height, gray)
}

#[test]
fn svg_has_the_expected_structure() {
    let svg = QrCode::new()
        .size(256)
        .margin(2)
        .foreground(Color::from_hex("#1d4ed8").unwrap())
        .background(Color::from_hex("#fff").unwrap())
        .svg("hello")
        .unwrap();

    assert!(svg.starts_with("<?xml version=\"1.0\" encoding=\"UTF-8\"?>\n<svg "));
    assert!(svg.contains("width=\"256\" height=\"256\""));
    assert!(
        svg.contains("viewBox=\"0 0 25 25\""),
        "version 1 is 21 modules plus 2 x 2 margin = 25: {svg}"
    );
    assert!(svg.contains("<rect width=\"25\" height=\"25\" fill=\"#ffffff\"/>"));
    assert!(svg.contains("<path fill=\"#1d4ed8\" d=\"M"));
    assert!(svg.trim_end().ends_with("</svg>"));
}

#[test]
fn a_transparent_background_leaves_out_the_rect() {
    let svg = QrCode::new().background(Color::TRANSPARENT).svg("x").unwrap();

    assert!(!svg.contains("<rect"));
}

#[test]
fn inline_svg_has_no_xml_prolog() {
    let svg = QrCode::new().svg_inline("x").unwrap();

    assert!(svg.starts_with("<svg "));
    assert!(svg.ends_with("</svg>"));
}

#[test]
fn svg_round_trips_through_a_decoder() {
    let text = "https://laravel.com/rust?ref=qrcode";
    let svg = QrCode::new()
        .error_correction(ErrorCorrection::Quartile)
        .svg(text)
        .unwrap();
    let (side, pixels) = rasterize_svg(&svg, 6);

    assert_eq!(decode_gray(side, side, &pixels), text);
}

#[test]
fn dot_style_uses_arcs_but_keeps_square_finder_patterns() {
    let svg = QrCode::new().style(Style::Dot).svg("dots").unwrap();

    assert!(svg.contains("a.5,.5 0 1,0 1,0"));
    assert!(svg.contains("h7v1h-7z"), "the finder pattern top row is a 7 module run");
}

#[test]
fn the_matrix_reports_its_size_and_finder_corner() {
    let matrix = QrCode::new().matrix("hi").unwrap();

    assert_eq!(matrix.width(), 21);
    assert!(matrix.is_dark(0, 0));
    assert!(!matrix.is_dark(100, 100));
}

#[test]
fn forcing_a_version_changes_the_size() {
    assert_eq!(QrCode::new().version(5).matrix("a").unwrap().width(), 37);
    assert!(matches!(
        QrCode::new().version(0).svg("a"),
        Err(Error::InvalidVersion(0))
    ));
    assert!(matches!(
        QrCode::new().version(41).svg("a"),
        Err(Error::InvalidVersion(41))
    ));
}

#[test]
fn oversized_data_is_a_typed_error() {
    let data = "x".repeat(5000);

    assert!(matches!(QrCode::new().svg(&data), Err(Error::Encode(_))));
}

#[test]
fn encodings_convert_or_reject_characters() {
    let latin = QrCode::new().encoding(Encoding::Iso8859_1);

    assert!(latin.svg("caf\u{e9}").is_ok());
    assert!(matches!(
        latin.svg("\u{20ac}"),
        Err(Error::UnsupportedCharacter('\u{20ac}'))
    ));
    assert!(matches!(
        QrCode::new().encoding(Encoding::Ascii).svg("caf\u{e9}"),
        Err(Error::UnsupportedCharacter('\u{e9}'))
    ));
}

#[test]
fn options_parse_from_strings() {
    assert_eq!("h".parse::<ErrorCorrection>().unwrap(), ErrorCorrection::High);
    assert_eq!("Dot".parse::<Style>().unwrap(), Style::Dot);
    assert_eq!("latin1".parse::<Encoding>().unwrap(), Encoding::Iso8859_1);
    assert_eq!("#0af".parse::<Color>().unwrap(), Color::rgb(0, 170, 255));
    assert_eq!(
        "#11223344".parse::<Color>().unwrap(),
        Color::rgba(0x11, 0x22, 0x33, 0x44)
    );
    assert!(matches!("nope".parse::<Color>(), Err(Error::InvalidColor(_))));
    assert!(matches!(
        "nope".parse::<Style>(),
        Err(Error::InvalidOption { option: "style", .. })
    ));
}

#[test]
fn data_uris_have_the_right_prefix() {
    let uri = QrCode::new().svg_data_uri("x").unwrap();

    assert!(uri.starts_with("data:image/svg+xml;base64,PD94bWwg"));
}

#[test]
fn payload_strings_scan_back_to_the_same_text() {
    let text = payload::wifi("Office", "s3cret");
    let svg = QrCode::new().svg(&text).unwrap();
    let (side, pixels) = rasterize_svg(&svg, 6);

    assert_eq!(decode_gray(side, side, &pixels), "WIFI:T:WPA;S:Office;P:s3cret;;");
}

#[cfg(feature = "png")]
mod png_output {
    use super::*;

    #[test]
    fn png_has_a_valid_header_and_the_exact_size() {
        let bytes = QrCode::new().size(300).png("hello").unwrap();
        let (width, height, _) = decode_png(&bytes);

        assert_eq!(&bytes[..8], b"\x89PNG\r\n\x1a\n");
        assert_eq!((width, height), (300, 300));
    }

    #[test]
    fn png_round_trips_through_a_decoder() {
        let text = "Laravel Rust \u{1f980} QR";
        let bytes = QrCode::new().size(280).margin(4).png(text).unwrap();
        let (width, height, gray) = decode_png(&bytes);

        assert_eq!(decode_gray(width as usize, height as usize, &gray), text);
    }

    #[test]
    fn dot_style_png_still_decodes() {
        let bytes = QrCode::new().style(Style::Dot).size(420).png("dotted").unwrap();
        let (width, height, gray) = decode_png(&bytes);

        assert_eq!(decode_gray(width as usize, height as usize, &gray), "dotted");
    }

    #[test]
    fn a_size_below_one_pixel_per_module_is_a_typed_error() {
        let error = QrCode::new().size(20).png("hello").unwrap_err();

        assert!(matches!(error, Error::SizeTooSmall { size: 20, minimum: 29 }));
    }

    #[test]
    fn colors_end_up_in_the_pixels() {
        let bytes = QrCode::new()
            .size(58)
            .margin(4)
            .foreground(Color::rgb(255, 0, 0))
            .background(Color::TRANSPARENT)
            .png("c")
            .unwrap();
        let mut reader = png::Decoder::new(std::io::Cursor::new(&bytes[..])).read_info().unwrap();
        let mut buffer = vec![0; reader.output_buffer_size().unwrap()];
        reader.next_frame(&mut buffer).unwrap();

        assert_eq!(
            &buffer[..4],
            &[255, 255, 255, 0],
            "the corner is the transparent background"
        );
        assert!(buffer.as_chunks::<4>().0.contains(&[255, 0, 0, 255]));
    }

    fn logo_png() -> Vec<u8> {
        let mut out = Vec::new();
        let mut encoder = png::Encoder::new(&mut out, 8, 8);
        encoder.set_color(png::ColorType::Rgba);
        encoder.set_depth(png::BitDepth::Eight);
        let mut writer = encoder.write_header().unwrap();
        writer.write_image_data(&[0, 128, 255, 255].repeat(64)).unwrap();
        writer.finish().unwrap();

        out
    }

    #[test]
    fn a_merged_logo_is_visible_and_the_code_still_decodes() {
        let text = "https://laravel.com/rust/qrcode-with-logo";
        let bytes = QrCode::new().size(500).logo(logo_png()).png(text).unwrap();
        let mut reader = png::Decoder::new(std::io::Cursor::new(&bytes[..])).read_info().unwrap();
        let mut buffer = vec![0; reader.output_buffer_size().unwrap()];
        let frame = reader.next_frame(&mut buffer).unwrap();
        let center = ((250 * 500) + 250) * 4;

        assert_eq!(&buffer[center..center + 4], &[0, 128, 255, 255]);

        let gray: Vec<u8> = buffer[..frame.buffer_size()]
            .as_chunks::<4>()
            .0
            .iter()
            .map(|p| p[0])
            .collect();

        assert_eq!(decode_gray(500, 500, &gray), text);
    }

    #[test]
    fn a_logo_that_is_too_large_or_not_a_png_is_rejected() {
        let too_large = QrCode::new().logo(logo_png()).logo_ratio(0.5).png("x").unwrap_err();
        let garbage = QrCode::new().logo(b"not a png".to_vec()).png("x").unwrap_err();

        assert!(matches!(too_large, Error::Logo(_)));
        assert!(matches!(garbage, Error::Logo(_)));
    }

    #[test]
    fn png_data_uris_have_the_right_prefix() {
        assert!(
            QrCode::new()
                .png_data_uri("x")
                .unwrap()
                .starts_with("data:image/png;base64,iVBORw0KGgo")
        );
    }
}
