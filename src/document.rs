pub use serde_yaml_ng::Value;

use crate::Error;

/// Rendered HTML and optional YAML metadata, without application persistence.
#[derive(Debug, Clone, PartialEq)]
pub struct RenderedContent {
    /// The complete HTML fragment.
    pub html: String,
    /// Parsed YAML when front matter is enabled and a header exists.
    pub front_matter: Option<Value>,
}

pub(crate) fn split(markdown: &str) -> Result<(&str, Option<Value>), Error> {
    let mut lines = markdown.split_inclusive('\n');
    if !lines
        .next()
        .is_some_and(|line| line.trim_end_matches(['\r', '\n']) == "---")
    {
        return Ok((markdown, None));
    }
    let start = markdown
        .find('\n')
        .map_or(markdown.len(), |index| index + 1);
    let mut offset = start;
    for line in lines {
        if matches!(line.trim_end_matches(['\r', '\n']), "---" | "...") {
            let metadata = serde_yaml_ng::from_str(&markdown[start..offset])?;
            return Ok((&markdown[offset + line.len()..], Some(metadata)));
        }
        offset += line.len();
    }
    // An unclosed delimiter is ordinary Markdown, not a partially consumed header.
    Ok((markdown, None))
}
