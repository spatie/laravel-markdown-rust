//! Explicit integration with native views; no global renderer or cache is installed.

use laravel::view::{Attributes, Engine, Html, Template, TemplateError, ViewConfig, minijinja};

use crate::{Error, MarkdownConfig, MarkdownRenderer};

/// A native view engine for `.md` files. Markdown is data, never a template program.
/// Use a view filter or pre-rendered component to interpolate application values.
#[derive(Debug, Clone)]
pub struct MarkdownEngine(pub MarkdownRenderer);

impl Engine for MarkdownEngine {
    fn render(&self, template: &Template<'_>) -> laravel::Result<Html> {
        if template.block().is_some() {
            return Err(laravel::abort_with(
                500,
                "Markdown views do not define template blocks",
            ));
        }
        let source = template.source()?;
        self.0.to_html(&source).map(Html::raw).map_err(|error| {
            TemplateError::new(error.to_string(), template.path())
                .contents(source)
                .caused_by(error)
                .into()
        })
    }
}

/// Register the `markdown` filter/function in the framework's own `MiniJinja` environment.
///
/// Use `{{ source | markdown }}` or `{% filter markdown %}...{% endfilter %}`.
/// This synchronous template integration is uncached; use [`component`] for native caching.
pub fn register(views: &mut ViewConfig, renderer: MarkdownRenderer) {
    views.minijinja(move |environment| {
        let renderer = renderer.clone();
        let render = move |source: String| {
            renderer
                .to_html(&source)
                .map(minijinja::Value::from_safe_string)
                .map_err(|error| {
                    minijinja::Error::new(minijinja::ErrorKind::InvalidOperation, error.to_string())
                        .with_source(error)
                })
        };
        environment.add_filter("markdown", render.clone());
        environment.add_function("markdown", render);
    });
}

/// Render a wrapper component using the config's renderer and cache policy.
/// Clone the config and adjust its renderer for per-component options. Attributes use
/// the framework's validation and escaping; the returned `Html` is inserted with `with_html`.
///
/// # Errors
/// Returns Markdown and native cache failures.
pub async fn component(
    markdown: &str,
    config: &MarkdownConfig,
    attributes: Attributes,
) -> Result<Html, Error> {
    let html = config.render(markdown).await?;
    Ok(Html::raw(format!(
        "<div{separator}{attributes}>{html}</div>",
        separator = if attributes.is_empty() { "" } else { " " }
    )))
}
