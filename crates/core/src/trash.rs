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
    let mut dest = trash_dir.join(format!("{name}.{secs}"));
    // Mesmo nome no mesmo segundo: `rename` sobrescreveria o anterior.
    let mut n = 2;
    while dest.exists() {
        dest = trash_dir.join(format!("{name}.{secs}-{n}"));
        n += 1;
    }
    fs::rename(file, &dest).or_else(|_| fs::copy(file, &dest).and_then(|_| fs::remove_file(file)))?;
    Ok(dest)
}

/// Subpasta da lixeira para o que for descartado agora.
pub fn run_dir(trash_dir: &Path, now: SystemTime) -> PathBuf {
    let secs = now.duration_since(SystemTime::UNIX_EPOCH).map_or(0, |d| d.as_secs());
    trash_dir.join(secs.to_string())
}

/// Remove itens mais antigos que `max_age_days`. Retorna quantos removeu.
pub fn purge(trash_dir: &Path, max_age_days: u32, now: SystemTime) -> io::Result<usize> {
    let limit = Duration::from_secs(u64::from(max_age_days) * 86_400);
    let mut removed = 0;
    for entry in fs::read_dir(trash_dir)? {
        let entry = entry?;
        // Pasta datada (`run_dir`): vale quando entrou na lixeira. O mtime é o do
        // arquivo original e apagaria na hora um arquivo antigo recém-movido.
        let since = match entry.file_name().to_string_lossy().parse::<u64>() {
            Ok(secs) => SystemTime::UNIX_EPOCH + Duration::from_secs(secs),
            Err(_) => entry.metadata()?.modified()?,
        };
        let age = now.duration_since(since).unwrap_or_default();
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
    fn same_name_in_the_same_second_keeps_both() {
        let d = tempfile::tempdir().unwrap();
        let (t, now) = (d.path().join("trash"), SystemTime::now());
        let f = d.path().join("f.txt");
        fs::write(&f, "one").unwrap();
        let first = stash(&f, &t, now).unwrap();
        fs::write(&f, "two").unwrap();
        let second = stash(&f, &t, now).unwrap();
        assert_eq!(fs::read_to_string(first).unwrap(), "one");
        assert_eq!(fs::read_to_string(second).unwrap(), "two");
    }

    #[test]
    fn dated_dir_counts_from_when_it_was_trashed() {
        let d = tempfile::tempdir().unwrap();
        let now = SystemTime::now();
        let run = run_dir(d.path(), now);
        fs::create_dir_all(&run).unwrap();
        let f = fs::File::create(run.join("old.txt")).unwrap();
        f.set_modified(now - Duration::from_secs(365 * 86_400)).unwrap();
        drop(f);
        assert_eq!(purge(d.path(), 7, now).unwrap(), 0);
        assert_eq!(purge(d.path(), 7, now + Duration::from_secs(8 * 86_400)).unwrap(), 1);
    }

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
