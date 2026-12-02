use ::laravel::config::{Config, Env};
use ::laravel::container::Registrar;
use ::laravel::foundation::ServiceProvider;

use crate::integration::config::QrCodeConfig;
use crate::qr::QrCode;

/// Hands out [`QrCode`] builders that start from the `qrcode` config section.
///
/// Resolve it with `Inject<QrCodeFactory>` or `laravel::resolve::<QrCodeFactory>().await?`.
#[derive(Debug, Clone)]
pub struct QrCodeFactory {
    defaults: QrCode,
}

impl QrCodeFactory {
    /// A factory whose builders start from `defaults`.
    #[must_use]
    pub const fn new(defaults: QrCode) -> Self {
        Self { defaults }
    }

    /// A new builder with the configured defaults.
    #[must_use]
    pub fn make(&self) -> QrCode {
        self.defaults.clone()
    }
}

/// Registers the `qrcode` config section, the [`QrCodeFactory`] singleton and, with the
/// `minijinja` feature, the `qrcode(..)` and `qrcode_uri(..)` view functions.
///
/// ```ignore
/// Application::configure().with_providers(|providers| {
///     providers.add(laravel_qrcode::QrCodeServiceProvider);
/// })
/// ```
#[derive(Debug, Clone, Copy, Default)]
pub struct QrCodeServiceProvider;

impl ServiceProvider for QrCodeServiceProvider {
    fn config(&self, config: &mut Config, env: &Env) {
        config.discover(env!("CARGO_CRATE_NAME"), env);
    }

    fn register(&self, app: &mut Registrar) {
        #[cfg(feature = "minijinja")]
        {
            let defaults = app.config().section::<QrCodeConfig>().builder();

            app.views()
                .minijinja(move |environment| crate::integration::view::install(environment, &defaults));
        }

        app.singleton(async |app| {
            let settings = app.config().section::<QrCodeConfig>();

            Ok(QrCodeFactory::new(settings.builder()))
        });
    }
}
