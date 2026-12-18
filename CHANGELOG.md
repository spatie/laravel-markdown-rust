# Changelog

All notable changes to `spatie-laravel-markdown` will be documented in this file.

## 0.1.4 - Unreleased

- Require Package Tools >=0.1.10, <1.0 and Laravel Rust >=0.3.0, <1.0. Laravel Rust 0.1 and 0.2 are no longer supported.
- Use `Package<MarkdownConfig>` internally so nested package providers have distinct identities. The public `impl ServiceProvider` return type is unchanged.
- Test Laravel Rust 0.3, 0.4 and latest without older Package Tools pins.

## 0.1.3 - 2026-12-07

- Highlight Rust code blocks with a bundled blog grammar. Type names in generics and return types, function names, macros and lifetimes are now classified, and `5.seconds()` reads as the integer `5` followed by a method call.

## 0.1.2 - 2026-12-03

- Allow Laravel Rust and package-tools releases below 1.0 while retaining the existing minimum versions.
- Add lowest/latest Laravel Rust compatibility checks and refresh the yanked pin-project-lite lockfile dependency.
- Include the html-escape 0.3 dependency update.

## Unreleased

## 0.1.1 - 2026-12-01

- Preserve isolated framework defaults in cache/view tests and executable guides with `for_testing` and additive environment overrides.

## 0.1.0

- Exclude inline HTML tags from heading IDs while keeping source HTML escaped. Refresh cache keys so previously rendered anchors are regenerated.
- Add a package-tools `service_provider()` for environment configuration and an injectable renderer, respecting application overrides.
- Preserve concrete extension errors in `Error::Extension(Box<dyn std::error::Error + Send + Sync>)` and template error sources. Extensions must box their source error instead of returning a message string.
- Borrow parser events when no extensions are registered and separate conversion from event and code-block rendering.
- Enable pedantic Clippy and test documentation with and without view integration.
- Rename the Cargo package to `spatie-laravel-markdown`, keeping the `spatie_markdown` library name.
- Add typed environment config, native view helpers/engine and cached wrapper components.
- Add YAML front matter, custom parser/rendering extensions and native CommonMark options.
- Add single/dual palettes and custom TextMate themes while retaining class-based output by default.
- Add opt-in line highlight/focus ranges and addition/deletion markers.
- Split rendering, highlighting, caching, config, document and view responsibilities into modules.
- Version cache keys for the new rendering settings and extension identities.
- CommonMark rendering with explicit source HTML trust policy and optional GitHub-style extensions.
- Unique heading IDs, accessible permalinks, and native syntax highlighting with Bash keyword additions.
- Content-addressed rendering cache using an explicit framework repository and TTL.
