---
title: Testing
weight: 5
---

Run these checks from the package directory:

```sh
cargo fmt --all -- --check
cargo clippy --locked --all-targets --all-features -- -D warnings
cargo clippy --locked --all-targets --no-default-features -- -D warnings
cargo test --locked --all-targets --all-features
cargo test --locked --all-targets --no-default-features
cargo test --locked --doc --all-features
cargo test --locked --doc --no-default-features
cargo doc --locked --no-deps --all-features
cargo package --list --locked --all-features
```

- Clippy enables both `all` and `pedantic`. Independent rendering flags have one narrowly documented exception to the excessive-booleans lint.
- Set `RUSTFLAGS` and `RUSTDOCFLAGS` to `-D warnings` to match CI. In POSIX shells, prefix commands with `RUSTFLAGS='-D warnings' RUSTDOCFLAGS='-D warnings'`. In PowerShell, set `$env:RUSTFLAGS = '-D warnings'` and `$env:RUSTDOCFLAGS = '-D warnings'`.
- README.md and every Markdown guide participate in rustdoc tests. Setup lines prefixed with `# ` execute but are hidden in rendered rustdoc. Assertions check the examples' results.
- `cargo package --list` checks the files selected for distribution. Version 0.1.0 and package-tools 0.1.0 are published on crates.io; `cargo package --locked` verifies a registry archive without publishing it.

Check the minimum supported Rust version:

```sh
rustup toolchain install 1.99.0 --profile minimal
cargo +1.99.0 test --locked --all-targets --all-features
cargo +1.99.0 test --locked --doc --all-features
```

Check security advisories:

```sh
cargo install cargo-audit --locked
cargo audit
```

CI runs stable checks on Linux, macOS and Windows, and the MSRV and audit checks on Linux. An audit requires access to the RustSec advisory database.
