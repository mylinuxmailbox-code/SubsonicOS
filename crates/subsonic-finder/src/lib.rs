//! Core filesystem operations for Subsonic Finder (zero external dependencies).

use std::fs;
use std::io;
use std::path::{Path, PathBuf};

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct FileEntry {
    pub name: String,
    pub path: PathBuf,
    pub is_dir: bool,
    pub size_bytes: u64,
    pub readonly: bool,
}

/// Read directory contents sorted folders-first, case-insensitive.
pub fn list_directory(dir: &Path, show_hidden: bool) -> io::Result<Vec<FileEntry>> {
    let mut entries = Vec::new();
    for item in fs::read_dir(dir)? {
        let item = item?;
        let name = item.file_name().to_string_lossy().to_string();
        if !show_hidden && name.starts_with('.') {
            continue;
        }
        let meta = item.metadata()?;
        entries.push(FileEntry {
            name,
            path: item.path(),
            is_dir: meta.is_dir(),
            size_bytes: meta.len(),
            readonly: meta.permissions().readonly(),
        });
    }
    entries.sort_by(|a, b| {
        b.is_dir
            .cmp(&a.is_dir)
            .then_with(|| a.name.to_lowercase().cmp(&b.name.to_lowercase()))
    });
    Ok(entries)
}

pub fn filter_entries<'a>(entries: &'a [FileEntry], query: &str) -> Vec<&'a FileEntry> {
    let q = query.trim().to_lowercase();
    if q.is_empty() {
        return entries.iter().collect();
    }
    entries
        .iter()
        .filter(|e| e.name.to_lowercase().contains(&q))
        .collect()
}

pub fn rename_entry(from: &Path, to: &Path) -> io::Result<()> {
    fs::rename(from, to)
}

pub fn create_folder(path: &Path) -> io::Result<()> {
    fs::create_dir_all(path)
}

pub fn remove_entry(path: &Path) -> io::Result<()> {
    if path.is_dir() {
        fs::remove_dir_all(path)
    } else {
        fs::remove_file(path)
    }
}

pub fn format_size(bytes: u64) -> String {
    const KB: u64 = 1024;
    const MB: u64 = KB * 1024;
    const GB: u64 = MB * 1024;
    if bytes >= GB {
        format!("{:.1} GB", bytes as f64 / GB as f64)
    } else if bytes >= MB {
        format!("{:.1} MB", bytes as f64 / MB as f64)
    } else if bytes >= KB {
        format!("{:.1} KB", bytes as f64 / KB as f64)
    } else {
        format!("{bytes} B")
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn lists_sorts_filters_and_removes() {
        let dir = std::env::temp_dir().join(format!("subsonic-finder-test-{}", std::process::id()));
        let _ = fs::remove_dir_all(&dir);
        create_folder(&dir.join("beta")).unwrap();
        fs::write(dir.join("alpha.txt"), b"hello").unwrap();
        fs::write(dir.join(".hidden"), b"secret").unwrap();

        let visible = list_directory(&dir, false).unwrap();
        assert_eq!(visible.len(), 2);
        assert!(visible[0].is_dir);
        assert_eq!(visible[0].name, "beta");
        assert_eq!(visible[1].name, "alpha.txt");
        assert_eq!(filter_entries(&visible, "alp").len(), 1);

        let all = list_directory(&dir, true).unwrap();
        assert_eq!(all.len(), 3);

        rename_entry(&dir.join("alpha.txt"), &dir.join("gamma.txt")).unwrap();
        assert!(dir.join("gamma.txt").exists());

        remove_entry(&dir).unwrap();
        assert!(!dir.exists());
    }

    #[test]
    fn formats_human_sizes() {
        assert_eq!(format_size(512), "512 B");
        assert_eq!(format_size(2048), "2.0 KB");
        assert_eq!(format_size(3 * 1024 * 1024), "3.0 MB");
    }
}
