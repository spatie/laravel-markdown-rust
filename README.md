# Render Markdown with heading anchors and highlighted code

Render Markdown with pulldown-cmark, Syntect and Ammonia. Add heading anchors, syntax highlighting, front matter and custom extensions without a Node process.

```rust
# fn main() -> Result<(), spatie_markdown::Error> {
use spatie_markdown::MarkdownRenderer;

let html = MarkdownRenderer::new().to_html("## Hello *Rust*")?;

assert_eq!(html, "<h2 id=\"hello-rust\">Hello <em>Rust</em></h2>\n");
# Ok(())
# }
```

## Support us

[<img src="https://spatie.be/github-ad-image/laravel-markdown-rust.jpg" width="419px" />](https://spatie.be/github-ad-click/laravel-markdown-rust)

We invest a lot of resources into creating [best in class open source packages](https://spatie.be/open-source). You can support us by [buying one of our paid products](https://spatie.be/open-source/support-us).

We highly appreciate you sending us a postcard from your hometown, mentioning which of our package(s) you are using. You'll find our address on [our contact page](https://spatie.be/about-us). We publish all received postcards on [our virtual postcard wall](https://spatie.be/open-source/postcards).

## Documentation

All documentation is available [on our documentation site](https://spatie.be/docs/laravel-markdown-rust/v1/introduction).

You can install the package with Cargo:

```sh
cargo add spatie-laravel-markdown
```

## Testing

Create integration applications with `Application::configure().for_testing(...)`. Add scenario settings with `with_env` or `with_envs`; `replace_env` would discard the isolated test defaults.

```sh
cargo test --locked --all-targets --all-features
cargo test --locked --doc --all-features
```

## Changelog

Please see [CHANGELOG](CHANGELOG.md) for more information on what has changed recently.

## Contributing

Please see [CONTRIBUTING](CONTRIBUTING.md) for details.

## Security vulnerabilities

Please review [our security policy](SECURITY.md) on how to report security vulnerabilities.

## Credits

- [Freek Van der Herten](https://github.com/freekmurze)
- [Original package contributors](https://github.com/spatie/laravel-markdown/graphs/contributors)
- [All Contributors](https://github.com/spatie/laravel-markdown-rust/graphs/contributors)

## License

The MIT License (MIT). Please see [License File](LICENSE.md) for more information.
