//! Artemis' document model.
//!
//! This module deliberately has no GPUI dependency. The UI edits a document;
//! it does not own the document's content or Markdown behaviour.

use comrak::{Options, markdown_to_html};

/// A single editable Markdown document.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Document {
    source: String,
    revision: u64,
    saved_revision: u64,
}

impl Default for Document {
    fn default() -> Self {
        Self::new("")
    }
}

impl Document {
    /// Creates a document from Markdown source.
    pub fn new(source: impl Into<String>) -> Self {
        Self {
            source: source.into(),
            revision: 0,
            saved_revision: 0,
        }
    }

    /// Returns the exact Markdown source currently held by this document.
    pub fn source(&self) -> &str {
        &self.source
    }

    /// Replaces the source. The revision advances only when content changes.
    pub fn set_source(&mut self, source: impl Into<String>) {
        let source = source.into();
        if source != self.source {
            self.source = source;
            self.revision = self.revision.wrapping_add(1);
        }
    }

    /// Marks the current revision as saved.
    pub fn mark_saved(&mut self) {
        self.saved_revision = self.revision;
    }

    /// Whether the document has edits that have not been marked as saved.
    pub fn is_dirty(&self) -> bool {
        self.revision != self.saved_revision
    }

    /// Monotonically advances when the source changes.
    pub fn revision(&self) -> u64 {
        self.revision
    }

    /// Number of Unicode scalar values in the source.
    pub fn character_count(&self) -> usize {
        self.source.chars().count()
    }

    /// Number of whitespace-separated words in the source.
    pub fn word_count(&self) -> usize {
        self.source.split_whitespace().count()
    }

    /// Number of source lines. An empty document contains one empty line.
    pub fn line_count(&self) -> usize {
        self.source.lines().count().max(1)
    }

    /// Converts the current Markdown source to HTML using Comrak's CommonMark
    /// implementation. Artemis-specific syntax will be layered on this parser.
    pub fn render_html(&self) -> String {
        markdown_to_html(&self.source, &Options::default())
    }
}

#[cfg(test)]
mod tests {
    use super::Document;

    #[test]
    fn new_document_starts_clean() {
        let document = Document::new("# Hello");
        assert!(!document.is_dirty());
        assert_eq!(document.revision(), 0);
    }

    #[test]
    fn changing_source_marks_document_dirty() {
        let mut document = Document::new("Hello");
        document.set_source("Hello, Artemis");
        assert!(document.is_dirty());
        assert_eq!(document.revision(), 1);
    }

    #[test]
    fn setting_identical_source_does_not_advance_revision() {
        let mut document = Document::new("Same");
        document.set_source("Same");
        assert_eq!(document.revision(), 0);
        assert!(!document.is_dirty());
    }

    #[test]
    fn saving_clears_dirty_state() {
        let mut document = Document::new("Before");
        document.set_source("After");
        document.mark_saved();
        assert!(!document.is_dirty());
    }

    #[test]
    fn counts_unicode_and_lines() {
        let document = Document::new("Hello world\nবাংলা লেখা");
        assert_eq!(document.word_count(), 4);
        assert_eq!(document.character_count(), 22);
        assert_eq!(document.line_count(), 2);
    }

    #[test]
    fn markdown_is_rendered_to_html() {
        let document = Document::new("# Artemis");
        assert!(document.render_html().contains("<h1>Artemis</h1>"));
    }
}
