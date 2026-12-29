//! Persistent list of recently opened Markdown documents.

use std::path::{Path, PathBuf};

fn recent_file_path() -> Option<PathBuf> {
    let base = if cfg!(target_os = "windows") {
        std::env::var_os("APPDATA").map(PathBuf::from)
    } else if cfg!(target_os = "macos") {
        std::env::var_os("HOME")
            .map(PathBuf::from)
            .map(|home| home.join("Library").join("Application Support"))
    } else {
        std::env::var_os("XDG_CONFIG_HOME")
            .map(PathBuf::from)
            .or_else(|| {
                std::env::var_os("HOME")
                    .map(PathBuf::from)
                    .map(|home| home.join(".config"))
            })
    };
    base.map(|directory| directory.join("Artemis").join("recent.json"))
}

pub fn load() -> Vec<PathBuf> {
    let Some(path) = recent_file_path() else {
        return Vec::new();
    };
    std::fs::read(&path)
        .ok()
        .and_then(|bytes| serde_json::from_slice(&bytes).ok())
        .unwrap_or_default()
}

pub fn record(path: &Path) {
    let Some(file) = recent_file_path() else {
        return;
    };
    let Some(directory) = file.parent() else {
        return;
    };
    let mut paths = load();
    paths.retain(|existing| existing != path);
    paths.insert(0, path.to_path_buf());
    paths.truncate(10);
    if std::fs::create_dir_all(directory).is_ok() {
        if let Ok(bytes) = serde_json::to_vec(&paths) {
            let temporary = file.with_extension("json.tmp");
            if std::fs::write(&temporary, bytes).is_ok() {
                if file.exists() {
                    let _ = std::fs::remove_file(&file);
                }
                let _ = std::fs::rename(temporary, file);
            }
        }
    }
}
