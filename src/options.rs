use std::fmt;
use std::str::FromStr;

use crate::error::{Error, Result};

/// An RGBA color. Colors parse from `#rgb`, `#rrggbb` and `#rrggbbaa`.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub struct Color {
    /// Red.
    pub r: u8,
    /// Green.
    pub g: u8,
    /// Blue.
    pub b: u8,
    /// Alpha, `255` is opaque.
    pub a: u8,
}

impl Color {
    /// Opaque black, the default foreground.
    pub const BLACK: Self = Self::rgb(0, 0, 0);
    /// Opaque white, the default background.
    pub const WHITE: Self = Self::rgb(255, 255, 255);
    /// Fully transparent, for a code without background.
    pub const TRANSPARENT: Self = Self::rgba(255, 255, 255, 0);

    /// An opaque color.
    #[must_use]
    pub const fn rgb(r: u8, g: u8, b: u8) -> Self {
        Self { r, g, b, a: 255 }
    }

    /// A color with alpha.
    #[must_use]
    pub const fn rgba(r: u8, g: u8, b: u8, a: u8) -> Self {
        Self { r, g, b, a }
    }

    /// Parses `#rgb`, `#rrggbb` or `#rrggbbaa` (the `#` is optional).
    ///
    /// # Errors
    ///
    /// [`Error::InvalidColor`] when the string is not a hex color.
    pub fn from_hex(value: &str) -> Result<Self> {
        let invalid = || Error::InvalidColor(value.to_owned());
        let digits = value.trim().trim_start_matches('#');

        if !digits.bytes().all(|byte| byte.is_ascii_hexdigit()) {
            return Err(invalid());
        }

        let pair = |index: usize| u8::from_str_radix(&digits[index * 2..index * 2 + 2], 16).map_err(|_| invalid());
        let single = |index: usize| {
            u8::from_str_radix(&digits[index..=index], 16)
                .map(|digit| digit * 17)
                .map_err(|_| invalid())
        };

        match digits.len() {
            3 => Ok(Self::rgb(single(0)?, single(1)?, single(2)?)),
            6 => Ok(Self::rgb(pair(0)?, pair(1)?, pair(2)?)),
            8 => Ok(Self::rgba(pair(0)?, pair(1)?, pair(2)?, pair(3)?)),
            _ => Err(invalid()),
        }
    }

    pub(crate) const fn is_opaque(self) -> bool {
        self.a == 255
    }

    pub(crate) const fn is_transparent(self) -> bool {
        self.a == 0
    }

    pub(crate) fn rgb_hex(self) -> String {
        format!("#{:02x}{:02x}{:02x}", self.r, self.g, self.b)
    }
}

impl fmt::Display for Color {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        if self.is_opaque() {
            write!(f, "#{:02x}{:02x}{:02x}", self.r, self.g, self.b)
        } else {
            write!(f, "#{:02x}{:02x}{:02x}{:02x}", self.r, self.g, self.b, self.a)
        }
    }
}

impl FromStr for Color {
    type Err = Error;

    fn from_str(value: &str) -> Result<Self> {
        Self::from_hex(value)
    }
}

/// How much damage a code survives, the `errorCorrection` option of the PHP package.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, Default)]
pub enum ErrorCorrection {
    /// About 7% of the code can be lost.
    Low,
    /// About 15%.
    #[default]
    Medium,
    /// About 25%.
    Quartile,
    /// About 30%. Used automatically when a logo is merged.
    High,
}

impl ErrorCorrection {
    pub(crate) const fn level(self) -> qrcode::EcLevel {
        match self {
            Self::Low => qrcode::EcLevel::L,
            Self::Medium => qrcode::EcLevel::M,
            Self::Quartile => qrcode::EcLevel::Q,
            Self::High => qrcode::EcLevel::H,
        }
    }

    /// The one-letter name, `L`, `M`, `Q` or `H`.
    #[must_use]
    pub const fn as_str(self) -> &'static str {
        match self {
            Self::Low => "L",
            Self::Medium => "M",
            Self::Quartile => "Q",
            Self::High => "H",
        }
    }
}

impl fmt::Display for ErrorCorrection {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str(self.as_str())
    }
}

impl FromStr for ErrorCorrection {
    type Err = Error;

    fn from_str(value: &str) -> Result<Self> {
        match value.trim().to_ascii_lowercase().as_str() {
            "l" | "low" => Ok(Self::Low),
            "m" | "medium" => Ok(Self::Medium),
            "q" | "quartile" => Ok(Self::Quartile),
            "h" | "high" => Ok(Self::High),
            _ => Err(invalid("error correction level", value)),
        }
    }
}

/// The shape of the modules, the `style` option of the PHP package.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, Default)]
pub enum Style {
    /// Square modules.
    #[default]
    Square,
    /// Round modules. The three corner finder patterns stay square so scanners still find them.
    Dot,
}

impl fmt::Display for Style {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str(match self {
            Self::Square => "square",
            Self::Dot => "dot",
        })
    }
}

impl FromStr for Style {
    type Err = Error;

    fn from_str(value: &str) -> Result<Self> {
        match value.trim().to_ascii_lowercase().as_str() {
            "square" => Ok(Self::Square),
            "dot" => Ok(Self::Dot),
            _ => Err(invalid("style", value)),
        }
    }
}

/// How text turns into bytes before encoding, the `encoding` option of the PHP package.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, Default)]
pub enum Encoding {
    /// UTF-8, the default.
    #[default]
    Utf8,
    /// ISO-8859-1 (Latin-1): one byte per character up to `U+00FF`.
    Iso8859_1,
    /// 7-bit ASCII.
    Ascii,
}

impl Encoding {
    pub(crate) fn encode(self, text: &str) -> Result<Vec<u8>> {
        let limit = match self {
            Self::Utf8 => return Ok(text.as_bytes().to_vec()),
            Self::Iso8859_1 => 0xFF,
            Self::Ascii => 0x7F,
        };

        text.chars()
            .map(|character| {
                u8::try_from(u32::from(character))
                    .ok()
                    .filter(|byte| u32::from(*byte) <= limit)
                    .ok_or(Error::UnsupportedCharacter(character))
            })
            .collect()
    }
}

impl fmt::Display for Encoding {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str(match self {
            Self::Utf8 => "UTF-8",
            Self::Iso8859_1 => "ISO-8859-1",
            Self::Ascii => "ASCII",
        })
    }
}

impl FromStr for Encoding {
    type Err = Error;

    fn from_str(value: &str) -> Result<Self> {
        match value.trim().to_ascii_lowercase().replace('_', "-").as_str() {
            "utf-8" | "utf8" => Ok(Self::Utf8),
            "iso-8859-1" | "latin1" | "latin-1" => Ok(Self::Iso8859_1),
            "ascii" | "us-ascii" => Ok(Self::Ascii),
            _ => Err(invalid("encoding", value)),
        }
    }
}

fn invalid(option: &'static str, value: &str) -> Error {
    Error::InvalidOption {
        option,
        value: value.to_owned(),
    }
}
