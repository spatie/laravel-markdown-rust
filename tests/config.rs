//! Native typed config, environment, container and cache integration.

use std::time::Duration;

use laravel::{
    Application,
    config::{Env, cache::StoreConfig},
};
use spatie_markdown::{MarkdownConfig, MarkdownRenderer, service_provider};

fn application() -> Application {
    Application::configure()
        .for_testing(env!("CARGO_MANIFEST_DIR"))
        .with_envs([
            ("MARKDOWN_HIGHLIGHT_CODE", "false"),
            ("MARKDOWN_ANCHORS", "false"),
            ("MARKDOWN_GITHUB_FLAVORED", "true"),
            ("MARKDOWN_FRONT_MATTER", "true"),
            ("MARKDOWN_CACHE_STORE", "markdown"),
            ("MARKDOWN_CACHE_SECONDS", "7"),
        ])
        .with_providers(|providers| {
            providers.add(service_provider());
        })
        .with_config(|config, _| {
            config.cache.add_store("markdown", StoreConfig::Memory);
        })
        .with_services(|services| {
            services.instance(MarkdownRenderer::new().render_anchors_as_links(true));
        })
        .create()
}

#[tokio::test]
async fn provider_resolves_renderer_from_final_application_configuration() {
    let app = Application::configure()
        .for_testing(env!("CARGO_MANIFEST_DIR"))
        .with_envs([
            ("MARKDOWN_ANCHORS", "false"),
            ("MARKDOWN_GITHUB_FLAVORED", "true"),
        ])
        .with_providers(|providers| {
            providers.add(service_provider());
        })
        .with_config(|config, _| {
            let mut markdown = config.section::<MarkdownConfig>().clone();
            markdown.renderer = markdown.renderer.render_anchors(true);
            config.set(markdown);
        })
        .create();
    app.boot().await.unwrap();
    let renderer = app.resolve::<MarkdownRenderer>().await;
    assert_eq!(
        renderer.to_html("# ~~Title~~").unwrap(),
        "<h1 id=\"title\"><del>Title</del></h1>\n"
    );
}

#[laravel::test(app = application)]
async fn typed_env_config_uses_named_cache_and_framework_clock(app: Application) {
    let config = laravel::config().section::<MarkdownConfig>().clone();
    let source = "---\nfood: Pizza\n---\n# Title\n\n~~Foo~~\n\n```php\necho 'Hello';\n```";
    let expected = "<h1>Title</h1>\n<p><del>Foo</del></p>\n<pre><code class=\"language-php\" data-lang=\"php\">echo 'Hello';\n</code></pre>\n";
    let key = config.renderer.cache_key(source);
    let cache = laravel::cache::store("markdown").unwrap();
    assert_eq!(config.render(source).await.unwrap(), expected);
    assert_eq!(
        cache.get::<String>(&key).await.unwrap().as_deref(),
        Some(expected)
    );
    assert!(laravel::cache::get::<String>(&key).await.unwrap().is_none());
    cache
        .put(&key, "cached hit", Duration::from_secs(7))
        .await
        .unwrap();
    assert_eq!(config.render(source).await.unwrap(), "cached hit");
    app.travel(Duration::from_secs(8));
    assert_eq!(config.render(source).await.unwrap(), expected);
}

#[laravel::test(app = application)]
async fn application_can_replace_renderer_through_native_container(app: Application) {
    let renderer = app.resolve::<MarkdownRenderer>().await;
    assert!(
        renderer
            .to_html("# Custom")
            .unwrap()
            .contains("href=\"#custom\"")
    );
    let mut config = laravel::config().section::<MarkdownConfig>().clone();
    config.renderer = (*renderer).clone();
    config.cache_enabled = false;
    assert!(
        config
            .render("# Custom")
            .await
            .unwrap()
            .contains("href=\"#custom\"")
    );
    assert!(
        laravel::cache::store("markdown")
            .unwrap()
            .get::<String>(&config.renderer.cache_key("# Custom"))
            .await
            .unwrap()
            .is_none()
    );
}

#[test]
fn invalid_env_values_are_recorded_by_framework_validation() {
    let env = Env::from_iter([
        ("MARKDOWN_CACHE_SECONDS", "not a duration"),
        ("MARKDOWN_HIGHLIGHT_CODE", "not a bool"),
    ]);
    let _config = MarkdownConfig::from_env(&env);
    let message = env.validate().unwrap_err().to_string();
    assert!(message.contains("MARKDOWN_CACHE_SECONDS"), "{message}");
    assert!(message.contains("MARKDOWN_HIGHLIGHT_CODE"), "{message}");
}

#[laravel::test(app = application)]
async fn failed_rendering_never_writes_to_native_cache(_app: Application) {
    let config = laravel::config().section::<MarkdownConfig>().clone();
    let source = "---\nfood: [invalid\n---\n# Title";
    assert!(matches!(
        config.render(source).await,
        Err(spatie_markdown::Error::FrontMatter(_))
    ));
    let cache = laravel::cache::store("markdown").unwrap();
    assert!(
        cache
            .get::<String>(&config.renderer.cache_key(source))
            .await
            .unwrap()
            .is_none()
    );
}
