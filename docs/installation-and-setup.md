---
title: Installation
weight: 3
---

- Requires Rust 1.99 or newer. Install Rust using [rustup](https://rustup.rs/).
- This crate is not published on crates.io. Use a Git dependency and commit `Cargo.lock`:

```toml
[dependencies]
spatie-laravel-markdown = { git = "https://github.com/spatie/laravel-markdown-rust", features = ["views"] }
```

- The package uses `laravel-rust =0.1.0` with default features disabled and a pinned public revision of `spatie-laravel-package-tools`.
- Enable application features on the application's own Laravel dependency.
- Omit `features = ["views"]` when the application does not use templates. This feature enables the framework's own MiniJinja engine.

## Register the package

Add the service provider to install `MarkdownConfig` from the environment and bind `MarkdownRenderer` using the final application configuration:

```rust
use laravel::{Application, config::Env};
use spatie_markdown::{MarkdownConfig, service_provider};

let app = Application::configure()
    .replace_env(Env::default())
    .with_providers(|providers| {
        providers.add(service_provider());
    })
    .create();
# assert!(app.config().get::<MarkdownConfig>().is_some());
```

- Application `with_config` hooks run after package defaults, so they can replace the typed section or adjust its renderer.
- Application `with_services` hooks can replace the renderer binding. This does not change `MarkdownConfig::renderer`; use the same configured renderer for both when desired.
- No global renderer, cache store or template helper is installed. Configure a named `markdown` cache store if rendered HTML needs separate storage.
- Manual `config.set(MarkdownConfig::from_env(env))` remains supported when you do not use the provider.

## Environment settings

`MarkdownConfig::from_env` reads:

- `MARKDOWN_HIGHLIGHT_CODE` and `MARKDOWN_ANCHORS`, both `true` by default.
- `MARKDOWN_ANCHOR_LINKS`, `MARKDOWN_GITHUB_FLAVORED`, `MARKDOWN_FRONT_MATTER` and `MARKDOWN_CODE_ANNOTATIONS`, all `false` by default.
- `MARKDOWN_THEME`, an optional bundled theme name. Without it, highlighting uses CSS classes.
- `MARKDOWN_CACHE_ENABLED`, `true` by default for `MarkdownConfig::render`.
- `MARKDOWN_CACHE_STORE`, an optional named native store. Without it, the application's default store is used.
- `MARKDOWN_CACHE_SECONDS`, `3600` by default. Zero bypasses caching.

- Read the section through `laravel::config().section::<MarkdownConfig>()` or inject `laravel::config::Section<MarkdownConfig>` into a handler.
- Invalid typed environment values participate in the framework's startup validation.
- `MarkdownRenderer::to_html` never uses configuration or caching implicitly.
- Cache repositories require a finite TTL. Disabling caching avoids resolving a repository at all.
- Bundled grammars require no system regex library, Node installation or external process.
- Dependency and grammar updates can change rendered output. Bump the package version before reusing a shared cache after an output change.
