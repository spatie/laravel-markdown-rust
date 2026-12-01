# Render Markdown with heading anchors and highlighted code

[Tests](https://github.com/spatie/laravel-markdown-rust/actions/workflows/ci.yml)
[![License](https://img.shields.io/badge/license-MIT-blue.svg?style=flat-square)](https://github.com/spatie/laravel-markdown-rust/blob/main/LICENSE.md)

Render Markdown with pulldown-cmark, Syntect and Ammonia, using native Laravel configuration, caching and views. No Node or external highlighting process is required.

- `CommonMark` with optional tables, task lists, strikethrough and footnotes.
- Unique heading anchors and optional permalinks.
- Syntax classes, single/dual highlighting themes, and opt-in highlight/focus/diff lines.
- YAML front matter returned separately from HTML.
- Prioritized extensions for custom inline parsing and block/inline rendering.
- Typed environment config and native cache repositories.
- Optional native view engine, template helpers and cached wrapper component.

The crate is not published on crates.io. The manifest keeps `publish = false`.

## Support us

We invest a lot of resources into creating [best in class open source packages](https://spatie.be/open-source). You can support us by [buying one of our paid products](https://spatie.be/open-source/support-us).

We highly appreciate you sending us a postcard from your hometown, mentioning which of our package(s) you are using. You'll find our address on [our contact page](https://spatie.be/about-us). We publish all received postcards on [our virtual postcard wall](https://spatie.be/open-source/postcards).

## Installation

- Requires Rust 1.99 or newer and the published `laravel-rust =0.1.0`.
- Use a Git dependency and commit your lockfile:

```toml
[dependencies]
spatie-laravel-markdown = { git = "https://github.com/spatie/laravel-markdown-rust" }
```

## Usage

```rust
# fn main() -> Result<(), spatie_markdown::Error> {
use spatie_markdown::MarkdownRenderer;

let html = MarkdownRenderer::new().to_html("## Hello *Rust*")?;

assert_eq!(html, "<h2 id=\"hello-rust\">Hello <em>Rust</em></h2>\n");
# Ok(())
# }
```

- Source HTML is escaped and dangerous link/image URLs are removed by default.
- Use `RawHtml::Allow` only for trusted editorial HTML. It passes scripts and unsafe URLs through too.
- Fenced and indented code are always escaped.
- Import the library as `spatie_markdown`. Enable the `views` Cargo feature for template integration.

Register the package-tools service provider to install environment configuration and make the configured renderer injectable:

```rust
use laravel::Application;
use spatie_markdown::{MarkdownConfig, service_provider};

let app = Application::configure()
#     .replace_env(laravel::config::Env::default())
    .with_providers(|providers| {
        providers.add(service_provider());
    })
    .create();
# assert!(app.config().get::<MarkdownConfig>().is_some());
```

- Override package defaults in the application's `with_config` hook.
- Override the renderer binding in `with_services` when needed.
- Cache stores and template helpers remain explicitly configured by the application.

See the [usage guide](https://github.com/spatie/laravel-markdown-rust/blob/main/docs/usage.md), [extensions and front matter](https://github.com/spatie/laravel-markdown-rust/blob/main/docs/extensions.md), and [views](https://github.com/spatie/laravel-markdown-rust/blob/main/docs/views.md).

## Testing

```sh
cargo test --locked --all-targets --all-features
cargo test --locked --doc --all-features
```

See [all quality checks](https://github.com/spatie/laravel-markdown-rust/blob/main/docs/testing.md). The README and Markdown guides are tested by rustdoc, including setup on hidden `# ` lines.

## Changelog

See [CHANGELOG.md](https://github.com/spatie/laravel-markdown-rust/blob/main/CHANGELOG.md).

## Contributing

See [CONTRIBUTING.md](https://github.com/spatie/laravel-markdown-rust/blob/main/CONTRIBUTING.md) and the [Rust API Guidelines](https://rust-lang.github.io/api-guidelines/).

Using an AI coding agent? Load Apollo's [rust-best-practices skill](https://github.com/apollographql/skills/tree/main/skills/rust-best-practices) when writing or reviewing code in this package.

## Security Vulnerabilities

Report vulnerabilities privately using the instructions in [SECURITY.md](https://github.com/spatie/laravel-markdown-rust/blob/main/SECURITY.md).

## Credits

- [Freek Van der Herten](https://github.com/freekmurze)
- [Original package contributors](https://github.com/spatie/laravel-markdown/graphs/contributors)
- [All contributors](https://github.com/spatie/laravel-markdown-rust/graphs/contributors)

## License

The MIT License (MIT). See [LICENSE.md](https://github.com/spatie/laravel-markdown-rust/blob/main/LICENSE.md).
