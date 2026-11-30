---
title: Introduction
weight: 1
---

Render Markdown with heading anchors and highlighted code

```rust
# fn main() -> Result<(), spatie_markdown::Error> {
use spatie_markdown::MarkdownRenderer;

let html = MarkdownRenderer::new().to_html("# My title")?;
assert_eq!(html, "<h1 id=\"my-title\">My title</h1>\n");
# Ok(())
# }
```

The renderer uses CommonMark by default. Syntax highlighting and heading IDs are enabled. Tables, strikethrough, task lists and footnotes are available with `github_flavored(true)`.

Rendering without caching is synchronous and needs no application context. Cached rendering uses an explicit framework repository inside an application context. Rendering never executes fenced code or fetches external content.

Continue with [installation](installation-and-setup.md) and [usage](usage.md).
