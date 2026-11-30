//! Cases adapted from MarkdownFrontMatterRendererTest.php, with malformed/header controls.

use spatie_markdown::{Error, MarkdownRenderer};

#[test]
fn retains_many_front_matter_fields_separately_from_rendered_content() {
    let source = "---\ntitle: Using FrontMatter with Laravel Blade\ndescription: How to render FrontMatter & Blade with Spatie Markdown\nextends: layouts.documentation\nsection: content\nfood: Pizza\ntags: [rust, markdown]\npublished: true\n---\n# My title\n\nThis is a [link to our website](https://spatie.be)";
    let renderer = MarkdownRenderer::new().front_matter(true);
    let result = renderer.convert_to_html(source).unwrap();
    let metadata = result.front_matter.unwrap();
    assert_eq!(
        metadata["title"].as_str(),
        Some("Using FrontMatter with Laravel Blade")
    );
    assert_eq!(metadata["extends"].as_str(), Some("layouts.documentation"));
    assert_eq!(metadata["section"].as_str(), Some("content"));
    assert_eq!(metadata["food"].as_str(), Some("Pizza"));
    assert_eq!(metadata["tags"][1].as_str(), Some("markdown"));
    assert_eq!(metadata["published"].as_bool(), Some(true));
    assert!(
        result
            .html
            .starts_with("<h1 id=\"my-title\">My title</h1>\n")
    );
    assert!(!result.html.contains("Pizza"));
    assert_eq!(renderer.to_html(source).unwrap(), result.html);
}

#[test]
fn front_matter_is_opt_in_and_handles_crlf_and_yaml_terminators() {
    let renderer = MarkdownRenderer::new().front_matter(true);
    for source in [
        "---\r\ntitle: Test\r\n---\r\nHello",
        "---\ntitle: Test\n...\nHello",
        "---\ntitle: Test\n---",
    ] {
        let result = renderer.convert_to_html(source).unwrap();
        assert_eq!(result.front_matter.unwrap()["title"].as_str(), Some("Test"));
        assert_eq!(
            result.html,
            if source.ends_with("---") {
                ""
            } else {
                "<p>Hello</p>\n"
            }
        );
    }
    let unclosed = "---\ntitle: Not metadata";
    assert_eq!(
        renderer.to_html(unclosed).unwrap(),
        MarkdownRenderer::new().to_html(unclosed).unwrap()
    );
    assert!(
        renderer
            .convert_to_html("# Normal")
            .unwrap()
            .front_matter
            .is_none()
    );
    assert!(
        MarkdownRenderer::new()
            .to_html("---\nfood: Pizza\n---\n# Title")
            .unwrap()
            .contains("Pizza")
    );
}

#[test]
fn invalid_yaml_is_an_error_not_silently_discarded() {
    assert!(matches!(
        MarkdownRenderer::new()
            .front_matter(true)
            .to_html("---\nfood: [invalid\n---\n# Title"),
        Err(Error::FrontMatter(_))
    ));
}
