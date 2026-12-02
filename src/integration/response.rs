use ::laravel::http::{IntoResponse, Response};

use crate::error::Result;
use crate::qr::QrCode;

impl QrCode {
    /// Renders an SVG and wraps it in an `image/svg+xml` response, for a handler to return.
    ///
    /// ```ignore
    /// async fn qr(factory: Inject<QrCodeFactory>) -> laravel::Result<Response> {
    ///     Ok(factory.make().svg_response("https://laravel.com/rust")?)
    /// }
    /// ```
    ///
    /// # Errors
    ///
    /// The errors of [`QrCode::svg`].
    pub fn svg_response(&self, data: impl AsRef<str>) -> Result<Response> {
        Ok(self.svg(data)?.with_header("content-type", "image/svg+xml"))
    }

    /// Renders a PNG and wraps it in an `image/png` response.
    ///
    /// # Errors
    ///
    /// The errors of [`QrCode::png`].
    #[cfg(feature = "png")]
    pub fn png_response(&self, data: impl AsRef<str>) -> Result<Response> {
        Ok(self.png(data)?.with_header("content-type", "image/png"))
    }
}
