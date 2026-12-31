//! Small, selection-safe Markdown source formatting helpers.

use std::ops::Range;

/// The replacement text and the inner selection to restore after inserting it.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct WrappedSelection {
    pub replacement: String,
    pub selection: Range<usize>,
}

/// Wraps a UTF-8 byte range with Markdown markers.
///
/// The returned selection points to the original selected text inside the replacement.
/// For an empty selection, it is a caret positioned between the markers.
pub fn wrap_selection(
    source: &str,
    selected_range: Range<usize>,
    prefix: &str,
    suffix: &str,
) -> Option<WrappedSelection> {
    let selected = source.get(selected_range)?;
    let mut replacement = String::with_capacity(prefix.len() + selected.len() + suffix.len());
    replacement.push_str(prefix);
    let selection_start = prefix.len();
    replacement.push_str(selected);
    let selection_end = selection_start + selected.len();
    replacement.push_str(suffix);

    Some(WrappedSelection {
        replacement,
        selection: selection_start..selection_end,
    })
}

#[cfg(test)]
mod tests {
    use super::{WrappedSelection, wrap_selection};

    #[test]
    fn wraps_selected_text_and_preserves_its_selection() {
        assert_eq!(
            wrap_selection("Hello world", 6..11, "**", "**"),
            Some(WrappedSelection {
                replacement: "**world**".to_string(),
                selection: 2..7,
            })
        );
    }

    #[test]
    fn empty_selection_places_caret_between_markers() {
        assert_eq!(
            wrap_selection("Hello", 5..5, "`", "`"),
            Some(WrappedSelection {
                replacement: "``".to_string(),
                selection: 1..1,
            })
        );
    }

    #[test]
    fn wrapping_unicode_selection_uses_utf8_byte_offsets() {
        assert_eq!(
            wrap_selection("Hi 世界", 3..9, "[", "](url)"),
            Some(WrappedSelection {
                replacement: "[世界](url)".to_string(),
                selection: 1..7,
            })
        );
    }

    #[test]
    fn invalid_or_non_boundary_ranges_are_rejected() {
        assert_eq!(wrap_selection("Hello", 2..99, "**", "**"), None);
        assert_eq!(wrap_selection("世界", 1..3, "**", "**"), None);
    }
}
