//! Public rendering contracts.

use spatie_markdown::{MarkdownRenderer, RawHtml};

#[test]
fn renders_existing_markdown_fixture_without_highlighting() {
    let html = MarkdownRenderer::new()
        .raw_html(RawHtml::Allow)
        .highlight_code(false)
        .to_html(include_str!("fixtures/basic.md"))
        .unwrap();
    assert_eq!(html, include_str!("fixtures/basic.html"));
}

#[test]
fn highlights_existing_bash_alias_and_function_fixtures() {
    let renderer = MarkdownRenderer::new();
    let alias = renderer.to_html(include_str!("fixtures/alias.md")).unwrap();
    assert!(alias.contains("data-lang=\"bash\""), "{alias}");
    assert!(
        alias.contains("<span class=\"hl-keyword\">alias</span>"),
        "{alias}"
    );
    assert!(alias.contains("hl-value"), "{alias}");

    let function = renderer
        .to_html(include_str!("fixtures/function.md"))
        .unwrap();
    for keyword in ["function", "if", "then", "fi"] {
        assert!(
            function.contains(&format!("<span class=\"hl-keyword\">{keyword}</span>")),
            "{function}"
        );
    }
    assert!(function.contains("hl-variable"), "{function}");
}

#[test]
fn normalizes_all_blog_shell_aliases() {
    for language in ["bash", "sh", "shell", "zsh"] {
        let html = MarkdownRenderer::new()
            .to_html(&format!("```{language}\nalias ls=\"eza\"\n```"))
            .unwrap();
        assert!(
            html.contains("class=\"language-bash\" data-lang=\"bash\""),
            "{html}"
        );
        assert!(html.contains("hl-keyword"), "{html}");
    }
}

#[test]
fn distinguishes_bash_comments_strings_and_variables() {
    let html = MarkdownRenderer::new().to_html("```bash\n# if $HOME\necho 'if # literal' \"$HOME\"\nexport SITE=https://example.com/#part\n```" ).unwrap();
    assert!(html.contains("hl-comment"), "{html}");
    assert!(html.contains("hl-variable"), "{html}");
    assert!(!html.contains("hl-keyword\">if"), "{html}");
    assert!(!html.contains("hl-comment\">#part"), "{html}");
}

#[test]
fn highlights_php_rust_and_javascript_without_changing_code_text() {
    for (language, code) in [
        ("php", "<?php echo \"<script>\";"),
        ("php", "echo 'Hello world';"),
        ("rust", "fn main() { let x = 42; }"),
        ("javascript", "const x = '<b>'; // safe"),
    ] {
        let html = MarkdownRenderer::new()
            .to_html(&format!("```{language}\n{code}\n```"))
            .unwrap();
        assert!(html.contains("<span class=\"hl-"), "{language}: {html}");
        assert!(!html.contains("<script>"), "{html}");
        assert!(!html.contains("<b>"), "{html}");
        let text = ammonia::Builder::empty().clean(&html).to_string();
        assert_eq!(
            html_escape::decode_html_entities(&text),
            format!("{code}\n\n")
        );
    }
}

#[test]
fn bash_heredocs_and_unclosed_strings_do_not_leak_between_blocks() {
    let renderer = MarkdownRenderer::new();
    let heredoc = renderer
        .to_html("```bash\ncat <<'EOF'\nif $HOME # literal\nEOF\nalias x=ok\n```")
        .unwrap();
    assert!(heredoc.contains("hl-value"), "{heredoc}");
    assert!(!heredoc.contains("hl-keyword\">if"), "{heredoc}");
    assert!(heredoc.contains("hl-keyword\">alias</span>"), "{heredoc}");
    let html = renderer
        .to_html("```bash\necho 'unclosed\n```\n\n```bash\nif true; then exit; fi\n```")
        .unwrap();
    assert!(html.contains("hl-keyword\">if</span>"), "{html}");
    assert!(html.contains("hl-keyword\">fi</span>"), "{html}");
}

#[test]
fn preserves_plain_unknown_indented_and_unclosed_fences() {
    let renderer = MarkdownRenderer::new();
    assert_eq!(
        renderer.to_html("```unknown extra\n<b>&\n```").unwrap(),
        "<pre><code class=\"language-unknown\" data-lang=\"unknown\">&lt;b&gt;&amp;\n</code></pre>\n"
    );
    assert_eq!(
        renderer.to_html("    <b>&\n").unwrap(),
        "<pre><code>&lt;b&gt;&amp;\n</code></pre>\n"
    );
    assert_eq!(
        renderer.to_html("```\n<&").unwrap(),
        "<pre><code>&lt;&amp;</code></pre>\n"
    );
    assert_eq!(renderer.to_html("").unwrap(), "");
}

#[test]
fn derives_unique_anchors_from_visible_text_not_html_markup() {
    let html = MarkdownRenderer::new().to_html("# Hello *world* & `Rust`\n\n# Hello world & Rust\n\n# Hello world Rust 2\n\n# Hello world & Rust\n\n# Café déjà vu\n\n# !!!\n\n# !!!").unwrap();
    for id in [
        "hello-world-rust",
        "hello-world-rust-2",
        "hello-world-rust-2-2",
        "hello-world-rust-3",
        "cafe-deja-vu",
        "section",
        "section-2",
    ] {
        assert!(html.contains(&format!("id=\"{id}\"")), "{id}: {html}");
    }
    assert!(html.contains("<em>world</em>"), "{html}");
}

#[test]
fn excludes_inline_html_from_heading_ids_without_unescaping_it() {
    #[derive(Debug)]
    struct Passthrough;

    impl spatie_markdown::Extension for Passthrough {
        fn cache_key(&self) -> String {
            "passthrough-v1".into()
        }
    }

    for renderer in [
        MarkdownRenderer::new(),
        MarkdownRenderer::new().add_extension(0, Passthrough),
    ] {
        for (markdown, expected) in [
            (
                "# Reader <em>heading</em>",
                "<h1 id=\"reader-heading\">Reader &lt;em&gt;heading&lt;/em&gt;</h1>\n",
            ),
            (
                "# Reader <span title=\"slug-noise\">*heading*</span>\n\n# Reader heading",
                "<h1 id=\"reader-heading\">Reader &lt;span title=\"slug-noise\"&gt;<em>heading</em>&lt;/span&gt;</h1>\n<h1 id=\"reader-heading-2\">Reader heading</h1>\n",
            ),
            (
                "# Reader `<em>` &lt;em&gt;",
                "<h1 id=\"reader-em-em\">Reader <code>&lt;em&gt;</code> &lt;em&gt;</h1>\n",
            ),
            (
                "# Reader ![<em>heading</em>](photo.png)",
                "<h1 id=\"reader-heading\">Reader <img src=\"photo.png\" alt=\"&lt;em&gt;heading&lt;/em&gt;\"></h1>\n",
            ),
        ] {
            assert_eq!(renderer.to_html(markdown).unwrap(), expected);
        }
    }
}

#[test]
fn permalinks_do_not_nest_links_and_anchors_can_be_disabled() {
    let html = MarkdownRenderer::new()
        .render_anchors_as_links(true)
        .to_html("## [Spatie](https://spatie.be)")
        .unwrap();
    assert!(
        html.contains("</a> <a class=\"heading-anchor\" href=\"#spatie\""),
        "{html}"
    );
    assert!(
        html.contains("aria-label=\"Link to this section\""),
        "{html}"
    );
    assert_eq!(
        MarkdownRenderer::new()
            .render_anchors(false)
            .render_anchors_as_links(true)
            .to_html("# Title")
            .unwrap(),
        "<h1>Title</h1>\n"
    );
}

#[test]
fn escapes_source_html_and_removes_dangerous_urls_by_default() {
    let html = MarkdownRenderer::new().to_html("<script>alert(1)</script>\n\n<img src=x onerror=alert(1)>\n\n[click](javascript:alert%281%29)\n\n![x](data:text/html,bad)\n\n[encoded](jav&#x61;script:alert%281%29)\n\n## <b onclick=bad>Title</b>").unwrap();
    assert!(html.contains("&lt;script&gt;"), "{html}");
    for forbidden in [
        "<script",
        "<img src=\"x",
        "href=\"javascript:",
        "src=\"data:",
        "<b onclick",
    ] {
        assert!(!html.contains(forbidden), "{forbidden}: {html}");
    }
}

#[test]
fn trusted_html_preserves_series_embeds_but_code_stays_escaped() {
    let html = MarkdownRenderer::new().raw_html(RawHtml::Allow).to_html("<div class=\"series\">Next post</div>\n\n<iframe src=\"https://example.com/embed\"></iframe>\n\n```bash\necho '<script>alert(1)</script>'\n```").unwrap();
    assert!(
        html.contains("<div class=\"series\">Next post</div>"),
        "{html}"
    );
    assert!(html.contains("<iframe src="), "{html}");
    assert!(html.contains("&lt;script&gt;"), "{html}");
    assert!(!html.contains("<script>"), "{html}");
}

#[test]
fn malicious_fence_info_cannot_create_attributes_or_markup() {
    let html = MarkdownRenderer::new()
        .raw_html(RawHtml::Allow)
        .to_html("```x\"onmouseover=bad\n</code><script>x</script>\n```")
        .unwrap();
    assert_eq!(
        html,
        "<pre><code>&lt;/code&gt;&lt;script&gt;x&lt;/script&gt;\n</code></pre>\n"
    );
}

#[test]
fn github_features_are_explicit_and_keep_disabled_task_checkboxes() {
    let markdown =
        "~~gone~~\n\n- [x] done\n\n| A | B |\n|---|---|\n| 1 | 2 |\n\nFootnote[^1].\n\n[^1]: Note";
    let html = MarkdownRenderer::new()
        .github_flavored(true)
        .to_html(markdown)
        .unwrap();
    for element in [
        "<del>gone</del>",
        "<table>",
        "type=\"checkbox\"",
        "disabled",
        "footnote",
    ] {
        assert!(html.contains(element), "{html}");
    }
    let plain = MarkdownRenderer::new().to_html(markdown).unwrap();
    assert!(!plain.contains("<table>"), "{plain}");
    assert!(!plain.contains("<del>"), "{plain}");
}

#[test]
fn highlights_rust_types_numbers_and_method_calls() {
    for language in ["rust", "rs"] {
        let html = MarkdownRenderer::new()
            .to_html(&format!(
                "```{language}\nticks.every(5.seconds(), |canvas: Inject<Canvas>| -> Option<u8> {{ None }});\n```"
            ))
            .unwrap();
        assert!(
            html.contains("<span class=\"hl-number\">5</span>."),
            "{html}"
        );
        assert!(
            html.contains("<span class=\"hl-type\">seconds</span>"),
            "{html}"
        );
        for name in ["Inject", "Canvas", "Option", "u8"] {
            assert!(
                html.contains(&format!("<span class=\"hl-type\">{name}</span>")),
                "{html}"
            );
        }
    }
}
