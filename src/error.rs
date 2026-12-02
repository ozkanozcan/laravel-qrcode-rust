use thiserror::Error;

/// Everything that can go wrong while building or rendering a QR code.
#[derive(Debug, Error)]
#[non_exhaustive]
pub enum Error {
    /// The data does not fit the chosen version and error correction level, or cannot be encoded.
    #[error("could not encode the QR code: {0}")]
    Encode(#[from] qrcode::types::QrError),

    /// The requested version is outside `1..=40`.
    #[error("QR code version [{0}] is invalid, use 1 to 40")]
    InvalidVersion(u8),

    /// A color string was not `#rgb`, `#rrggbb` or `#rrggbbaa`.
    #[error("invalid color [{0}], use #rgb, #rrggbb or #rrggbbaa")]
    InvalidColor(String),

    /// An option value (error correction level, style, encoding) was not recognised.
    #[error("unknown {option} [{value}]")]
    InvalidOption {
        /// The option name, such as `error correction level`.
        option: &'static str,
        /// The rejected value.
        value: String,
    },

    /// The text contains a character the chosen encoding cannot represent.
    #[error("the character [{0}] cannot be represented in the chosen encoding")]
    UnsupportedCharacter(char),

    /// The requested image is smaller than one pixel per module.
    #[error("size [{size}] is too small, at least [{minimum}] pixels are needed for this code and margin")]
    SizeTooSmall {
        /// The requested size in pixels.
        size: u32,
        /// The smallest size that gives every module one pixel.
        minimum: u32,
    },

    /// The logo could not be read or merged.
    #[error("invalid logo: {0}")]
    Logo(String),

    /// The PNG encoder failed.
    #[error("could not write the PNG: {0}")]
    Png(String),
}

/// A specialised `Result` for this crate.
pub type Result<T, E = Error> = std::result::Result<T, E>;
