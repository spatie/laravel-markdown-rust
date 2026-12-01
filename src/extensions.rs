use std::fmt::Debug;

use pulldown_cmark::{Event, Options};

use crate::Error;

/// A caller-owned parser/renderer extension over `CommonMark`'s typed event stream.
///
/// Extensions run in descending priority, before built-in heading and code rendering.
/// Replace a block or inline sequence with `Event::Html` to customize its renderer;
/// transform `Event::Text` to implement custom inline syntax. Source HTML has already
/// been escaped in safe mode. Generated HTML is sanitized after all extensions run.
pub trait Extension: Debug + Send + Sync {
    /// Stable identity including all output-affecting extension settings and its version.
    /// Change this when output changes, so shared caches cannot reuse stale output.
    fn cache_key(&self) -> String;

    /// Additional native parser options, such as tables or footnotes.
    fn options(&self) -> Options {
        Options::empty()
    }

    /// Transform parsed events without executing code or fetching remote content.
    ///
    /// # Errors
    /// Return an error when the extension cannot process the document.
    fn transform(&self, events: Vec<Event<'static>>) -> Result<Vec<Event<'static>>, Error> {
        Ok(events)
    }
}
