//! Histórico das últimas sincronizações (uma linha JSON por rodada).

use serde::{Deserialize, Serialize};
use std::{fs, io, path::Path};

const MAX_ENTRIES: usize = 500;

#[derive(Debug, Clone, Default, PartialEq, Serialize, Deserialize)]
#[serde(default)]
pub struct Entry {
    /// RFC 3339.
    pub time: String,
    pub folder: String,
    pub ok: bool,
    pub transferred: u64,
    pub deleted: u64,
    pub errors: u64,
    pub conflicts: u64,
    pub bytes: u64,
    pub seconds: u64,
    pub message: String,
}

pub fn append(path: &Path, entry: &Entry) -> io::Result<()> {
    let old = fs::read_to_string(path).unwrap_or_default();
    let mut lines: Vec<&str> = old.lines().collect();
    let new = serde_json::to_string(entry).map_err(io::Error::other)?;
    lines.push(&new);
    let from = lines.len().saturating_sub(MAX_ENTRIES);
    if let Some(dir) = path.parent() {
        fs::create_dir_all(dir)?;
    }
    fs::write(path, lines[from..].join("\n") + "\n")
}

/// Mais recentes primeiro; linha corrompida é ignorada.
pub fn read(path: &Path, limit: usize) -> Vec<Entry> {
    fs::read_to_string(path)
        .unwrap_or_default()
        .lines()
        .rev()
        .filter_map(|l| serde_json::from_str(l).ok())
        .take(limit)
        .collect()
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn appends_caps_and_reads_newest_first() {
        let d = tempfile::tempdir().unwrap();
        let p = d.path().join("h.jsonl");
        for i in 0..MAX_ENTRIES + 3 {
            append(&p, &Entry { transferred: i as u64, ..Entry::default() }).unwrap();
        }
        let all = read(&p, 10_000);
        assert_eq!(all.len(), MAX_ENTRIES);
        assert_eq!(all[0].transferred, (MAX_ENTRIES + 2) as u64);
        assert_eq!(read(&p, 2).len(), 2);
    }
}
