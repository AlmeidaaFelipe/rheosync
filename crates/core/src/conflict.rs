//! Arquivos em conflito (`nome.ext.conflictN`) e como resolvê-los sem apagar nada.

use crate::trash;
use serde::Serialize;
use std::{
    collections::BTreeMap,
    fs, io,
    path::Path,
    time::{SystemTime, UNIX_EPOCH},
};

#[derive(Debug, Clone, PartialEq, Serialize)]
pub struct Version {
    /// Relativo à pasta, com `/`.
    pub path: String,
    /// `current` (nome original), `local`, `remote` ou `copy`.
    pub kind: &'static str,
    pub size: u64,
    /// Segundos desde 1970.
    pub modified: u64,
}

#[derive(Debug, Clone, PartialEq, Serialize)]
pub struct Group {
    pub original: String,
    pub versions: Vec<Version>,
}

/// `a.txt.conflict2` → (`a.txt`, 2).
fn split(name: &str) -> Option<(&str, u32)> {
    let (base, n) = name.rsplit_once(".conflict")?;
    let n = n.parse().ok()?;
    (!base.is_empty() && !base.ends_with('/')).then_some((base, n))
}

fn version(root: &Path, rel: String, kind: &'static str) -> Option<Version> {
    let m = fs::metadata(root.join(&rel)).ok().filter(|m| m.is_file())?;
    let modified = m.modified().ok()?.duration_since(UNIX_EPOCH).map_or(0, |d| d.as_secs());
    Some(Version { path: rel, kind, size: m.len(), modified })
}

fn walk(root: &Path, dir: &Path, ignored: &dyn Fn(&Path) -> bool, found: &mut BTreeMap<String, Vec<(u32, String)>>) {
    for entry in fs::read_dir(dir).into_iter().flatten().flatten() {
        let path = entry.path();
        let Ok(rel) = path.strip_prefix(root) else { continue };
        // file_type não segue links: um atalho em ciclo não prende a varredura.
        match entry.file_type() {
            Ok(t) if t.is_dir() && !ignored(rel) => walk(root, &path, ignored, found),
            Ok(t) if t.is_file() => {
                let rel = rel.to_string_lossy().replace('\\', "/");
                if let Some((base, n)) = split(&rel) {
                    if !ignored(Path::new(base)) {
                        found.entry(base.to_string()).or_default().push((n, rel.clone()));
                    }
                }
            }
            _ => {}
        }
    }
}

pub fn scan(root: &Path, ignored: &dyn Fn(&Path) -> bool) -> Vec<Group> {
    let mut found = BTreeMap::new();
    walk(root, root, ignored, &mut found);
    found
        .into_iter()
        .map(|(original, mut copies)| {
            copies.sort();
            let current = version(root, original.clone(), "current");
            // Sem vencedor o original some e 1 = local, 2 = remoto.
            let sided = current.is_none();
            let copies = copies.into_iter().filter_map(|(n, rel)| {
                let kind = match (sided, n) {
                    (true, 1) => "local",
                    (true, 2) => "remote",
                    _ => "copy",
                };
                version(root, rel, kind)
            });
            Group { versions: current.into_iter().chain(copies).collect(), original }
        })
        .collect()
}

/// `keep = Some(versão)` fica com ela no nome original e manda as outras pra
/// lixeira; `None` mantém todas, renomeando as cópias para `nome (conflict N).ext`.
pub fn resolve(
    root: &Path,
    original: &str,
    keep: Option<&str>,
    trash_dir: &Path,
    now: SystemTime,
) -> io::Result<()> {
    let invalid = |m: &str| io::Error::new(io::ErrorKind::InvalidInput, m.to_string());
    // Só mexe em arquivos que a varredura encontrou: nada vindo do frontend
    // vira caminho direto.
    let group = scan(root, &|_| false)
        .into_iter()
        .find(|g| g.original == original)
        .ok_or_else(|| invalid("conflict not found"))?;
    match keep {
        Some(keep) => {
            if !group.versions.iter().any(|v| v.path == keep) {
                return Err(invalid("version not found"));
            }
            for v in group.versions.iter().filter(|v| v.path != keep) {
                trash::stash(&root.join(&v.path), trash_dir, now)?;
            }
            if keep != original {
                fs::rename(root.join(keep), root.join(original))?;
            }
        }
        None => {
            for v in group.versions.iter().filter(|v| v.path != original) {
                let Some((base, n)) = split(&v.path) else { continue };
                let base = Path::new(base);
                let stem = base.file_stem().map(|s| s.to_string_lossy().into_owned()).unwrap_or_default();
                let ext = base.extension().map(|e| format!(".{}", e.to_string_lossy())).unwrap_or_default();
                let mut label = format!("{stem} (conflict {n}){ext}");
                let mut dest = root.join(base).with_file_name(&label);
                let mut i = 2;
                while dest.exists() {
                    label = format!("{stem} (conflict {n}-{i}){ext}");
                    dest = root.join(base).with_file_name(&label);
                    i += 1;
                }
                fs::rename(root.join(&v.path), dest)?;
            }
        }
    }
    Ok(())
}

#[cfg(test)]
mod tests {
    use super::*;

    fn setup() -> tempfile::TempDir {
        let d = tempfile::tempdir().unwrap();
        fs::create_dir_all(d.path().join("sub")).unwrap();
        fs::write(d.path().join("sub/a.txt.conflict1"), "local").unwrap();
        fs::write(d.path().join("sub/a.txt.conflict2"), "remote!").unwrap();
        fs::write(d.path().join("b.conflictx"), "not one").unwrap();
        d
    }

    #[test]
    fn scan_groups_and_labels_sides() {
        let d = setup();
        let g = scan(d.path(), &|_| false);
        assert_eq!(g.len(), 1);
        assert_eq!(g[0].original, "sub/a.txt");
        let kinds: Vec<_> = g[0].versions.iter().map(|v| v.kind).collect();
        assert_eq!(kinds, ["local", "remote"]);
        assert!(scan(d.path(), &|p| p.starts_with("sub")).is_empty());
    }

    #[test]
    fn keeping_one_trashes_the_other() {
        let d = setup();
        let trash = d.path().join("trash");
        resolve(d.path(), "sub/a.txt", Some("sub/a.txt.conflict2"), &trash, SystemTime::now()).unwrap();
        assert_eq!(fs::read_to_string(d.path().join("sub/a.txt")).unwrap(), "remote!");
        assert!(!d.path().join("sub/a.txt.conflict1").exists());
        assert_eq!(fs::read_dir(trash).unwrap().count(), 1);
    }

    #[test]
    fn keeping_both_renames_and_unknown_names_are_rejected() {
        let d = setup();
        let trash = d.path().join("trash");
        let now = SystemTime::now();
        assert!(resolve(d.path(), "../x", None, &trash, now).is_err());
        assert!(resolve(d.path(), "sub/a.txt", Some("b.conflictx"), &trash, now).is_err());
        resolve(d.path(), "sub/a.txt", None, &trash, now).unwrap();
        assert!(d.path().join("sub/a (conflict 1).txt").exists());
        assert!(d.path().join("sub/a (conflict 2).txt").exists());
        assert!(scan(d.path(), &|_| false).is_empty());
    }
}
