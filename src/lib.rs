#![doc = include_str!("../README.md")]

use std::{collections::HashSet, sync::LazyLock, time::Duration};

use html_escape::{encode_double_quoted_attribute, encode_text};
use pulldown_cmark::{CodeBlockKind, Event, Options, Parser, Tag, TagEnd, html};
use sha2::{Digest, Sha256};
use syntect::{
    easy::ScopeRegionIterator,
    parsing::{ParseState, ScopeStack, SyntaxDefinition, SyntaxSet},
    util::LinesWithEndings,
};

static SYNTAXES: LazyLock<Result<SyntaxSet, syntect::parsing::ParseSyntaxError>> =
    LazyLock::new(|| {
        let mut builder = SyntaxSet::load_defaults_newlines().into_builder();
        builder.add(SyntaxDefinition::load_from_str(
            include_str!("bash.sublime-syntax"),
            true,
            None,
        )?);
        Ok(builder.build())
    });

/// How source HTML is handled. Code is always escaped, regardless of this setting.
#[derive(Debug, Default, Clone, Copy, PartialEq, Eq)]
pub enum RawHtml {
    /// Escape source HTML and sanitize generated HTML, including unsafe link/image URLs.
    #[default]
    Escape,
    /// Pass source HTML and URLs through unchanged. Only use with trusted editorial content.
    /// This is not a sanitizer: scripts, event handlers and dangerous URLs may execute.
    Allow,
}

/// Rendering or framework cache failure. No failure is silently turned into cached HTML.
#[derive(Debug, thiserror::Error)]
pub enum Error {
    /// The bundled Bash syntax could not be loaded.
    #[error("Bundled Bash syntax failed: {0}")]
    Grammar(#[source] &'static syntect::parsing::ParseSyntaxError),
    /// A syntax grammar could not parse the code.
    #[error("Code highlighting failed: {0}")]
    Highlight(#[from] syntect::Error),
    /// The framework cache could not read or write a value.
    #[error("Markdown cache failed: {0}")]
    Cache(laravel::Error),
}

impl From<laravel::Error> for Error {
    fn from(error: laravel::Error) -> Self {
        Self::Cache(error)
    }
}

/// A reusable Markdown renderer. No cache or application context is needed by `to_html`.
///
/// Defaults: CommonMark, heading IDs, highlighting, escaped source HTML and safe URLs.
#[derive(Debug, Clone, PartialEq, Eq)]
#[must_use]
pub struct MarkdownRenderer {
    highlight_code: bool,
    render_anchors: bool,
    render_anchors_as_links: bool,
    github_flavored: bool,
    raw_html: RawHtml,
}

impl Default for MarkdownRenderer {
    fn default() -> Self {
        Self {
            highlight_code: true,
            render_anchors: true,
            render_anchors_as_links: false,
            github_flavored: false,
            raw_html: RawHtml::Escape,
        }
    }
}

impl MarkdownRenderer {
    /// Create a renderer with safe defaults.
    pub fn new() -> Self {
        Self::default()
    }

    /// Enable or disable syntax spans. Disabled code still receives escaped code markup.
    pub fn highlight_code(mut self, enabled: bool) -> Self {
        self.highlight_code = enabled;
        self
    }

    /// Enable or disable document-local, unique heading IDs.
    pub fn render_anchors(mut self, enabled: bool) -> Self {
        self.render_anchors = enabled;
        self
    }

    /// Add a `#` permalink inside each heading, after its contents. Requires heading IDs.
    pub fn render_anchors_as_links(mut self, enabled: bool) -> Self {
        self.render_anchors_as_links = enabled;
        self
    }

    /// Enable tables, strikethrough, task lists and footnotes.
    pub fn github_flavored(mut self, enabled: bool) -> Self {
        self.github_flavored = enabled;
        self
    }

    /// Choose the source HTML trust policy. `Allow` is for trusted authors only.
    pub fn raw_html(mut self, policy: RawHtml) -> Self {
        self.raw_html = policy;
        self
    }

    /// Render without caching. Fences never execute code or load external syntax files.
    ///
    /// # Errors
    /// Returns a highlighting error if a syntax grammar fails.
    pub fn to_html(&self, markdown: &str) -> Result<String, Error> {
        let options = if self.github_flavored {
            Options::ENABLE_TABLES
                | Options::ENABLE_STRIKETHROUGH
                | Options::ENABLE_TASKLISTS
                | Options::ENABLE_FOOTNOTES
        } else {
            Options::empty()
        };
        let mut parser = Parser::new_ext(markdown, options).peekable();
        let mut events = Vec::new();
        let mut ids = HashSet::new();

        while let Some(event) = parser.next() {
            match event {
                Event::Start(Tag::CodeBlock(kind)) => {
                    let mut code = String::new();
                    for event in parser.by_ref() {
                        match event {
                            Event::End(TagEnd::CodeBlock) => break,
                            Event::Text(text) => code.push_str(&text),
                            _ => {}
                        }
                    }
                    let language = match &kind {
                        CodeBlockKind::Fenced(info) => info.split_whitespace().next().unwrap_or(""),
                        CodeBlockKind::Indented => "",
                    };
                    events.push(Event::Html(self.code_html(&code, language)?.into()));
                }
                Event::Start(Tag::Heading { level, .. }) if self.render_anchors => {
                    let mut contents = Vec::new();
                    let mut text = String::new();
                    for event in parser.by_ref() {
                        match &event {
                            Event::End(TagEnd::Heading(_)) => break,
                            Event::Text(value) | Event::Code(value) => text.push_str(value),
                            Event::SoftBreak | Event::HardBreak => text.push(' '),
                            _ => {}
                        }
                        contents.push(self.source_event(event));
                    }
                    let slug = slug::slugify(text);
                    let base = if slug.is_empty() { "section" } else { &slug };
                    let mut id = base.to_owned();
                    let mut suffix = 2;
                    while !ids.insert(id.clone()) {
                        id = format!("{base}-{suffix}");
                        suffix += 1;
                    }
                    events.push(Event::Html(format!("<{level} id=\"{id}\">").into()));
                    events.extend(contents);
                    if self.render_anchors_as_links {
                        events.push(Event::Html(format!(
                            " <a class=\"heading-anchor\" href=\"#{id}\" aria-label=\"Link to this section\">#</a>"
                        ).into()));
                    }
                    events.push(Event::Html(format!("</{level}>\n").into()));
                }
                event => events.push(self.source_event(event)),
            }
        }

        let mut output = String::new();
        html::push_html(&mut output, events.into_iter());
        if self.raw_html == RawHtml::Escape {
            output = ammonia::Builder::default()
                .add_generic_attributes(&["id", "class", "data-lang", "aria-label"])
                .add_tags(&["input"])
                .add_tag_attributes("input", &["type", "checked", "disabled"])
                .clean(&output)
                .to_string();
        }
        Ok(output)
    }

    /// Content-addressed cache key, including every output option and a renderer version.
    /// Invalidate an individual cached render using the framework repository's `forget`.
    pub fn cache_key(&self, markdown: &str) -> String {
        let mut hash = Sha256::new();
        hash.update(concat!(
            "spatie-markdown:",
            env!("CARGO_PKG_VERSION"),
            ":1:"
        ));
        hash.update([
            u8::from(self.highlight_code),
            u8::from(self.render_anchors),
            u8::from(self.render_anchors_as_links),
            u8::from(self.github_flavored),
            u8::from(self.raw_html == RawHtml::Allow),
        ]);
        hash.update(markdown.as_bytes());
        format!("spatie-markdown:{}", hex::encode(hash.finalize()))
    }

    /// Render using an explicit framework cache store and TTL. Zero TTL bypasses caching.
    /// Resolve the default or named store in the application, not in a hidden global here.
    ///
    /// # Errors
    /// Returns rendering errors and cache read/write errors, including corrupt cached values.
    ///
    /// # Panics
    /// Nonzero TTL requires the framework application context (`Application::scope` or a handler).
    pub async fn to_html_cached(
        &self,
        markdown: &str,
        cache: &laravel::cache::Repository,
        ttl: Duration,
    ) -> Result<String, Error> {
        if ttl.is_zero() {
            return self.to_html(markdown);
        }
        let key = self.cache_key(markdown);
        if let Some(html) = cache.get(&key).await? {
            return Ok(html);
        }
        let html = self.to_html(markdown)?;
        cache.put(&key, &html, ttl).await?;
        Ok(html)
    }

    fn source_event<'a>(&self, event: Event<'a>) -> Event<'a> {
        match event {
            Event::Html(text) | Event::InlineHtml(text) if self.raw_html == RawHtml::Escape => {
                Event::Text(text)
            }
            event => event,
        }
    }

    fn code_html(&self, code: &str, language: &str) -> Result<String, Error> {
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
            "<pre><code>".to_owned()
        } else {
            let language = encode_double_quoted_attribute(language);
            format!("<pre><code class=\"language-{language}\" data-lang=\"{language}\">")
        };
        let syntaxes = if self.highlight_code {
            Some(SYNTAXES.as_ref().map_err(Error::Grammar)?)
        } else {
            None
        };
        let syntax = syntaxes.and_then(|syntaxes| {
            if language == "bash" {
                syntaxes.find_syntax_by_name("Blog Bash")
            } else {
                syntaxes.find_syntax_by_token(language)
            }
        });
        if let Some((syntaxes, syntax)) = syntaxes.zip(syntax) {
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
            for line in LinesWithEndings::from(code) {
                let operations = parser
                    .parse_line(line, syntaxes)
                    .map_err(syntect::Error::from)?;
                for (text, operation) in ScopeRegionIterator::new(&operations, line) {
                    stack.apply(operation).map_err(syntect::Error::from)?;
                    if text.is_empty() {
                        continue;
                    }
                    let class = token_class(&stack);
                    if let Some(class) = class {
                        output.push_str(&format!(
                            "<span class=\"{class}\">{}</span>",
                            encode_text(text)
                        ));
                    } else {
                        output.push_str(&encode_text(text));
                    }
                }
            }
        } else {
            output.push_str(&encode_text(code));
        }
        output.push_str("</code></pre>\n");
        Ok(output)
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

#[cfg(doctest)]
mod guide {
    include!(concat!(env!("OUT_DIR"), "/documentation.rs"));
}
