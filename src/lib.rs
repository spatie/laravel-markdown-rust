#![doc = include_str!("../README.md")]

mod annotations;
mod cache;
mod config;
mod document;
mod extensions;
mod highlighting;
mod provider;
mod renderer;
#[cfg(feature = "views")]
pub mod views;

pub use config::MarkdownConfig;
pub use document::{RenderedContent, Value as FrontMatterValue};
pub use extensions::Extension;
pub use highlighting::{HighlightTheme, Palette};
pub use provider::service_provider;
pub use pulldown_cmark::{self, Options};
pub use renderer::MarkdownRenderer;

/// How source HTML is handled. Code is always escaped.
#[derive(Debug, Default, Clone, Copy, PartialEq, Eq)]
pub enum RawHtml {
    /// Escape source HTML and sanitize generated HTML, including unsafe URLs.
    #[default]
    Escape,
    /// Pass source HTML and URLs through. Use only for trusted editorial content.
    Allow,
}

/// Rendering or framework cache failure.
#[derive(Debug, thiserror::Error)]
pub enum Error {
    /// The bundled syntax could not be loaded.
    #[error("Bundled Bash syntax failed: {0}")]
    Grammar(#[source] &'static syntect::parsing::ParseSyntaxError),
    /// Code could not be highlighted.
    #[error("Code highlighting failed: {0}")]
    Highlight(#[from] syntect::Error),
    /// The named theme does not exist.
    #[error("Unknown highlighting theme: {0}")]
    Theme(String),
    /// A caller-supplied `TextMate` theme could not be parsed.
    #[error("Invalid custom highlighting theme: {0}")]
    CustomTheme(#[from] syntect::LoadingError),
    /// A line annotation is not a positive line number or ascending range.
    #[error("Invalid code line annotation: {0}")]
    CodeAnnotation(String),
    /// Front matter is not valid YAML.
    #[error("Invalid Markdown front matter: {0}")]
    FrontMatter(#[from] serde_yaml_ng::Error),
    /// An extension failed, retaining its concrete error for inspection.
    #[error("Markdown extension failed: {0}")]
    Extension(#[source] Box<dyn std::error::Error + Send + Sync>),
    /// The framework cache could not read or write a value.
    #[error("Markdown cache failed: {0}")]
    Cache(laravel::Error),
}

// Laravel's error is not a std::error::Error, so thiserror cannot derive this conversion.
impl From<laravel::Error> for Error {
    fn from(error: laravel::Error) -> Self {
        Self::Cache(error)
    }
}

#[cfg(doctest)]
mod guide {
    include!(concat!(env!("OUT_DIR"), "/documentation.rs"));
}
