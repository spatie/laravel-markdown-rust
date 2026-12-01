//! Alternative and simultaneous palettes from the upstream `MarkdownRenderer` tests.

use spatie_markdown::{Error, HighlightTheme, MarkdownRenderer, Palette};

const CODE: &str = "```php\necho 'Hello <world>';\n```";

#[test]
fn custom_theme_contents_determine_output_and_cache_identity() {
    let xml = include_str!("fixtures/custom.tmTheme");
    let renderer = MarkdownRenderer::new()
        .highlight_theme(HighlightTheme::Single(Palette::Custom(xml.into())));
    let html = renderer.to_html(CODE).unwrap();
    assert!(
        html.contains("color:#123456;background-color:#fedcba"),
        "{html}"
    );
    let changed = MarkdownRenderer::new().highlight_theme(HighlightTheme::Single(Palette::Custom(
        xml.replace("#123456", "#654321"),
    )));
    assert_ne!(renderer.cache_key(CODE), changed.cache_key(CODE));
    assert!(changed.to_html(CODE).unwrap().contains("color:#654321"));
    assert!(matches!(
        MarkdownRenderer::new()
            .highlight_theme(HighlightTheme::Single(Palette::Custom("invalid".into())))
            .to_html(CODE),
        Err(Error::CustomTheme(_))
    ));
}

#[test]
fn alternative_themes_change_colors_without_changing_code_text() {
    let light =
        MarkdownRenderer::new().highlight_theme(HighlightTheme::Single("InspiredGitHub".into()));
    let dark =
        MarkdownRenderer::new().highlight_theme(HighlightTheme::Single("base16-ocean.dark".into()));
    let light_html = light.to_html(CODE).unwrap();
    let dark_html = dark.to_html(CODE).unwrap();
    assert_ne!(light_html, dark_html);
    for html in [&light_html, &dark_html] {
        assert!(html.contains("style=\"color:#"), "{html}");
        let text = ammonia::Builder::empty().clean(html).to_string();
        assert_eq!(
            html_escape::decode_html_entities(&text),
            "echo 'Hello <world>';\n\n"
        );
    }
    assert_ne!(light.cache_key(CODE), dark.cache_key(CODE));
}

#[test]
fn dual_theme_keeps_both_palettes_and_highlighting_can_be_disabled() {
    let renderer = MarkdownRenderer::new().highlight_theme(HighlightTheme::Dual {
        light: "InspiredGitHub".into(),
        dark: "base16-ocean.dark".into(),
    });
    let html = renderer.to_html(CODE).unwrap();
    for property in [
        "color:var(--markdown-light)",
        "--markdown-light:#",
        "--markdown-dark:#",
        "--markdown-dark-bg:#",
    ] {
        assert!(html.contains(property), "{html}");
    }
    assert_ne!(
        renderer.cache_key(CODE),
        MarkdownRenderer::new().cache_key(CODE)
    );
    let plain = renderer.highlight_code(false).to_html(CODE).unwrap();
    assert!(!plain.contains("<span"));
    assert!(plain.contains("&lt;world&gt;"));
}

#[test]
fn unknown_theme_reports_an_error_only_when_highlighting_known_code() {
    let renderer =
        MarkdownRenderer::new().highlight_theme(HighlightTheme::Single("missing-theme".into()));
    assert!(matches!(renderer.to_html(CODE), Err(Error::Theme(name)) if name == "missing-theme"));
    assert_eq!(
        renderer.to_html("```unknown\nplain\n```").unwrap(),
        "<pre><code class=\"language-unknown\" data-lang=\"unknown\">plain\n</code></pre>\n"
    );
}
