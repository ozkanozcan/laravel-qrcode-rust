//! QR codes for [Laravel Rust](https://laravel.com/rust), the counterpart of the PHP package
//! `simplesoftwareio/simple-qrcode`.
//!
//! The crate has two layers:
//!
//! - The **core** ([`QrCode`], [`payload`], [`Error`]) does not depend on any framework and
//!   compiles with `--no-default-features`. It renders SVG, and PNG with the `png` feature.
//! - The **`laravel` feature** (on by default) adds [`integration`]: the [`QrCodeConfig`] section
//!   (`QRCODE_*` variables), the [`QrCodeServiceProvider`], [`QrCodeFactory`] and response
//!   helpers. The `minijinja` feature adds `qrcode(..)` and `qrcode_uri(..)` to the framework's
//!   views.
//!
//! ```
//! use laravel_qrcode::{QrCode, payload};
//!
//! let svg = QrCode::new().size(200).svg(payload::wifi("Office", "s3cret")).unwrap();
//! assert!(svg.starts_with("<?xml"));
//! ```
//!
//! Encoding is done by the [`qrcode`](https://crates.io/crates/qrcode) crate. This crate only
//! draws the modules, so there is no image-processing dependency tree.

mod base64;
mod error;
mod options;
pub mod payload;
#[cfg(feature = "png")]
mod png;
mod qr;
mod svg;

#[cfg(feature = "laravel")]
pub mod integration;

pub use error::{Error, Result};
pub use options::{Color, Encoding, ErrorCorrection, Style};
#[cfg(feature = "png")]
pub use qr::MAX_LOGO_RATIO;
pub use qr::{Matrix, QrCode};

#[cfg(feature = "laravel")]
pub use integration::{QrCodeConfig, QrCodeFactory, QrCodeServiceProvider};
