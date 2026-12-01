use std::{collections::HashSet, sync::Arc};

use pulldown_cmark::{CodeBlockKind, Event, Options, Parser, Tag, TagEnd, html};

use crate::{Error, Extension, HighlightTheme, RawHtml, RenderedContent, document, highlighting};

/// Reusable, caller-owned renderer with safe defaults and no implicit application context.
#[derive(Debug, Clone)]
#[must_use]
#[expect(
    clippy::struct_excessive_bools,
    reason = "Independent rendering options are not mutually exclusive states"
)]
pub struct MarkdownRenderer {
    pub(crate) highlight_code: bool,
    pub(crate) code_annotations: bool,
    pub(crate) render_anchors: bool,
    pub(crate) render_anchors_as_links: bool,
    pub(crate) options: Options,
    pub(crate) raw_html: RawHtml,
    pub(crate) front_matter: bool,
    pub(crate) theme: HighlightTheme,
    pub(crate) extensions: Vec<(i32, Arc<dyn Extension>)>,
}

impl Default for MarkdownRenderer {
    fn default() -> Self {
        Self {
            highlight_code: true,
            code_annotations: false,
            render_anchors: true,
            render_anchors_as_links: false,
            options: Options::empty(),
            raw_html: RawHtml::Escape,
            front_matter: false,
            theme: HighlightTheme::default(),
            extensions: Vec::new(),
        }
    }
}

impl MarkdownRenderer {
    /// Create a renderer with safe defaults.
    pub fn new() -> Self {
        Self::default()
    }

    /// Enable syntax highlighting. Disabled code remains escaped.
    pub fn highlight_code(mut self, enabled: bool) -> Self {
        self.highlight_code = enabled;
        self
    }

    /// Interpret fence highlight/focus ranges and `+ ` / `- ` line markers.
    /// Disabled by default to preserve literal code text. Requires highlighting enabled.
    pub fn code_annotations(mut self, enabled: bool) -> Self {
        self.code_annotations = enabled;
        self
    }

    /// Select class-based output, a named theme, or simultaneous light/dark themes.
    pub fn highlight_theme(mut self, theme: HighlightTheme) -> Self {
        self.theme = theme;
        self
    }

    /// Enable document-local, unique heading IDs.
    pub fn render_anchors(mut self, enabled: bool) -> Self {
        self.render_anchors = enabled;
        self
    }

    /// Append a permalink inside each heading. Requires heading IDs.
    pub fn render_anchors_as_links(mut self, enabled: bool) -> Self {
        self.render_anchors_as_links = enabled;
        self
    }

    /// Enable tables, strikethrough, task lists and footnotes together.
    pub fn github_flavored(mut self, enabled: bool) -> Self {
        self.options.set(
            Options::ENABLE_TABLES
                | Options::ENABLE_STRIKETHROUGH
                | Options::ENABLE_TASKLISTS
                | Options::ENABLE_FOOTNOTES,
            enabled,
        );
        self
    }

    /// Replace native `CommonMark` parser options. Extensions may add further options.
    pub fn commonmark_options(mut self, options: Options) -> Self {
        self.options = options;
        self
    }

    /// Choose the source HTML trust policy. `Allow` is for trusted authors only.
    pub fn raw_html(mut self, policy: RawHtml) -> Self {
        self.raw_html = policy;
        self
    }

    /// Parse an opening YAML header and expose it through `convert_to_html`.
    pub fn front_matter(mut self, enabled: bool) -> Self {
        self.front_matter = enabled;
        self
    }

    /// Add a custom parser or block/inline renderer. Equal priorities keep insertion order.
    pub fn add_extension(mut self, priority: i32, extension: impl Extension + 'static) -> Self {
        self.extensions.push((priority, Arc::new(extension)));
        self.extensions
            .sort_by_key(|entry| std::cmp::Reverse(entry.0));
        self
    }

    /// Render an HTML fragment without caching or framework context.
    ///
    /// # Errors
    /// Returns front matter, extension, or highlighting errors.
    pub fn to_html(&self, markdown: &str) -> Result<String, Error> {
        Ok(self.convert_to_html(markdown)?.html)
    }

    /// Render HTML and retain YAML metadata when front matter is enabled.
    ///
    /// # Errors
    /// Returns front matter, extension, or highlighting errors.
    pub fn convert_to_html(&self, markdown: &str) -> Result<RenderedContent, Error> {
        let (markdown, front_matter) = if self.front_matter {
            document::split(markdown)?
        } else {
            (markdown, None)
        };
        let options = self
            .extensions
            .iter()
            .fold(self.options, |options, (_, extension)| {
                options | extension.options()
            });
        let mut image_depth = 0;
        let parsed = Parser::new_ext(markdown, options).map(|event| match event {
            Event::Start(Tag::Image { .. }) => {
                image_depth += 1;
                event
            }
            Event::End(TagEnd::Image) => {
                image_depth -= 1;
                event
            }
            Event::InlineHtml(text) if self.raw_html == RawHtml::Escape && image_depth == 0 => {
                // Keep tags distinct from visible text when deriving heading IDs.
                // Image descriptions are already escaped by the HTML writer.
                Event::InlineHtml(html_escape::encode_text(&text).into_owned().into())
            }
            Event::Html(text) if self.raw_html == RawHtml::Escape => Event::Text(text),
            event => event,
        });
        let mut output = if self.extensions.is_empty() {
            self.render_events(parsed)?
        } else {
            let mut events = parsed.map(Event::into_static).collect();
            for (_, extension) in &self.extensions {
                events = extension.transform(events)?;
            }
            self.render_events(events.into_iter())?
        };
        if self.raw_html == RawHtml::Escape {
            output = ammonia::Builder::default()
                .add_generic_attributes(&["id", "class", "data-lang", "aria-label", "style"])
                .add_tags(&["input"])
                .add_tag_attributes("input", &["type", "checked", "disabled"])
                .clean(&output)
                .to_string();
        }
        Ok(RenderedContent {
            html: output,
            front_matter,
        })
    }

    fn render_events<'a>(
        &self,
        mut parser: impl Iterator<Item = Event<'a>>,
    ) -> Result<String, Error> {
        let mut events = Vec::new();
        let mut ids = HashSet::new();
        while let Some(event) = parser.next() {
            match event {
                Event::Start(Tag::CodeBlock(kind)) => {
                    events.push(Event::Html(
                        self.render_code_block(&kind, &mut parser)?.into(),
                    ));
                }
                Event::Start(Tag::Heading {
                    level,
                    id,
                    classes,
                    attrs,
                }) if self.render_anchors => {
                    let mut contents = Vec::new();
                    let mut text = String::new();
                    for event in parser.by_ref() {
                        match &event {
                            Event::End(TagEnd::Heading(_)) => break,
                            Event::Text(value) | Event::Code(value) => text.push_str(value),
                            Event::SoftBreak | Event::HardBreak => text.push(' '),
                            _ => {}
                        }
                        contents.push(event);
                    }
                    let slug = id.map_or_else(|| slug::slugify(text), |id| id.to_string());
                    let base = if slug.is_empty() { "section" } else { &slug };
                    let mut id = base.to_owned();
                    let mut suffix = 2;
                    while !ids.insert(id.clone()) {
                        id = format!("{base}-{suffix}");
                        suffix += 1;
                    }
                    events.push(Event::Start(Tag::Heading {
                        level,
                        id: Some(id.clone().into()),
                        classes,
                        attrs,
                    }));
                    events.extend(contents);
                    if self.render_anchors_as_links {
                        let id = html_escape::encode_double_quoted_attribute(&id);
                        events.push(Event::Html(format!(" <a class=\"heading-anchor\" href=\"#{id}\" aria-label=\"Link to this section\">#</a>").into()));
                    }
                    events.push(Event::End(TagEnd::Heading(level)));
                }
                event => events.push(event),
            }
        }
        let mut output = String::new();
        html::push_html(&mut output, events.into_iter());
        Ok(output)
    }

    fn render_code_block<'a>(
        &self,
        kind: &CodeBlockKind<'_>,
        parser: &mut impl Iterator<Item = Event<'a>>,
    ) -> Result<String, Error> {
        let mut code = String::new();
        for event in parser.by_ref() {
            match event {
                Event::End(TagEnd::CodeBlock) => break,
                Event::Text(text) => code.push_str(&text),
                _ => {}
            }
        }
        let language = match kind {
            CodeBlockKind::Fenced(info) => info.as_ref(),
            CodeBlockKind::Indented => "",
        };
        highlighting::code_html(
            &code,
            language,
            self.highlight_code,
            &self.theme,
            self.code_annotations,
        )
    }
}
