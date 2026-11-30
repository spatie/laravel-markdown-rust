---
title: Usage
weight: 4
---

## Rendering and trust

```rust
# fn main() -> Result<(), spatie_markdown::Error> {
use spatie_markdown::{MarkdownRenderer, RawHtml};

let renderer = MarkdownRenderer::new()
    .raw_html(RawHtml::Allow)
    .render_anchors_as_links(true);

let html = renderer.to_html("## Introduction\n\n<div class=\"series\">Contents</div>")?;
assert!(html.contains("<div class=\"series\">Contents</div>"));
assert!(html.contains("href=\"#introduction\""));
# Ok(())
# }
```

Use `RawHtml::Allow` only for trusted editorial content, including application-generated series markup and embeds. It is deliberately unsanitized. Source scripts, event handlers and dangerous URLs can execute. Application templates must insert the result as HTML rather than escape it again, and must enforce the author's trust level before rendering. A rendered string does not carry a safety type.

The default `RawHtml::Escape` escapes source HTML, then sanitizes generated HTML with Ammonia. Unsafe link and image schemes are removed. Relative and HTTPS URLs remain usable. Links receive Ammonia's default `rel` policy. Code content is escaped in both modes. No URL is fetched by the renderer. Apply application input-size limits and run large or expensive render jobs off the async request executor; this crate imposes no document-size or execution-time limit.

## Configuration

```rust
# fn main() -> Result<(), spatie_markdown::Error> {
use spatie_markdown::MarkdownRenderer;

let renderer = MarkdownRenderer::new()
    .highlight_code(false)
    .render_anchors(false)
    .github_flavored(true);

assert_eq!(renderer.to_html("~~gone~~")?, "<p><del>gone</del></p>\n");
# Ok(())
# }
```

Setters consume and return the renderer. Clone a configured renderer when you need a variant; settings never leak between renders.

## Cached rendering

Pass a real framework repository and an explicit `Duration`. Resolve a named store with `laravel::cache::store("markdown")` or use the application's default store. In a handler the framework context already exists. This self-contained example creates one:

```rust
# #[tokio::main]
# async fn main() -> laravel::Result<()> {
use std::time::Duration;
use laravel::{Application, config::{Env, cache::StoreConfig}};
use spatie_markdown::MarkdownRenderer;

let app = Application::configure()
    .replace_env(Env::default())
    .with_config(|config, _| {
        config.cache.add_store("markdown", StoreConfig::Memory);
    })
    .create();
# app.boot().await?;

app.scope(async || -> laravel::Result<()> {
    let cache = laravel::cache::store("markdown")?;
    let renderer = MarkdownRenderer::new();
    let html = renderer
        .to_html_cached("# Cached", &cache, Duration::from_secs(3600))
        .await?;
    assert_eq!(html, "<h1 id=\"cached\">Cached</h1>\n");
    cache.forget(&renderer.cache_key("# Cached")).await?;
    Ok(())
}).await?;
# Ok(())
# }
```

The key hashes the source, package/render format version, HTML policy, highlighting, heading and extension settings. TTL is not part of the key. Changing TTL does not renew an existing entry. `Duration::ZERO` bypasses both reads and writes. Corrupt entries and backend failures return `Error::Cache`; they do not silently recompute. Concurrent cold requests can render the same document more than once; there is no stampede lock. The renderer never flushes a shared store.

## Application markup and CSS contract

- Headings keep their level (`h1` through `h6`). IDs use transliterated, lowercase, hyphenated visible text, including inline code and link labels, not formatting tags. Repeated IDs get `-2`, `-3`, and so on, avoiding earlier suffixed IDs too. Empty slugs use `section`. IDs are unique among generated headings in one document; trusted raw HTML IDs and footnote IDs are not reserved. Existing stored HTML must be regenerated to pick up this policy. Audit inbound heading-fragment links when regenerating old posts with formatted headings.
- `render_anchors_as_links(true)` appends `<a class="heading-anchor" href="#id" aria-label="Link to this section">#</a>` inside the heading. It does not wrap the heading or nest existing links. `render_anchors(false)` disables both IDs and permalinks. Style `.heading-anchor` and heading scroll margins in the app.
- Code uses `<pre><code class="language-X" data-lang="X">…</code></pre>`. Fenced `sh`, `shell` and `zsh` normalize to `bash`. Only the first info-string word is a language; arbitrary attributes, line emphasis and filenames are not interpreted. Language labels accept ASCII letters, numbers, `_`, `+`, `-`, up to 64 bytes. Missing or invalid labels and indented blocks have no language attributes. Unknown languages retain their valid label but use escaped plain text.
- Highlight spans use `.hl-keyword` (keywords, storage and builtins), `.hl-value` (strings), `.hl-variable`, `.hl-comment`, `.hl-number` (constants) and `.hl-type` (named entities/types). A token may span several adjacent spans, and scope classification follows bundled grammars. Syntax highlighting never changes the code's text content. Bash parsing handles quoted comments, shell parameters, functions and heredocs with the native shell grammar rather than regex replacement over generated HTML.
- PHP fences that do not begin with `<?` are parsed as PHP fragments. The parser enters PHP mode without adding an opening tag to the output. Fences beginning with `<?` retain the grammar's normal document mode.
- No theme, inline style, wrapper `div`, JavaScript or CSS is injected. The app owns `pre` overflow, whitespace, typography, colors and theme switching. Carry the needed `.hl-*` declarations into application-owned CSS instead of importing a Composer vendor path. There are no `.shiki` wrappers or Shiki theme variables. Class names are stable within this package version, but grammar updates may change span boundaries.

Expand application series markers before calling the renderer. Excerpt selection, `<!--more-->` handling, lazy social embeds, UTM tagging, and saving `Post.html` belong to the application. The renderer returns a complete HTML fragment and does not persist a post or expand application tokens. It does not parse YAML front matter or load arbitrary runtime extensions.
