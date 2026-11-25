//! Lixeira local oculta (SDD 6.4).

use std::{
    fs, io,
    path::{Path, PathBuf},
    time::{Duration, SystemTime},
};

/// Move `file` para `trash_dir` com sufixo de timestamp (evita colisão).
pub fn stash(file: &Path, trash_dir: &Path, now: SystemTime) -> io::Result<PathBuf> {
    fs::create_dir_all(trash_dir)?;
    let secs = now
        .duration_since(SystemTime::UNIX_EPOCH)
        .map_or(0, |d| d.as_secs());
    let name = file
        .file_name()
        .map(|n| n.to_string_lossy().into_owned())
        .unwrap_or_default();
    let dest = trash_dir.join(format!("{name}.{secs}"));
    fs::rename(file, &dest).or_else(|_| fs::copy(file, &dest).and_then(|_| fs::remove_file(file)))?;
    Ok(dest)
}

/// Remove itens mais antigos que `max_age_days`. Retorna quantos removeu.
pub fn purge(trash_dir: &Path, max_age_days: u32, now: SystemTime) -> io::Result<usize> {
    let limit = Duration::from_secs(u64::from(max_age_days) * 86_400);
    let mut removed = 0;
    for entry in fs::read_dir(trash_dir)? {
        let entry = entry?;
        let age = now
            .duration_since(entry.metadata()?.modified()?)
            .unwrap_or_default();
        if age > limit {
            if entry.path().is_dir() {
                fs::remove_dir_all(entry.path())?;
            } else {
                fs::remove_file(entry.path())?;
            }
            removed += 1;
        }
    }
    Ok(removed)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn purge_only_removes_old() {
        let d = tempfile::tempdir().unwrap();
        let f = d.path().join("f.txt");
        fs::write(&f, "x").unwrap();
        let t = d.path().join("trash");
        let kept = stash(&f, &t, SystemTime::now()).unwrap();
        assert!(kept.exists());
        assert_eq!(purge(&t, 7, SystemTime::now()).unwrap(), 0);
        let future = SystemTime::now() + Duration::from_secs(8 * 86_400);
        assert_eq!(purge(&t, 7, future).unwrap(), 1);
        assert!(!kept.exists());
    }
}
