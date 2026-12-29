//! Artemis' document model.
//!
//! This module deliberately has no GPUI dependency. The UI edits a document;
//! it does not own the document's content or Markdown behaviour.

use std::io;
use std::path::{Path, PathBuf};

/// A single editable Markdown document.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Document {
    source: String,
    path: Option<PathBuf>,
    revision: u64,
    saved_revision: u64,
}

impl Default for Document {
    fn default() -> Self {
        Self::new("")
    }
}

impl Document {
    /// Creates a new, unsaved document from Markdown source.
    pub fn new(source: impl Into<String>) -> Self {
        Self {
            source: source.into(),
            path: None,
            revision: 0,
            saved_revision: 0,
        }
    }

    /// Restores a document from a recovery snapshot.
    pub fn restore(
        source: impl Into<String>,
        path: Option<PathBuf>,
        dirty: bool,
    ) -> Self {
        Self {
            source: source.into(),
            path,
            revision: u64::from(dirty),
            saved_revision: 0,
        }
    }

    /// Opens a UTF-8 Markdown file from disk.
    pub fn open(path: impl AsRef<Path>) -> io::Result<Self> {
        let path = path.as_ref();
        let source = std::fs::read_to_string(path)?;
        Ok(Self {
            source,
            path: Some(path.to_path_buf()),
            revision: 0,
            saved_revision: 0,
        })
    }

    /// Returns the exact Markdown source currently held by this document.
    pub fn source(&self) -> &str {
        &self.source
    }

    /// Returns the associated file path, if this document has been saved before.
    pub fn path(&self) -> Option<&Path> {
        self.path.as_deref()
    }

    /// Replaces the source. The revision advances only when content changes.
    pub fn set_source(&mut self, source: impl Into<String>) {
        let source = source.into();
        if source != self.source {
            self.source = source;
            self.revision = self.revision.wrapping_add(1);
        }
    }

    /// Saves to the document's current path.
    ///
    /// A new document has no path, so callers should use save_to to implement
    /// Save As and choose its first destination.
    pub fn save(&mut self) -> io::Result<()> {
        let path = self.path.clone().ok_or_else(|| {
            io::Error::new(io::ErrorKind::InvalidInput, "document has no file path")
        })?;
        self.write_to_path(&path)
    }

    /// Saves to a path and associates the document with that file.
    pub fn save_to(&mut self, path: impl AsRef<Path>) -> io::Result<()> {
        let path = path.as_ref();
        self.write_to_path(path)?;
        self.path = Some(path.to_path_buf());
        Ok(())
    }

    fn write_to_path(&mut self, path: &Path) -> io::Result<()> {
        std::fs::write(path, self.source.as_bytes())?;
        self.mark_saved();
        Ok(())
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

    /// Converts the current source using the Artemis Markdown V3 dialect.
    pub fn render_html(&self) -> String {
        crate::markdown::render(&self.source)
    }
}

#[cfg(test)]
mod tests {
    use super::Document;
    use std::time::{SystemTime, UNIX_EPOCH};

    fn temporary_file() -> std::path::PathBuf {
        let nonce = SystemTime::now()
            .duration_since(UNIX_EPOCH)
            .unwrap()
            .as_nanos();
        std::env::temp_dir().join(format!("artemis-document-{nonce}.md"))
    }

    #[test]
    fn new_document_starts_clean() {
        let document = Document::new("# Hello");
        assert!(!document.is_dirty());
        assert_eq!(document.revision(), 0);
        assert!(document.path().is_none());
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
    fn save_as_writes_utf8_and_associates_path() {
        let path = temporary_file();
        let mut document = Document::new("Hello, বাংলা!");
        document.set_source("Updated, বাংলা!");
        document.save_to(&path).unwrap();
        assert_eq!(std::fs::read_to_string(&path).unwrap(), "Updated, বাংলা!");
        assert_eq!(document.path(), Some(path.as_path()));
        assert!(!document.is_dirty());
        std::fs::remove_file(path).unwrap();
    }

    #[test]
    fn save_uses_associated_path() {
        let path = temporary_file();
        let mut document = Document::new("First");
        document.save_to(&path).unwrap();
        document.set_source("Second");
        document.save().unwrap();
        assert_eq!(std::fs::read_to_string(&path).unwrap(), "Second");
        assert!(!document.is_dirty());
        std::fs::remove_file(path).unwrap();
    }

    #[test]
    fn open_reads_file_as_clean_document() {
        let path = temporary_file();
        std::fs::write(&path, "# Opened\n\nবাংলা").unwrap();
        let document = Document::open(&path).unwrap();
        assert_eq!(document.source(), "# Opened\n\nবাংলা");
        assert_eq!(document.path(), Some(path.as_path()));
        assert!(!document.is_dirty());
        std::fs::remove_file(path).unwrap();
    }

    #[test]
    fn save_without_path_returns_invalid_input() {
        let mut document = Document::new("Unsaved");
        assert_eq!(
            document.save().unwrap_err().kind(),
            std::io::ErrorKind::InvalidInput
        );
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
