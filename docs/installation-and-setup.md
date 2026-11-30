---
title: Installation
weight: 3
---

Requires Rust 1.99 or newer. Install Rust using [rustup](https://rustup.rs/).

This crate is private and has publication disabled. Use a local path dependency:

```toml
[dependencies]
spatie-markdown = { path = "../laravel-markdown-rust" }
```

The package depends on `laravel-rust =0.1.0` with default features disabled. Enable application features on the application's own dependency. There is no service provider, global renderer or automatic store registration. Configure a named `markdown` store in your application if you want to keep rendered HTML separate from other cached values.

The bundled Syntect grammars require no system regex library, Node installation or external process. Keep `Cargo.lock` committed. A dependency or grammar update can change rendered output; bump the package version before reusing a shared cache after such an update.
