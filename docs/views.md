---
title: Views and components
weight: 6
---

- Enable the `views` Cargo feature.
- Integration uses the framework's own `ViewConfig`, MiniJinja engine, `Attributes` and `Html` types.

## Template function and filter

Register a configured renderer explicitly:

```rust
# #[cfg(feature = "views")]
# {
use laravel::Application;
use spatie_markdown::{MarkdownRenderer, views};

let app = Application::configure()
#   .for_testing(env!("CARGO_MANIFEST_DIR"))
    .with_views(|config, _| {
        views::register(config, MarkdownRenderer::new().github_flavored(true));
    })
    .create();
# let _ = app;
# }
```

Templates can use an argument, a filter, or a block:

```jinja
{{ markdown(source) }}
{{ source | markdown }}
{% filter markdown %}
# My title

This is a [link to our website](https://spatie.be).
{% endfilter %}
```

- The function and filter return safe template values, so generated tags are not escaped again.
- The renderer still escapes untrusted source HTML by default.
- These synchronous helpers do not call the async cache. Prepare a component before rendering the view when you need caching.

## Cached wrapper component

```rust
# #[cfg(feature = "views")]
# #[tokio::main]
# async fn main() -> laravel::Result<()> {
use laravel::{Application, view::Attributes};
use spatie_markdown::{MarkdownConfig, views};

let app = Application::configure()
#   .for_testing(env!("CARGO_MANIFEST_DIR"))
    .create();
# app.boot().await?;
app.scope(async || -> laravel::Result<()> {
    let mut attributes = Attributes::new();
    attributes.insert("class", "prose")?;
    attributes.insert("data-title", "Title & more")?;

    let config = MarkdownConfig::default();
    let markup = views::component("# My title", &config, attributes).await?;
    assert!(markup.into_string().contains("<div class=\"prose\" data-title=\"Title &amp; more\">"));
    Ok(())
}).await?;
# Ok(())
# }
# #[cfg(not(feature = "views"))]
# fn main() {}
```

- Pass the result into a view with `view("post", ()).with_html("content", markup)`, then print `{{ content }}`.
- The component uses the config's cache store, TTL and renderer. Disabling caching or setting zero TTL bypasses store resolution.
- The wrapper uses native attribute-name validation and value escaping. `Html` attributes and event-handler attributes are trusted application markup; never copy arbitrary user-supplied attribute names into them.
- Clone `MarkdownConfig` and replace its renderer for per-component options. Highlighting, theme, anchors, parser options and extensions all affect the cache key.

## Markdown view files

- Register `views.engine("md", views::MarkdownEngine(renderer))` in `with_views` to render `.md` views, including embedded namespaces.
- The engine reads through `Template::source`, not filesystem paths.
- Markdown files do not interpolate template expressions or support template blocks. A request for a block returns an error.
- The engine renders synchronously without caching.
