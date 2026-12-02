#[cfg(feature = "png")]
use std::fmt;
#[cfg(feature = "png")]
use std::sync::Arc;

use qrcode::Version;

use crate::base64;
use crate::error::{Error, Result};
use crate::options::{Color, Encoding, ErrorCorrection, Style};

/// The fluent QR code builder, the counterpart of the PHP package's `QrCode` facade.
///
/// Every option has a default, so `QrCode::new().svg("hello")` works. Defaults differ from the PHP
/// package in three places on purpose: a 4 module quiet zone (the QR specification) instead of 0,
/// error correction level `M` instead of `L`, and a 300 pixel size instead of 100.
///
/// ```
/// use laravel_qrcode::{Color, ErrorCorrection, QrCode};
///
/// let svg = QrCode::new()
///     .size(256)
///     .margin(2)
///     .error_correction(ErrorCorrection::High)
///     .foreground(Color::from_hex("#1d4ed8").unwrap())
///     .svg("https://laravel.com/rust")
///     .unwrap();
///
/// assert!(svg.contains("<svg"));
/// ```
#[derive(Debug, Clone)]
pub struct QrCode {
    size: u32,
    margin: u32,
    error_correction: Option<ErrorCorrection>,
    foreground: Color,
    background: Color,
    encoding: Encoding,
    style: Style,
    version: Option<u8>,
    #[cfg(feature = "png")]
    logo: Option<Logo>,
}

#[cfg(feature = "png")]
#[derive(Clone)]
pub(crate) struct Logo {
    pub(crate) bytes: Arc<[u8]>,
    pub(crate) ratio: f32,
}

#[cfg(feature = "png")]
impl fmt::Debug for Logo {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.debug_struct("Logo")
            .field("bytes", &self.bytes.len())
            .field("ratio", &self.ratio)
            .finish()
    }
}

/// The largest share of the code's width a logo may cover. Larger logos make codes unreadable.
#[cfg(feature = "png")]
pub const MAX_LOGO_RATIO: f32 = 0.3;

impl Default for QrCode {
    fn default() -> Self {
        Self {
            size: 300,
            margin: 4,
            error_correction: None,
            foreground: Color::BLACK,
            background: Color::WHITE,
            encoding: Encoding::Utf8,
            style: Style::Square,
            version: None,
            #[cfg(feature = "png")]
            logo: None,
        }
    }
}

impl QrCode {
    /// A builder with the default options.
    #[must_use]
    pub fn new() -> Self {
        Self::default()
    }

    /// The image side in pixels (`size()`). SVG scales to any size; PNG needs at least one pixel
    /// per module including the margin.
    #[must_use]
    pub const fn size(mut self, pixels: u32) -> Self {
        self.size = pixels;
        self
    }

    /// The quiet zone around the code, in modules (`margin()`).
    #[must_use]
    pub const fn margin(mut self, modules: u32) -> Self {
        self.margin = modules;
        self
    }

    /// The error correction level (`errorCorrection()`).
    #[must_use]
    pub const fn error_correction(mut self, level: ErrorCorrection) -> Self {
        self.error_correction = Some(level);
        self
    }

    /// The color of the dark modules (`color()`).
    #[must_use]
    pub const fn foreground(mut self, color: Color) -> Self {
        self.foreground = color;
        self
    }

    /// The color behind the code (`backgroundColor()`). [`Color::TRANSPARENT`] leaves it out.
    #[must_use]
    pub const fn background(mut self, color: Color) -> Self {
        self.background = color;
        self
    }

    /// The text encoding (`encoding()`).
    #[must_use]
    pub const fn encoding(mut self, encoding: Encoding) -> Self {
        self.encoding = encoding;
        self
    }

    /// The module shape (`style()`).
    #[must_use]
    pub const fn style(mut self, style: Style) -> Self {
        self.style = style;
        self
    }

    /// Forces a QR version from 1 (21 modules) to 40 (177 modules). By default the smallest
    /// version that fits is chosen.
    #[must_use]
    pub const fn version(mut self, version: u8) -> Self {
        self.version = Some(version);
        self
    }

    /// Merges a PNG logo into the center of PNG output (`merge()`). Error correction is raised
    /// to `H` unless you set a level yourself. SVG output ignores the logo.
    #[cfg(feature = "png")]
    #[must_use]
    pub fn logo(mut self, png: impl Into<Arc<[u8]>>) -> Self {
        let ratio = self.logo.as_ref().map_or(0.2, |logo| logo.ratio);
        self.logo = Some(Logo {
            bytes: png.into(),
            ratio,
        });
        self
    }

    /// The share of the code's width the logo covers, `0.2` by default. Values above
    /// [`MAX_LOGO_RATIO`] make rendering fail with [`Error::Logo`].
    #[cfg(feature = "png")]
    #[must_use]
    pub fn logo_ratio(mut self, ratio: f32) -> Self {
        if let Some(logo) = self.logo.as_mut() {
            logo.ratio = ratio;
        }
        self
    }

    /// Encodes `data` into a module matrix without rendering it.
    ///
    /// # Errors
    ///
    /// [`Error::Encode`] when the data does not fit, [`Error::InvalidVersion`] for a version
    /// outside `1..=40`, [`Error::UnsupportedCharacter`] when the encoding cannot represent it.
    pub fn matrix(&self, data: impl AsRef<str>) -> Result<Matrix> {
        let bytes = self.encoding.encode(data.as_ref())?;
        let level = self.effective_error_correction().level();

        let code = match self.version {
            Some(version) if (1..=40).contains(&version) => {
                qrcode::QrCode::with_version(&bytes, Version::Normal(i16::from(version)), level)?
            }
            Some(version) => return Err(Error::InvalidVersion(version)),
            None => qrcode::QrCode::with_error_correction_level(&bytes, level)?,
        };

        Ok(Matrix {
            width: code.width(),
            modules: code
                .to_colors()
                .into_iter()
                .map(|color| color == qrcode::Color::Dark)
                .collect(),
        })
    }

    /// Renders an SVG document (`generate()` with the default `svg` format).
    ///
    /// # Errors
    ///
    /// The errors of [`matrix`](Self::matrix).
    pub fn svg(&self, data: impl AsRef<str>) -> Result<String> {
        Ok(crate::svg::render(&self.matrix(data)?, &self.render_options(), true))
    }

    /// Renders the `<svg>` element without the XML prolog, to inline in HTML.
    ///
    /// # Errors
    ///
    /// The errors of [`matrix`](Self::matrix).
    pub fn svg_inline(&self, data: impl AsRef<str>) -> Result<String> {
        Ok(crate::svg::render(&self.matrix(data)?, &self.render_options(), false))
    }

    /// Renders a PNG image (`format('png')`).
    ///
    /// The image is exactly `size` pixels square. Modules are drawn at the largest whole pixel
    /// scale that fits, and any leftover pixels widen the quiet zone.
    ///
    /// # Errors
    ///
    /// The errors of [`matrix`](Self::matrix), [`Error::SizeTooSmall`], [`Error::Logo`] and
    /// [`Error::Png`].
    #[cfg(feature = "png")]
    pub fn png(&self, data: impl AsRef<str>) -> Result<Vec<u8>> {
        let options = self.render_options();

        crate::png::render(&self.matrix(data)?, &options, self.logo.as_ref())
    }

    /// An SVG as a `data:image/svg+xml;base64,...` URI, ready for an `<img src>`.
    ///
    /// # Errors
    ///
    /// The errors of [`svg`](Self::svg).
    pub fn svg_data_uri(&self, data: impl AsRef<str>) -> Result<String> {
        Ok(format!(
            "data:image/svg+xml;base64,{}",
            base64::encode(self.svg(data)?.as_bytes())
        ))
    }

    /// A PNG as a `data:image/png;base64,...` URI.
    ///
    /// # Errors
    ///
    /// The errors of [`png`](Self::png).
    #[cfg(feature = "png")]
    pub fn png_data_uri(&self, data: impl AsRef<str>) -> Result<String> {
        Ok(format!("data:image/png;base64,{}", base64::encode(&self.png(data)?)))
    }

    fn effective_error_correction(&self) -> ErrorCorrection {
        #[cfg(feature = "png")]
        if self.logo.is_some() {
            return self.error_correction.unwrap_or(ErrorCorrection::High);
        }

        self.error_correction.unwrap_or_default()
    }

    const fn render_options(&self) -> RenderOptions {
        RenderOptions {
            size: self.size,
            margin: self.margin,
            foreground: self.foreground,
            background: self.background,
            style: self.style,
        }
    }
}

#[derive(Debug, Clone, Copy)]
pub(crate) struct RenderOptions {
    pub(crate) size: u32,
    pub(crate) margin: u32,
    pub(crate) foreground: Color,
    pub(crate) background: Color,
    pub(crate) style: Style,
}

/// The encoded modules of a QR code, before any rendering.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Matrix {
    width: usize,
    modules: Vec<bool>,
}

impl Matrix {
    /// Modules per side (21 for version 1 up to 177 for version 40).
    #[must_use]
    pub const fn width(&self) -> usize {
        self.width
    }

    /// Whether the module at column `x`, row `y` is dark. Out of range is light.
    #[must_use]
    pub fn is_dark(&self, x: usize, y: usize) -> bool {
        x < self.width && y < self.width && self.modules[y * self.width + x]
    }

    /// Whether the module belongs to one of the three corner finder patterns.
    pub(crate) const fn is_finder(&self, x: usize, y: usize) -> bool {
        let far = self.width.saturating_sub(7);

        (x < 7 && y < 7) || (x >= far && y < 7) || (x < 7 && y >= far)
    }
}
