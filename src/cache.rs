use std::time::Duration;

use sha2::{Digest, Sha256};

use crate::{Error, MarkdownRenderer};

impl MarkdownRenderer {
    /// Content-addressed key including every output option and extension identity.
    /// TTL and store selection are deliberately not part of the key.
    #[must_use]
    pub fn cache_key(&self, markdown: &str) -> String {
        let mut hash = Sha256::new();
        hash.update(concat!(
            "spatie-markdown:",
            env!("CARGO_PKG_VERSION"),
            ":3:"
        ));
        hash.update([
            u8::from(self.highlight_code),
            u8::from(self.code_annotations),
            u8::from(self.render_anchors),
            u8::from(self.render_anchors_as_links),
            u8::from(self.raw_html == crate::RawHtml::Allow),
            u8::from(self.front_matter),
        ]);
        hash.update(self.options.bits().to_le_bytes());
        let theme = format!("{:?}", self.theme);
        hash.update((theme.len() as u64).to_le_bytes());
        hash.update(theme);
        hash.update((self.extensions.len() as u64).to_le_bytes());
        for (priority, extension) in &self.extensions {
            let key = extension.cache_key();
            hash.update(priority.to_le_bytes());
            hash.update((key.len() as u64).to_le_bytes());
            hash.update(key);
        }
        hash.update(markdown);
        format!("spatie-markdown:{}", hex::encode(hash.finalize()))
    }

    /// Render using an explicit native cache repository. Zero TTL bypasses reads and writes.
    ///
    /// # Errors
    /// Returns rendering errors and cache read/write errors, including corrupt values.
    ///
    /// # Panics
    /// A nonzero TTL requires an application context (a handler or `Application::scope`).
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
}
