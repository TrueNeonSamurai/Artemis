//! Crash-recovery snapshots for open Artemis documents.

use serde::{Deserialize, Serialize};
use std::io;
use std::path::PathBuf;

#[derive(Debug, Clone, Serialize, Deserialize, PartialEq, Eq)]
pub struct SessionDocument {
    pub title: String,
    pub source: String,
    pub path: Option<PathBuf>,
    pub dirty: bool,
}

#[derive(Debug, Clone, Serialize, Deserialize, PartialEq, Eq)]
pub struct SessionSnapshot {
    pub active_document: usize,
    pub documents: Vec<SessionDocument>,
}

impl SessionSnapshot {
    pub fn new(active_document: usize, documents: Vec<SessionDocument>) -> Self {
        Self {
            active_document: active_document.min(documents.len().saturating_sub(1)),
            documents,
        }
    }
}

pub fn session_file_path() -> Option<PathBuf> {
    #[cfg(target_os = "windows")]
    let base = std::env::var_os("APPDATA").map(PathBuf::from);

    #[cfg(target_os = "macos")]
    let base = std::env::var_os("HOME")
        .map(PathBuf::from)
        .map(|home| home.join("Library").join("Application Support"));

    #[cfg(all(not(target_os = "windows"), not(target_os = "macos")))]
    let base = std::env::var_os("XDG_CONFIG_HOME")
        .map(PathBuf::from)
        .or_else(|| {
            std::env::var_os("HOME")
                .map(PathBuf::from)
                .map(|home| home.join(".config"))
        });

    base.map(|directory| directory.join("Artemis").join("session.json"))
}

pub fn save(snapshot: &SessionSnapshot) -> io::Result<()> {
    let path = session_file_path().ok_or_else(|| {
        io::Error::new(
            io::ErrorKind::NotFound,
            "could not locate the user config directory",
        )
    })?;
    let directory = path
        .parent()
        .ok_or_else(|| io::Error::new(io::ErrorKind::InvalidInput, "invalid session file path"))?;
    std::fs::create_dir_all(directory)?;

    let bytes = serde_json::to_vec(snapshot)
        .map_err(|error| io::Error::new(io::ErrorKind::InvalidData, error))?;
    let temporary = path.with_extension("json.tmp");
    std::fs::write(&temporary, bytes)?;

    if path.exists() {
        std::fs::remove_file(&path)?;
    }
    std::fs::rename(temporary, path)
}

pub fn load() -> io::Result<Option<SessionSnapshot>> {
    let Some(path) = session_file_path() else {
        return Ok(None);
    };
    if !path.exists() {
        return Ok(None);
    }

    let bytes = std::fs::read(path)?;
    let snapshot = serde_json::from_slice(&bytes)
        .map_err(|error| io::Error::new(io::ErrorKind::InvalidData, error))?;
    Ok(Some(snapshot))
}

pub fn clear() -> io::Result<()> {
    let Some(path) = session_file_path() else {
        return Ok(());
    };
    match std::fs::remove_file(path) {
        Ok(()) => Ok(()),
        Err(error) if error.kind() == io::ErrorKind::NotFound => Ok(()),
        Err(error) => Err(error),
    }
}

#[cfg(test)]
mod tests {
    use super::{SessionDocument, SessionSnapshot};

    #[test]
    fn snapshot_keeps_document_content_and_active_index() {
        let documents = vec![
            SessionDocument {
                title: "Notes.md".into(),
                source: "# Notes".into(),
                path: None,
                dirty: true,
            },
            SessionDocument {
                title: "Draft.md".into(),
                source: "Unsaved draft".into(),
                path: Some("draft.md".into()),
                dirty: true,
            },
        ];

        let snapshot = SessionSnapshot::new(1, documents.clone());
        assert_eq!(snapshot.active_document, 1);
        assert_eq!(snapshot.documents, documents);
    }

    #[test]
    fn snapshot_clamps_active_index() {
        let snapshot = SessionSnapshot::new(
            99,
            vec![SessionDocument {
                title: "Only.md".into(),
                source: String::new(),
                path: None,
                dirty: false,
            }],
        );
        assert_eq!(snapshot.active_document, 0);
    }

    #[test]
    fn empty_snapshot_uses_zero_active_index() {
        let snapshot = SessionSnapshot::new(99, Vec::new());
        assert_eq!(snapshot.active_document, 0);
    }
}
