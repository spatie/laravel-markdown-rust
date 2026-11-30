//! Highlight/focus/add/delete cases from the upstream highlighting-lines guide.

use spatie_markdown::{Error, MarkdownRenderer};

#[test]
fn marks_highlight_focus_ranges_and_diff_lines_without_losing_parser_state() {
    let source = "```php{1,3-4}{2-3}\n<?php\n+ echo 'added';\n- echo 'deleted';\necho 'four';\n```";
    let renderer = MarkdownRenderer::new().code_annotations(true);
    let html = renderer.to_html(source).unwrap();
    for class in [
        "code-annotations has-focus",
        "line highlight",
        "line focus add",
        "line highlight focus del",
    ] {
        assert!(html.contains(&format!("class=\"{class}\"")), "{html}");
    }
    let text = ammonia::Builder::empty().clean(&html).to_string();
    assert_eq!(
        html_escape::decode_html_entities(&text),
        "<?php\necho 'added';\necho 'deleted';\necho 'four';\n\n"
    );
    let heredoc = renderer
        .to_html("```bash{3}\ncat <<'EOF'\nif $HOME # literal\nEOF\nalias x=ok\n```")
        .unwrap();
    assert!(!heredoc.contains("hl-keyword\">if"), "{heredoc}");
    assert!(heredoc.contains("hl-keyword\">alias</span>"), "{heredoc}");
}

#[test]
fn annotations_are_opt_in_and_disabling_highlighting_preserves_literal_code() {
    let source = "```unknown{}{2}\n+ literal\n- literal\n```";
    let plain = MarkdownRenderer::new().to_html(source).unwrap();
    assert!(plain.contains("+ literal\n- literal\n"), "{plain}");
    assert!(!plain.contains("class=\"line"));
    let annotated = MarkdownRenderer::new()
        .code_annotations(true)
        .to_html(source)
        .unwrap();
    assert!(
        annotated.contains("class=\"line focus del\""),
        "{annotated}"
    );
    assert_eq!(
        MarkdownRenderer::new()
            .code_annotations(true)
            .highlight_code(false)
            .to_html(source)
            .unwrap(),
        plain
    );
    assert_ne!(
        MarkdownRenderer::new().cache_key(source),
        MarkdownRenderer::new()
            .code_annotations(true)
            .cache_key(source)
    );
}

#[test]
fn rejects_invalid_line_ranges_without_expanding_large_ranges() {
    let renderer = MarkdownRenderer::new().code_annotations(true);
    for metadata in ["{0}", "{3-2}", "{word}", "{1}{2}{3}", "{1", "{", "{1,,2}"] {
        assert!(
            matches!(
                renderer.to_html(&format!("```rust{metadata}\nlet x = 1;\n```")),
                Err(Error::CodeAnnotation(_))
            ),
            "{metadata}"
        );
    }
    let html = renderer
        .to_html(&format!(
            "```unknown{{1-{}}}\nonly one line\n```",
            usize::MAX
        ))
        .unwrap();
    assert!(html.contains("class=\"line highlight\""));
}
