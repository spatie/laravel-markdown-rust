//! Integration with the published framework and its real application-scoped cache.

use std::time::Duration;

use laravel::{Application, config::cache::StoreConfig};
use spatie_markdown::{Error, MarkdownRenderer, RawHtml};

#[tokio::test]
async fn caches_in_named_store_hits_expires_and_invalidates() -> laravel::Result<()> {
    let app = Application::configure()
        .for_testing(env!("CARGO_MANIFEST_DIR"))
        .with_config(|config, _| {
            config.cache.add_store("markdown", StoreConfig::Memory);
        })
        .create();
    app.boot().await?;
    app.scope(async || -> laravel::Result<()> {
        let cache = laravel::cache::store("markdown")?;
        let renderer = MarkdownRenderer::new();
        let key = renderer.cache_key("# Cached");
        let ttl = Duration::from_secs(60);
        let expected = "<h1 id=\"cached\">Cached</h1>\n";

        assert_eq!(
            renderer.to_html_cached("# Cached", &cache, ttl).await?,
            expected
        );
        assert_eq!(cache.get::<String>(&key).await?.as_deref(), Some(expected));
        assert_eq!(laravel::cache::get::<String>(&key).await?, None);

        cache.put(&key, "cached sentinel", ttl).await?;
        assert_eq!(
            renderer.to_html_cached("# Cached", &cache, ttl).await?,
            "cached sentinel"
        );
        app.travel(Duration::from_secs(61));
        assert_eq!(
            renderer.to_html_cached("# Cached", &cache, ttl).await?,
            expected
        );
        cache.forget(&key).await?;
        assert_eq!(cache.get::<String>(&key).await?, None);
        assert_eq!(
            renderer.to_html_cached("# Cached", &cache, ttl).await?,
            expected
        );
        Ok(())
    })
    .await
}

#[tokio::test]
async fn isolates_render_options_bypasses_zero_ttl_and_reports_corrupt_cache() -> laravel::Result<()>
{
    let app = Application::configure()
        .for_testing(env!("CARGO_MANIFEST_DIR"))
        .create();
    app.boot().await?;
    app.scope(async || -> laravel::Result<()> {
        let cache = laravel::cache::store("memory")?;
        let renderer = MarkdownRenderer::new();
        let text = "# Title\n\n```bash\nalias x='ok'\n```\n\n<b>raw</b>\n\n~~deleted~~";
        let variants = [
            renderer.clone(),
            renderer.clone().highlight_code(false),
            renderer.clone().render_anchors(false),
            renderer.clone().render_anchors_as_links(true),
            renderer.clone().github_flavored(true),
            renderer.clone().raw_html(RawHtml::Allow),
        ];
        let mut keys = std::collections::HashSet::new();
        for variant in variants {
            assert!(keys.insert(variant.cache_key(text)));
            assert_eq!(
                variant
                    .to_html_cached(text, &cache, Duration::from_secs(60))
                    .await?,
                variant.to_html(text)?
            );
        }
        assert_ne!(renderer.cache_key(text), renderer.cache_key("different"));
        let key = renderer.cache_key(text);
        cache.put(&key, 42, Duration::from_secs(60)).await?;
        assert!(matches!(
            renderer
                .to_html_cached(text, &cache, Duration::from_secs(60))
                .await,
            Err(Error::Cache(_))
        ));
        assert_eq!(
            renderer
                .to_html_cached(text, &cache, Duration::ZERO)
                .await?,
            renderer.to_html(text)?
        );
        assert_eq!(cache.get::<i32>(&key).await?, Some(42));
        Ok(())
    })
    .await
}
