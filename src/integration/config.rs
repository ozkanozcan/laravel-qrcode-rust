use ::laravel::config::Section;

use crate::options::{Color, Encoding, ErrorCorrection, Style};
use crate::qr::QrCode;

/// The `qrcode` configuration section, read from the environment.
///
/// Override single fields in `src/app.rs` with `config.section_mut::<QrCodeConfig>().size = 512`.
#[derive(Debug, Clone, Section)]
pub struct QrCodeConfig {
    /// Image side in pixels.
    #[env("QRCODE_SIZE", default = 300)]
    pub size: u32,
    /// Quiet zone in modules.
    #[env("QRCODE_MARGIN", default = 4)]
    pub margin: u32,
    /// Error correction level: `L`, `M`, `Q` or `H`.
    #[env("QRCODE_ERROR_CORRECTION", default = ErrorCorrection::Medium)]
    pub error_correction: ErrorCorrection,
    /// Dark module color, `#rrggbb`.
    #[env("QRCODE_FOREGROUND", default = Color::BLACK)]
    pub foreground: Color,
    /// Background color, `#rrggbb`, or `#ffffff00` for transparent.
    #[env("QRCODE_BACKGROUND", default = Color::WHITE)]
    pub background: Color,
    /// Text encoding: `UTF-8`, `ISO-8859-1` or `ASCII`.
    #[env("QRCODE_ENCODING", default = Encoding::Utf8)]
    pub encoding: Encoding,
    /// Module shape: `square` or `dot`.
    #[env("QRCODE_STYLE", default = Style::Square)]
    pub style: Style,
}

impl QrCodeConfig {
    /// A [`QrCode`] builder with this section's defaults applied.
    #[must_use]
    pub fn builder(&self) -> QrCode {
        QrCode::new()
            .size(self.size)
            .margin(self.margin)
            .error_correction(self.error_correction)
            .foreground(self.foreground)
            .background(self.background)
            .encoding(self.encoding)
            .style(self.style)
    }
}
