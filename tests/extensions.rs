//! Cases adapted from the upstream renderer settings and inline parser tests.

use spatie_markdown::{
    Error, Extension, MarkdownRenderer, Options,
    pulldown_cmark::{Event, Tag, TagEnd},
};

#[derive(Debug)]
struct Divider(&'static str);

impl Extension for Divider {
    fn cache_key(&self) -> String {
        format!("divider-v1:{}", self.0)
    }

    fn transform(&self, events: Vec<Event<'static>>) -> Result<Vec<Event<'static>>, Error> {
        Ok(events
            .into_iter()
            .map(|event| match event {
                Event::Rule => {
                    Event::Html(format!("<pre class=\"divider\">{}</pre>\n", self.0).into())
                }
                event => event,
            })
            .collect())
    }
}

#[derive(Debug)]
struct CustomInline;

impl Extension for CustomInline {
    fn cache_key(&self) -> String {
        "inline-v1".into()
    }

    fn options(&self) -> Options {
        Options::ENABLE_FOOTNOTES
    }

    fn transform(&self, events: Vec<Event<'static>>) -> Result<Vec<Event<'static>>, Error> {
        let mut code = false;
        Ok(events
            .into_iter()
            .map(|event| match event {
                Event::Start(Tag::CodeBlock(_)) => {
                    code = true;
                    event
                }
                Event::End(TagEnd::CodeBlock) => {
                    code = false;
                    event
                }
                Event::Text(text) if !code => {
                    Event::Text(text.replace('@', "THIS-REPLACED-THE-SYMBOL").into())
                }
                Event::Start(Tag::Emphasis) => Event::InlineHtml("<mark>".into()),
                Event::End(TagEnd::Emphasis) => Event::InlineHtml("</mark>".into()),
                event => event,
            })
            .collect())
    }
}

#[test]
fn custom_block_renderer_respects_priority_and_registration_order() {
    let renderer = MarkdownRenderer::new()
        .add_extension(0, Divider("low"))
        .add_extension(42, Divider("first high"))
        .add_extension(42, Divider("second high"));
    assert_eq!(
        renderer.to_html("---").unwrap(),
        "<pre class=\"divider\">first high</pre>\n"
    );
    assert_ne!(
        renderer.cache_key("---"),
        MarkdownRenderer::new()
            .add_extension(42, Divider("other"))
            .cache_key("---")
    );
}

#[test]
fn custom_inline_parser_and_renderer_keep_code_literal_and_enable_footnotes() {
    let renderer = MarkdownRenderer::new().add_extension(0, CustomInline);
    assert_eq!(
        renderer
            .to_html("I am a text with a very randomly placed @ symbol in the middle.")
            .unwrap(),
        "<p>I am a text with a very randomly placed THIS-REPLACED-THE-SYMBOL symbol in the middle.</p>\n"
    );
    assert_eq!(
        renderer.to_html("*marked* `@`\n\n```\n@\n```").unwrap(),
        "<p><mark>marked</mark> <code>@</code></p>\n<pre><code>@\n</code></pre>\n"
    );
    let html = renderer
        .to_html("Here is a footnote reference.[^1]\n\n[^1]: Here is the footnote.")
        .unwrap();
    assert!(html.contains("Here is the footnote."), "{html}");
    assert!(html.contains("footnote"), "{html}");
}

#[test]
fn native_commonmark_options_are_independently_selectable() {
    let renderer = MarkdownRenderer::new().commonmark_options(Options::ENABLE_STRIKETHROUGH);
    assert_eq!(
        renderer.to_html("~~Foo~~").unwrap(),
        "<p><del>Foo</del></p>\n"
    );
    assert!(
        !renderer
            .to_html("| A | B |\n|---|---|\n| 1 | 2 |")
            .unwrap()
            .contains("<table>")
    );
    let headings = MarkdownRenderer::new()
        .commonmark_options(Options::ENABLE_HEADING_ATTRIBUTES)
        .render_anchors_as_links(true)
        .to_html("# Visible {#custom .note}\n\n## Other {#custom}")
        .unwrap();
    assert!(
        headings.contains("<h1 id=\"custom\" class=\"note\">Visible"),
        "{headings}"
    );
    assert!(headings.contains("<h2 id=\"custom-2\">Other"), "{headings}");
    assert!(headings.contains("href=\"#custom-2\""), "{headings}");
}

#[test]
fn extension_failures_preserve_their_source_error() {
    use std::{error::Error as _, io};

    #[derive(Debug)]
    struct FailingExtension;

    impl Extension for FailingExtension {
        fn cache_key(&self) -> String {
            "failing-v1".into()
        }

        fn transform(&self, _: Vec<Event<'static>>) -> Result<Vec<Event<'static>>, Error> {
            Err(Error::Extension(Box::new(io::Error::new(
                io::ErrorKind::InvalidData,
                "invalid inline syntax",
            ))))
        }
    }

    let error = MarkdownRenderer::new()
        .add_extension(0, FailingExtension)
        .to_html("text")
        .unwrap_err();
    let source = error.source().unwrap().downcast_ref::<io::Error>().unwrap();
    assert_eq!(source.kind(), io::ErrorKind::InvalidData);
    assert_eq!(
        error.to_string(),
        "Markdown extension failed: invalid inline syntax"
    );
}
