# Render Markdown with heading anchors and highlighted code

[![Tests](https://img.shields.io/github/actions/workflow/status/spatie/laravel-markdown-rust/ci.yml?branch=main&style=flat-square)](https://github.com/spatie/laravel-markdown-rust/actions/workflows/ci.yml)
[![License](https://img.shields.io/badge/license-MIT-blue.svg?style=flat-square)](https://github.com/spatie/laravel-markdown-rust/blob/main/LICENSE.md)

Private, unpublished Rust library for CommonMark rendering, unique heading anchors, syntax highlighting and explicit framework caching. Uses pulldown-cmark, Syntect and Ammonia. No Node or external highlighting process is required.

Keep this repository and its integration work private. The manifest sets `publish = false`.

## Support us

We invest a lot of resources into creating [best in class open source packages](https://spatie.be/open-source). You can support us by [buying one of our paid products](https://spatie.be/open-source/support-us).

We highly appreciate you sending us a postcard from your hometown, mentioning which of our package(s) you are using. You'll find our address on [our contact page](https://spatie.be/about-us). We publish all received postcards on [our virtual postcard wall](https://spatie.be/open-source/postcards).

## Installation

Requires Rust 1.99 or newer and the published `laravel-rust =0.1.0`. Use a local path dependency from a neighboring application:

```toml
[dependencies]
spatie-markdown = { path = "../laravel-markdown-rust" }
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

Source HTML is escaped and dangerous link/image URLs are removed by default. For trusted editorial HTML, explicitly select `RawHtml::Allow`; it passes scripts and unsafe URLs through too. Never select it for untrusted submissions. Fenced and indented code are always escaped.

See the [usage guide](docs/usage.md) for caching, heading and highlighting controls, and the application markup/CSS contract.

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
- [All contributors](https://github.com/spatie/laravel-markdown-rust/graphs/contributors)

## License

The MIT License (MIT). See [LICENSE.md](https://github.com/spatie/laravel-markdown-rust/blob/main/LICENSE.md).
