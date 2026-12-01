//! Native template helpers, Markdown engine and component rendering.

#![cfg(feature = "views")]

use laravel::{
    Application,
    view::{Attributes, data, view},
};
use spatie_markdown::{
    MarkdownConfig, MarkdownRenderer,
    views::{self, MarkdownEngine},
};

fn application() -> Application {
    Application::configure()
        .for_testing(env!("CARGO_MANIFEST_DIR"))
        .with_views(|views, _| {
            views::register(views, MarkdownRenderer::new().github_flavored(true));
            views.namespace("fixtures", laravel::embed!("tests/fixtures/views"));
            views.engine("md", MarkdownEngine(MarkdownRenderer::new()));
        })
        .create()
}

#[tokio::test]
async fn template_errors_retain_the_markdown_failure() {
    let app = Application::configure()
        .for_testing(env!("CARGO_MANIFEST_DIR"))
        .with_views(|views, _| {
            views::register(
                views,
                MarkdownRenderer::new().highlight_theme(spatie_markdown::HighlightTheme::Single(
                    "missing-theme".into(),
                )),
            );
            views.namespace("fixtures", laravel::embed!("tests/fixtures/views"));
        })
        .create();
    app.boot().await.unwrap();
    app.scope(async || {
        let error = view(
            "fixtures::render",
            data! { source => "```rust\nfn main() {}\n```" },
        )
        .render()
        .unwrap_err();
        assert!(error.chain().any(|source| matches!(
            source.downcast_ref::<spatie_markdown::Error>(),
            Some(spatie_markdown::Error::Theme(name)) if name == "missing-theme"
        )));
    })
    .await;
}

#[laravel::test(app = application)]
fn native_views_render_function_filter_and_block_without_double_escaping(_app: Application) {
    let html = view(
        "fixtures::render",
        data! { source => "~~Foo~~ <script>bad</script>" },
    )
    .render()
    .unwrap()
    .into_string();
    assert_eq!(
        html.matches("<p><del>Foo</del> &lt;script&gt;bad&lt;/script&gt;</p>")
            .count(),
        3,
        "{html}"
    );
    assert!(!html.contains("<script>"));
    assert_eq!(
        view("fixtures::page", ()).render().unwrap().into_string(),
        "<h1 id=\"markdown-view\">Markdown view</h1>\n"
    );
    assert!(
        view("fixtures::page", ())
            .fragment("missing")
            .render()
            .is_err()
    );
}

#[laravel::test(app = application)]
async fn component_uses_native_attributes_cache_and_per_instance_options(_app: Application) {
    let mut attributes = Attributes::new();
    attributes.insert("class", "prose").unwrap();
    attributes.insert("data-title", "\"<Title>").unwrap();
    let config = MarkdownConfig::default();
    let markup = views::component("# Title", &config, attributes)
        .await
        .unwrap();
    let html = view("fixtures::component", ())
        .with_html("content", markup)
        .render()
        .unwrap()
        .into_string();
    assert!(html.contains("<div class=\"prose\" data-title=\"&quot;&lt;Title&gt;\"><h1 id=\"title\">Title</h1>\n</div>"), "{html}");
    assert_eq!(
        laravel::cache::get::<String>(&config.renderer.cache_key("# Title"))
            .await
            .unwrap()
            .as_deref(),
        Some("<h1 id=\"title\">Title</h1>\n")
    );
    let variant = MarkdownConfig {
        renderer: config
            .renderer
            .clone()
            .render_anchors(false)
            .highlight_code(false),
        ..config.clone()
    };
    assert_eq!(
        views::component(
            "# Title\n\n```php\necho 'Hello';\n```",
            &variant,
            Attributes::new()
        )
        .await
        .unwrap()
        .into_string(),
        "<div><h1>Title</h1>\n<pre><code class=\"language-php\" data-lang=\"php\">echo 'Hello';\n</code></pre>\n</div>"
    );
    assert!(
        config
            .renderer
            .to_html("# Title")
            .unwrap()
            .contains("id=\"title\"")
    );
}
