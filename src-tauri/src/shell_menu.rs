//! Menu de clique direito do Explorer (verbos em HKCU, sem extensão nativa).
//!
//! Qualquer processo pode abrir o app com esses argumentos: nada é executado
//! direto, o caminho precisa estar num drive ou pasta do Rheosync, e a janela
//! mostra a ação para o usuário confirmar.

use rheosync_core::state::{Account, Folder};
use serde::Serialize;
use std::{collections::HashMap, path::Path};

const ARG: &str = "--shell-action=";

#[derive(Debug, Clone, Copy, PartialEq, Serialize)]
#[serde(rename_all = "snake_case")]
pub enum Action {
    Open,
    Link,
    Offline,
}

#[derive(Debug, Clone, PartialEq, Serialize)]
pub struct Target {
    pub action: Action,
    pub account_id: String,
    /// Relativo à raiz da conta, com `/`.
    pub path: String,
    pub is_dir: bool,
    /// Já está dentro de um drive montado (e não numa cópia local).
    pub from_mount: bool,
    pub encrypted: bool,
}

pub fn parse_args(args: &[String]) -> Option<(Action, String)> {
    let i = args.iter().position(|a| a.starts_with(ARG))?;
    let action = match &args[i][ARG.len()..] {
        "open" => Action::Open,
        "link" => Action::Link,
        "offline" => Action::Offline,
        _ => return None,
    };
    Some((action, args.get(i + 1)?.clone()))
}

/// Resto de `path` depois de `base`, sem diferenciar maiúsculas (NTFS).
fn under(base: &str, path: &str) -> Option<String> {
    let norm = |s: &str| s.replace('\\', "/").trim_end_matches('/').to_string();
    let (base, path) = (norm(base), norm(path));
    let head = path.get(..base.len())?;
    let rest = path.get(base.len()..)?.strip_prefix('/')?;
    (head.to_lowercase() == base.to_lowercase() && rheosync_core::state::valid_rel_path(rest))
        .then(|| rest.to_string())
}

pub fn resolve(
    action: Action,
    path: &str,
    is_dir: bool,
    accounts: &[Account],
    folders: &[Folder],
    mounts: &HashMap<String, String>,
) -> Option<Target> {
    let mounted = mounts.iter().find_map(|(account_id, point)| {
        accounts.iter().any(|a| &a.id == account_id).then_some(())?;
        Some(Target {
            action,
            account_id: account_id.clone(),
            path: under(point, path)?,
            is_dir,
            from_mount: true,
            encrypted: false,
        })
    });
    // O drive montado também mostra as pastas cifradas (com nomes cifrados).
    if let Some(mut t) = mounted {
        let path = t.path.to_lowercase();
        t.encrypted = folders.iter().any(|f| {
            let sub = f.remote_subpath().to_lowercase();
            f.encrypted && f.account_id == t.account_id && (path == sub || path.starts_with(&format!("{sub}/")))
        });
        return Some(t);
    }
    folders
        .iter()
        .filter_map(|f| {
            let rel = under(&f.path.to_string_lossy(), path)?;
            let base = f.remote_subpath();
            let path = if base.is_empty() { rel } else { format!("{base}/{rel}") };
            Some((f.path.as_os_str().len(), Target {
                action,
                account_id: f.account_id.clone(),
                path,
                is_dir,
                from_mount: false,
                encrypted: f.encrypted,
            }))
        })
        .max_by_key(|(len, _)| *len)
        .map(|(_, t)| t)
}

/// Condição AQS que mostra o item só dentro dos caminhos dados.
fn applies_to(roots: &[String]) -> String {
    roots
        .iter()
        .map(|r| format!("System.ParsingPath:~<\"{}\\\"", r.trim_end_matches(['\\', '/'])))
        .collect::<Vec<_>>()
        .join(" OR ")
}

const VERBS: [(&str, Action); 3] = [
    ("Rheosync.Open", Action::Open),
    ("Rheosync.Link", Action::Link),
    ("Rheosync.Offline", Action::Offline),
];
const CLASSES: [&str; 2] = [r"Software\Classes\*\shell", r"Software\Classes\Directory\shell"];

/// Escreve os verbos (ou remove, se desligado ou sem nenhum caminho).
#[cfg(windows)]
pub fn apply(enabled: bool, mounts: &[String], mirrors: &[&Path]) -> Result<(), String> {
    use crate::{i18n::tr, winreg};
    let exe = std::env::current_exe().map_err(|e| e.to_string())?;
    let exe = exe.to_string_lossy();
    let mirrors: Vec<String> = mirrors.iter().map(|p| p.to_string_lossy().into_owned()).collect();
    for class in CLASSES {
        for (verb, action) in VERBS {
            let key = format!(r"{class}\{verb}");
            // "Offline" só faz sentido para o que ainda não está no disco.
            let mut roots = mounts.to_vec();
            if action != Action::Offline {
                roots.extend(mirrors.clone());
            }
            winreg::delete_tree(&key)?;
            if !enabled || roots.is_empty() {
                continue;
            }
            let (label, name) = match action {
                Action::Open => (tr("Rheosync: Open in Google Drive", "Rheosync: Abrir no Google Drive"), "open"),
                Action::Link => (tr("Rheosync: Create public link", "Rheosync: Criar link público"), "link"),
                Action::Offline => (tr("Rheosync: Make available offline", "Rheosync: Disponibilizar offline"), "offline"),
            };
            winreg::write_string(&key, "MUIVerb", label)?;
            winreg::write_string(&key, "Icon", &format!("\"{exe}\",0"))?;
            winreg::write_string(&key, "AppliesTo", &applies_to(&roots))?;
            winreg::write_string(&format!(r"{key}\command"), "", &format!("\"{exe}\" {ARG}{name} \"%1\""))?;
        }
    }
    Ok(())
}

#[cfg(not(windows))]
pub fn apply(_enabled: bool, _mounts: &[String], _mirrors: &[&Path]) -> Result<(), String> {
    Ok(())
}

#[cfg(test)]
mod tests {
    use super::*;
    use rheosync_core::Provider;
    use std::path::PathBuf;

    fn world() -> (Vec<Account>, Vec<Folder>, HashMap<String, String>) {
        let accounts = vec![Account { id: "a".into(), provider: Provider::GoogleDrive, email: "e".into(), mount_letter: None }];
        let folders = vec![Folder {
            id: "1".into(),
            path: PathBuf::from(r"C:\Users\me\Docs"),
            account_id: "a".into(),
            ..Folder::default()
        }];
        (accounts, folders, HashMap::from([("a".to_string(), "G:".to_string())]))
    }

    fn run(path: &str) -> Option<Target> {
        let (a, f, m) = world();
        resolve(Action::Link, path, false, &a, &f, &m)
    }

    #[test]
    fn resolves_mount_and_mirror_paths() {
        let t = run(r"g:\Fotos\a b.jpg").unwrap();
        assert_eq!((t.path.as_str(), t.from_mount), ("Fotos/a b.jpg", true));
        let t = run(r"c:\users\me\docs\x\y.txt").unwrap();
        assert_eq!((t.path.as_str(), t.from_mount), ("Docs/x/y.txt", false));
    }

    #[test]
    fn resolves_files_inside_a_drive_root_mirror() {
        let (a, _, m) = world();
        let root = Folder { path: r"H:\".into(), account_id: "a".into(), ..Folder::default() };
        let t = resolve(Action::Link, r"h:\x\y.txt", false, &a, &[root], &m).unwrap();
        assert_eq!(t.path, "H/x/y.txt");
    }

    #[test]
    fn rejects_outside_and_traversal() {
        for bad in [r"C:\Windows\win.ini", r"G:\..\x", r"G:\a\..\..\b", r"G:\", r"H:\a", r"C:\Users\me\Docs2\a", ""] {
            assert!(run(bad).is_none(), "{bad}");
        }
    }

    #[test]
    fn parses_only_known_actions() {
        let args = |v: &[&str]| v.iter().map(|s| s.to_string()).collect::<Vec<_>>();
        assert_eq!(parse_args(&args(&["app", "--shell-action=link", r"G:\a"])), Some((Action::Link, r"G:\a".into())));
        assert_eq!(parse_args(&args(&["app", "--shell-action=delete", r"G:\a"])), None);
        assert_eq!(parse_args(&args(&["app", "--shell-action=link"])), None);
        assert_eq!(parse_args(&args(&["app", "--hidden"])), None);
    }

    #[test]
    fn builds_applies_to_query() {
        assert_eq!(
            applies_to(&["G:".into(), r"C:\a b\".into()]),
            r#"System.ParsingPath:~<"G:\" OR System.ParsingPath:~<"C:\a b\""#
        );
    }
}
