use ::laravel::view::minijinja::value::Kwargs;
use ::laravel::view::minijinja::{Environment, Error as ViewError, ErrorKind, Value};

use crate::error::Error;
use crate::options::{Color, Encoding, ErrorCorrection, Style};
use crate::qr::QrCode;

/// Adds `qrcode(data, ..)` (inline SVG) and `qrcode_uri(data, ..)` (SVG `data:` URI) to a view
/// environment. Both take the keyword arguments `size`, `margin`, `ec`, `color`, `background`,
/// `style` and `encoding`, which override the configured defaults:
///
/// ```text
/// {{ qrcode(url, size=160, color="#1d4ed8") }}
/// <img src="{{ qrcode_uri(url, margin=1) }}" alt="QR code">
/// ```
pub(crate) fn install(environment: &mut Environment<'static>, defaults: &QrCode) {
    let inline = defaults.clone();
    environment.add_function("qrcode", move |data: String, kwargs: Kwargs| {
        let code = configure(&inline, &kwargs)?;

        code.svg_inline(&data).map(Value::from_safe_string).map_err(failed)
    });

    let uri = defaults.clone();
    environment.add_function("qrcode_uri", move |data: String, kwargs: Kwargs| {
        let code = configure(&uri, &kwargs)?;

        code.svg_data_uri(&data).map(Value::from_safe_string).map_err(failed)
    });
}

fn configure(defaults: &QrCode, kwargs: &Kwargs) -> Result<QrCode, ViewError> {
    let mut code = defaults.clone();

    if let Some(size) = kwargs.get::<Option<u32>>("size")? {
        code = code.size(size);
    }

    if let Some(margin) = kwargs.get::<Option<u32>>("margin")? {
        code = code.margin(margin);
    }

    if let Some(level) = kwargs.get::<Option<String>>("ec")? {
        code = code.error_correction(level.parse::<ErrorCorrection>().map_err(failed)?);
    }

    if let Some(color) = kwargs.get::<Option<String>>("color")? {
        code = code.foreground(color.parse::<Color>().map_err(failed)?);
    }

    if let Some(color) = kwargs.get::<Option<String>>("background")? {
        code = code.background(color.parse::<Color>().map_err(failed)?);
    }

    if let Some(style) = kwargs.get::<Option<String>>("style")? {
        code = code.style(style.parse::<Style>().map_err(failed)?);
    }

    if let Some(encoding) = kwargs.get::<Option<String>>("encoding")? {
        code = code.encoding(encoding.parse::<Encoding>().map_err(failed)?);
    }

    kwargs.assert_all_used()?;

    Ok(code)
}

fn failed(error: Error) -> ViewError {
    ViewError::new(ErrorKind::InvalidOperation, error.to_string())
}
