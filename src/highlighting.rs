use std::{borrow::Cow, fmt::Write, io::Cursor, sync::LazyLock};

use html_escape::{encode_double_quoted_attribute, encode_text};
use syntect::{
    easy::ScopeRegionIterator,
    highlighting::{Color, Highlighter, Style, Theme, ThemeSet},
    parsing::{ParseState, ScopeStack, SyntaxDefinition, SyntaxSet},
    util::LinesWithEndings,
};

use crate::{Error, annotations::Annotations};

/// A bundled theme or caller-owned `TextMate` theme source.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum Palette {
    /// Name in Syntect's bundled theme set.
    Bundled(String),
    /// The contents of a `.tmTheme` file, read or embedded by the application.
    /// Cache identity includes the contents, not a potentially stale filesystem path.
    Custom(String),
}

impl From<&str> for Palette {
    fn from(name: &str) -> Self {
        Self::Bundled(name.to_owned())
    }
}

impl From<String> for Palette {
    fn from(name: String) -> Self {
        Self::Bundled(name)
    }
}

impl Palette {
    fn resolve(&self) -> Result<Cow<'static, Theme>, Error> {
        match self {
            Self::Bundled(name) => THEMES
                .themes
                .get(name)
                .map(Cow::Borrowed)
                .ok_or_else(|| Error::Theme(name.clone())),
            Self::Custom(xml) => Ok(Cow::Owned(ThemeSet::load_from_reader(&mut Cursor::new(
                xml,
            ))?)),
        }
    }
}

/// Code color output. The application owns CSS and light/dark switching.
#[derive(Debug, Default, Clone, PartialEq, Eq)]
pub enum HighlightTheme {
    /// Stable `hl-*` classes; the application supplies CSS.
    #[default]
    Classes,
    /// Inline colors from a bundled or custom theme.
    Single(Palette),
    /// Both palettes in CSS variables, selected by application CSS.
    Dual {
        /// Light palette.
        light: Palette,
        /// Dark palette.
        dark: Palette,
    },
}

static THEMES: LazyLock<ThemeSet> = LazyLock::new(ThemeSet::load_defaults);

static SYNTAXES: LazyLock<Result<SyntaxSet, syntect::parsing::ParseSyntaxError>> =
    LazyLock::new(|| {
        let mut builder = SyntaxSet::load_defaults_newlines().into_builder();
        builder.add(SyntaxDefinition::load_from_str(
            include_str!("bash.sublime-syntax"),
            true,
            None,
        )?);
        builder.add(SyntaxDefinition::load_from_str(
            include_str!("rust.sublime-syntax"),
            true,
            None,
        )?);
        Ok(builder.build())
    });

pub(crate) fn code_html(
    code: &str,
    language: &str,
    enabled: bool,
    theme: &HighlightTheme,
    annotate: bool,
) -> Result<String, Error> {
    let (language, annotations) = Annotations::parse(language, enabled && annotate)?;
    let language = match language {
        "sh" | "shell" | "zsh" => "bash",
        language => language,
    };
    let language = if language.len() <= 64
        && language
            .bytes()
            .all(|byte| byte.is_ascii_alphanumeric() || b"_+-".contains(&byte))
    {
        language
    } else {
        ""
    };
    let mut output = if language.is_empty() {
        format!("{}<code>", annotations.pre())
    } else {
        let language = encode_double_quoted_attribute(language);
        format!(
            "{}<code class=\"language-{language}\" data-lang=\"{language}\">",
            annotations.pre()
        )
    };
    let syntaxes = if enabled {
        Some(SYNTAXES.as_ref().map_err(Error::Grammar)?)
    } else {
        None
    };
    let syntax = syntaxes.and_then(|syntaxes| {
        if language == "bash" {
            syntaxes.find_syntax_by_name("Blog Bash")
        } else if language == "rust" || language == "rs" {
            syntaxes.find_syntax_by_name("Blog Rust")
        } else {
            syntaxes.find_syntax_by_token(language)
        }
    });
    if let Some((syntaxes, syntax)) = syntaxes.zip(syntax) {
        let (light, dark) = match theme {
            HighlightTheme::Classes => (None, None),
            HighlightTheme::Single(palette) => (Some(palette.resolve()?), None),
            HighlightTheme::Dual { light, dark } => (Some(light.resolve()?), Some(dark.resolve()?)),
        };
        let light = light.as_deref().map(Highlighter::new);
        let dark = dark.as_deref().map(Highlighter::new);
        let mut parser = ParseState::new(syntax);
        let mut stack = ScopeStack::new();
        if language == "php" && !code.trim_start().starts_with("<?") {
            // PHP's document grammar needs an opening tag; fences commonly contain fragments.
            for (_, operation) in parser
                .parse_line("<?php\n", syntaxes)
                .map_err(syntect::Error::from)?
            {
                stack.apply(&operation).map_err(syntect::Error::from)?;
            }
        }
        for (index, line) in LinesWithEndings::from(code).enumerate() {
            let (line, opening) = annotations.start(index + 1, line);
            output.push_str(&opening);
            let operations = parser
                .parse_line(line, syntaxes)
                .map_err(syntect::Error::from)?;
            for (text, operation) in ScopeRegionIterator::new(&operations, line) {
                stack.apply(operation).map_err(syntect::Error::from)?;
                if text.is_empty() {
                    continue;
                }
                if let Some(light) = &light {
                    let light_style = light.style_for_stack(stack.as_slice());
                    let dark_style = dark
                        .as_ref()
                        .map(|dark| dark.style_for_stack(stack.as_slice()));
                    let style = inline_style(light_style, dark_style);
                    let _ = write!(
                        output,
                        "<span style=\"{style}\">{}</span>",
                        encode_text(text)
                    );
                } else if let Some(class) = token_class(&stack) {
                    let _ = write!(
                        output,
                        "<span class=\"{class}\">{}</span>",
                        encode_text(text)
                    );
                } else {
                    output.push_str(&encode_text(text));
                }
            }
            output.push_str(annotations.end());
        }
    } else {
        for (index, line) in LinesWithEndings::from(code).enumerate() {
            let (line, opening) = annotations.start(index + 1, line);
            output.push_str(&opening);
            output.push_str(&encode_text(line));
            output.push_str(annotations.end());
        }
    }
    output.push_str("</code></pre>\n");
    Ok(output)
}

fn color(color: Color) -> String {
    format!("#{:02x}{:02x}{:02x}", color.r, color.g, color.b)
}

fn inline_style(light: Style, dark: Option<Style>) -> String {
    if let Some(dark) = dark {
        format!(
            "color:var(--markdown-light);background-color:var(--markdown-light-bg);--markdown-light:{};--markdown-light-bg:{};--markdown-dark:{};--markdown-dark-bg:{}",
            color(light.foreground),
            color(light.background),
            color(dark.foreground),
            color(dark.background)
        )
    } else {
        format!(
            "color:{};background-color:{}",
            color(light.foreground),
            color(light.background)
        )
    }
}

fn token_class(stack: &ScopeStack) -> Option<&'static str> {
    for scope in stack.as_slice().iter().rev() {
        let scope = scope.build_string();
        if scope.starts_with("comment") {
            return Some("hl-comment");
        }
        if scope.starts_with("variable") {
            return Some("hl-variable");
        }
        if scope.starts_with("string") {
            return Some("hl-value");
        }
        if scope.starts_with("keyword")
            || scope.starts_with("storage")
            || scope.starts_with("support.function.builtin")
        {
            return Some("hl-keyword");
        }
        if scope.starts_with("constant") {
            return Some("hl-number");
        }
        if scope.starts_with("entity.name") || scope.starts_with("support.type") {
            return Some("hl-type");
        }
    }
    None
}
