---
title: Installation
weight: 3
---

Requires Rust 1.99 or newer. Install Rust using [rustup](https://rustup.rs/).

This crate is not published on crates.io. Use a local path dependency:

```toml
[dependencies]
spatie-laravel-markdown = { path = "../laravel-markdown-rust", features = ["views"] }
```

The package depends on `laravel-rust =0.1.0` with default features disabled. Enable application features on the application's own dependency. There is no service provider, global renderer or automatic store registration. Configure a named `markdown` store in your application if you want to keep rendered HTML separate from other cached values.

Omit `features = ["views"]` when the application does not use templates. This feature enables the framework's own MiniJinja engine, not a separate template environment.

Install the typed section explicitly:

```rust
use laravel::{Application, config::Env};
use spatie_markdown::MarkdownConfig;

let app = Application::configure()
    .replace_env(Env::default())
    .with_config(|config, env| {
        config.set(MarkdownConfig::from_env(env));
    })
    .create();
# assert!(app.config().get::<MarkdownConfig>().is_some());
```

`MarkdownConfig::from_env` reads:

- `MARKDOWN_HIGHLIGHT_CODE` and `MARKDOWN_ANCHORS`, both `true` by default.
- `MARKDOWN_ANCHOR_LINKS`, `MARKDOWN_GITHUB_FLAVORED`, `MARKDOWN_FRONT_MATTER` and `MARKDOWN_CODE_ANNOTATIONS`, all `false` by default.
- `MARKDOWN_THEME`, an optional bundled theme name. Without it, highlighting uses CSS classes.
- `MARKDOWN_CACHE_ENABLED`, `true` by default for `MarkdownConfig::render`.
- `MARKDOWN_CACHE_STORE`, an optional named native store. Without it, the application's default store is used.
- `MARKDOWN_CACHE_SECONDS`, `3600` by default. Zero bypasses caching.

Read the section through `laravel::config().section::<MarkdownConfig>()` or inject `laravel::config::Section<MarkdownConfig>` into a handler. Change its public fields in `with_config` after reading the environment. Invalid typed environment values participate in the framework's startup validation. The synchronous `MarkdownRenderer::to_html` never uses the config section or cache implicitly.

The native cache repository requires a finite TTL; there is no permanent-entry API. Choose an explicit lifetime rather than treating a large number as infinity. Disabling caching avoids resolving a repository at all.

The bundled Syntect grammars require no system regex library, Node installation or external process. Keep `Cargo.lock` committed. A dependency or grammar update can change rendered output; bump the package version before reusing a shared cache after such an update.
