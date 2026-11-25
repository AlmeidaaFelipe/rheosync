//! "Disponível offline": um espelho de uma pasta ou arquivo do Drive.

use rheosync_core::state::{Account, Folder};
use std::{path::Path, time::{SystemTime, UNIX_EPOCH}};

/// Nome de arquivo seguro no Windows para a pasta da conta.
pub fn safe_name(s: &str) -> String {
    s.chars()
        .map(|c| if c.is_ascii_alphanumeric() || "@._-+ ".contains(c) { c } else { '_' })
        .collect::<String>()
        .trim_matches([' ', '.'])
        .to_string()
}

/// Cria ou amplia a entrada offline em `folders` e devolve uma cópia dela.
/// `path` é relativo à raiz da conta; `root` é a pasta "Rheosync Offline".
pub fn add(folders: &mut Vec<Folder>, account: &Account, path: &str, is_dir: bool, root: &Path) -> Folder {
    let (dir, file) = if is_dir {
        (path, None)
    } else {
        match path.rsplit_once('/') {
            Some((parent, name)) => (parent, Some(name)),
            None => ("", Some(path)),
        }
    };
    let same = folders.iter_mut().find(|f| {
        f.offline && f.account_id == account.id && f.remote_subpath().to_lowercase() == dir.to_lowercase()
    });
    if let Some(existing) = same {
        match file {
            // Pasta inteira passa a valer no lugar dos arquivos avulsos.
            None => existing.only_files.clear(),
            Some(name) if !existing.only_files.is_empty() && !existing.only_files.iter().any(|f| f == name) => {
                existing.only_files.push(name.to_string());
            }
            Some(_) => {}
        }
        return existing.clone();
    }
    let mut local = root.join(safe_name(&account.email));
    local.extend(dir.split('/').filter(|s| !s.is_empty()));
    let nanos = SystemTime::now().duration_since(UNIX_EPOCH).map_or(0, |d| d.as_nanos());
    let folder = Folder {
        id: format!("off-{nanos:x}"),
        path: local,
        account_id: account.id.clone(),
        remote_path: Some(dir.to_string()),
        only_files: file.map(|f| vec![f.to_string()]).unwrap_or_default(),
        offline: true,
        ..Folder::default()
    };
    folders.push(folder.clone());
    folder
}

#[cfg(test)]
mod tests {
    use super::*;
    use rheosync_core::Provider;

    fn account() -> Account {
        Account { id: "a".into(), provider: Provider::GoogleDrive, email: "me@x.com".into(), mount_letter: None }
    }

    #[test]
    fn files_of_the_same_parent_share_one_entry() {
        let root = Path::new("R");
        let mut folders = Vec::new();
        let one = add(&mut folders, &account(), "Docs/a.txt", false, root);
        assert_eq!(one.path, root.join("me@x.com").join("Docs"));
        assert_eq!((one.remote_path.as_deref(), one.only_files.len()), (Some("Docs"), 1));
        add(&mut folders, &account(), "Docs/b.txt", false, root);
        add(&mut folders, &account(), "Docs/b.txt", false, root);
        assert_eq!(folders.len(), 1);
        assert_eq!(folders[0].only_files, ["a.txt", "b.txt"]);
        let whole = add(&mut folders, &account(), "Docs", true, root);
        assert!(whole.only_files.is_empty() && folders.len() == 1);
        add(&mut folders, &account(), "Docs/c.txt", false, root);
        assert!(folders[0].only_files.is_empty(), "pasta inteira já inclui o arquivo");
    }

    #[test]
    fn root_file_and_unsafe_email() {
        let mut folders = Vec::new();
        let mut acc = account();
        acc.email = r"..\evil: name".into();
        let f = add(&mut folders, &acc, "a.txt", false, Path::new("R"));
        assert_eq!(f.remote_path.as_deref(), Some(""));
        assert_eq!(f.path, Path::new("R").join("_evil_ name"));
    }
}
