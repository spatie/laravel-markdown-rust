use std::time::Duration;

use laravel::config::Env;

use crate::{Error, HighlightTheme, MarkdownRenderer};

/// A typed application config section installed by [`crate::service_provider`].
/// The application owns cache stores and may replace the renderer or add extensions.
#[derive(Debug, Clone)]
pub struct MarkdownConfig {
    /// Default renderer; clone it for a per-component override.
    pub renderer: MarkdownRenderer,
    /// Enable the native repository for `render`. No implicit store is registered.
    pub cache_enabled: bool,
    /// Named store, or the application's default when absent.
    pub cache_store: Option<String>,
    /// Explicit finite TTL required by the native framework repository.
    pub cache_duration: Duration,
}

impl Default for MarkdownConfig {
    fn default() -> Self {
        Self {
            renderer: MarkdownRenderer::new(),
            cache_enabled: true,
            cache_store: None,
            cache_duration: Duration::from_secs(3600),
        }
    }
}

impl MarkdownConfig {
    /// Read `MARKDOWN_HIGHLIGHT_CODE`, `MARKDOWN_THEME`, `MARKDOWN_ANCHORS`,
    /// `MARKDOWN_CODE_ANNOTATIONS`, `MARKDOWN_ANCHOR_LINKS`, `MARKDOWN_GITHUB_FLAVORED`, `MARKDOWN_FRONT_MATTER`,
    /// `MARKDOWN_CACHE_ENABLED`, `MARKDOWN_CACHE_STORE`, and `MARKDOWN_CACHE_SECONDS`.
    /// Invalid values are recorded by `Env` for the framework's startup validation.
    #[must_use]
    pub fn from_env(env: &Env) -> Self {
        let defaults = Self::default();
        Self {
            renderer: defaults
                .renderer
                .highlight_code(env.get("MARKDOWN_HIGHLIGHT_CODE").unwrap_or(true))
                .code_annotations(env.get("MARKDOWN_CODE_ANNOTATIONS").unwrap_or(false))
                .render_anchors(env.get("MARKDOWN_ANCHORS").unwrap_or(true))
                .render_anchors_as_links(env.get("MARKDOWN_ANCHOR_LINKS").unwrap_or(false))
                .github_flavored(env.get("MARKDOWN_GITHUB_FLAVORED").unwrap_or(false))
                .front_matter(env.get("MARKDOWN_FRONT_MATTER").unwrap_or(false))
                .highlight_theme(
                    env.get::<String>("MARKDOWN_THEME")
                        .map_or(HighlightTheme::Classes, |name| {
                            HighlightTheme::Single(name.into())
                        }),
                ),
            cache_enabled: env
                .get("MARKDOWN_CACHE_ENABLED")
                .unwrap_or(defaults.cache_enabled),
            cache_store: env.get("MARKDOWN_CACHE_STORE"),
            cache_duration: env
                .get("MARKDOWN_CACHE_SECONDS")
                .map_or(defaults.cache_duration, Duration::from_secs),
        }
    }

    /// Render with the configured cache policy, in a handler or application scope.
    ///
    /// # Errors
    /// Returns rendering errors, invalid store names, and native cache failures.
    ///
    /// # Panics
    /// Enabled caching with a nonzero TTL requires a handler or `Application::scope`.
    pub async fn render(&self, markdown: &str) -> Result<String, Error> {
        if !self.cache_enabled || self.cache_duration.is_zero() {
            return self.renderer.to_html(markdown);
        }
        let cache = match &self.cache_store {
            Some(name) => laravel::cache::store(name)?,
            None => laravel::cache::manager().default_store()?,
        };
        self.renderer
            .to_html_cached(markdown, &cache, self.cache_duration)
            .await
    }
}
