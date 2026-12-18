use laravel::foundation::ServiceProvider;
use spatie_package_tools::Package;

use crate::MarkdownConfig;

/// Register environment configuration and a renderer using the final application settings.
///
/// Applications can override the configuration or renderer in their own configuration
/// and service hooks. Cache stores and view integration remain opt-in.
#[must_use]
pub fn service_provider() -> impl ServiceProvider {
    Package::<MarkdownConfig>::new("markdown")
        .config(|config, env| {
            config.set(MarkdownConfig::from_env(env));
        })
        .register(|app| {
            app.singleton(|app| async move {
                Ok(app.config().section::<MarkdownConfig>().renderer.clone())
            });
        })
}
