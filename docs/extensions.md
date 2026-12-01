---
title: Extensions and front matter
weight: 5
---

## YAML front matter

Enable front matter explicitly and keep metadata separate from the HTML:

```rust
# fn main() -> Result<(), spatie_markdown::Error> {
use spatie_markdown::MarkdownRenderer;

let result = MarkdownRenderer::new()
    .front_matter(true)
    .convert_to_html("---\ntitle: My title\ntags: [rust, markdown]\n---\n# My title")?;

assert_eq!(result.front_matter.unwrap()["title"].as_str(), Some("My title"));
assert_eq!(result.html, "<h1 id=\"my-title\">My title</h1>\n");
# Ok(())
# }
```

- `to_html` returns only the HTML and applies the same header removal.
- Headers must begin on the first line with `---` and end with `---` or `...`. LF and CRLF are supported.
- An unclosed header stays ordinary Markdown. Invalid YAML returns `Error::FrontMatter`.
- Metadata may contain nested mappings, sequences and typed scalar values. It never selects or executes an application layout automatically.

## Custom inline parsing and node rendering

An `Extension` works on the parser's typed events. Use it to add parser options, recognize inline text, or replace block/inline nodes with generated HTML. The example replaces the thematic break renderer:

```rust
# fn main() -> Result<(), spatie_markdown::Error> {
use spatie_markdown::{Error, Extension, MarkdownRenderer, Options, pulldown_cmark::Event};

#[derive(Debug)]
struct Divider;

impl Extension for Divider {
    fn cache_key(&self) -> String { "divider-v1".into() }

    fn options(&self) -> Options { Options::ENABLE_FOOTNOTES }

    fn transform(&self, events: Vec<Event<'static>>) -> Result<Vec<Event<'static>>, Error> {
        Ok(events.into_iter().map(|event| match event {
            Event::Rule => Event::Html("<pre class=\"divider\">==============================</pre>\n".into()),
            event => event,
        }).collect())
    }
}

let renderer = MarkdownRenderer::new().add_extension(42, Divider);
assert_eq!(renderer.to_html("---")?, "<pre class=\"divider\">==============================</pre>\n");
# Ok(())
# }
```

- Higher priorities run first. Equal priorities keep registration order.
- Extensions run before built-in heading/code rendering, so they can replace those blocks too.
- Preserve balanced start/end events. When replacing a full block, consume its whole event sequence.
- `Event::Text` contains decoded text. `Event::Code` contains inline code. Track `Tag::CodeBlock` boundaries to avoid interpreting custom syntax inside fenced or indented code.
- Native parser events can split adjacent text. An extension that recognizes multi-character syntax should combine the relevant text events before matching.
- Source HTML has already been escaped in safe mode. Extension-generated HTML is sanitized after rendering; `RawHtml::Allow` disables that sanitization too. Only install trusted Rust extensions.
- Return `Error::Extension(Box::new(error))` for an extension failure. The error must implement `std::error::Error + Send + Sync + 'static`. Its concrete type remains available through `Error::source` for downcasting. Failed rendering is not cached.
- Include extension version and all output settings in its cache identity. Change the identity whenever its output changes.

The application owns each renderer. Replace `MarkdownConfig::renderer`, register a customized renderer through the native service container, or clone one for a single component. There are no package models or jobs to subclass, and no queue or database side effects.
