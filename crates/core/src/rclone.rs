//! Construtores de argumentos do rclone (puros, sem executar nada).

use crate::{
    state::{Bandwidth, MountCache},
    FilterSet, Provider,
};
use std::path::Path;

/// Nome do remote rclone para uma conta (id estável, sem espaços).
pub fn remote_name(account_id: &str) -> String {
    format!("rheosync_{}", account_id.replace(|c: char| !c.is_ascii_alphanumeric(), "_"))
}

fn bw_args(bw: Option<&Bandwidth>) -> Vec<String> {
    bw.map(|b| {
        vec![
            "--bwlimit".into(),
            format!("{}k:{}k", b.download_kbps, b.upload_kbps),
        ]
    })
    .unwrap_or_default()
}

/// `rclone mount` com VFS cache `full` (SDD 3.1).
pub fn mount_args(
    remote: &str,
    mountpoint: &str,
    volname: &str,
    bw: Option<&Bandwidth>,
    cache: &MountCache,
) -> Vec<String> {
    let mut a = vec![
        "mount".into(),
        format!("{remote}:"),
        mountpoint.into(),
        "--vfs-cache-mode".into(),
        "full".into(),
        "--volname".into(),
        volname.into(),
        "--vfs-cache-max-age".into(),
        format!("{}h", cache.max_age_hours),
    ];
    if let Some(gb) = cache.max_size_gb {
        a.extend(["--vfs-cache-max-size".into(), format!("{gb}G")]);
    }
    a.extend(bw_args(bw));
    a
}

/// Sincronização de uma pasta espelhada. Somente leitura = só baixa
/// (`sync` remoto→local), nunca escreve no remoto.
pub fn sync_args(
    local: &Path,
    remote_path: &str,
    filters: &FilterSet,
    read_only: bool,
    bw: Option<&Bandwidth>,
    trash_dir: Option<&Path>,
    max_delete_percent: u8,
) -> Vec<String> {
    let local = local.to_string_lossy().into_owned();
    let mut a: Vec<String> = if read_only {
        vec!["sync".into(), remote_path.into(), local]
    } else {
        vec![
            "bisync".into(),
            local,
            remote_path.into(),
            "--resilient".into(),
            "--max-delete".into(),
            max_delete_percent.to_string(),
        ]
    };
    a.extend(filters.to_rclone_args());
    a.extend(bw_args(bw));
    if let Some(t) = trash_dir {
        // bisync só aceita backup por lado; o lado 1 é a pasta local.
        let flag = if read_only { "--backup-dir" } else { "--backup-dir1" };
        a.extend([flag.into(), t.to_string_lossy().into_owned()]);
    }
    a
}

/// `rclone authorize <backend>` (abre o navegador, imprime o token).
pub fn authorize_args(provider: Provider) -> Vec<String> {
    vec!["authorize".into(), provider.rclone_backend().into()]
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::path::PathBuf;

    #[test]
    fn mount_uses_full_vfs_cache() {
        let a = mount_args("r", "X:", "me@x.com", None, &MountCache::default());
        let i = a.iter().position(|x| x == "--vfs-cache-mode").unwrap();
        assert_eq!(a[i + 1], "full");
    }

    #[test]
    fn bandwidth_is_download_colon_upload() {
        let bw = Bandwidth { upload_kbps: 100, download_kbps: 200 };
        assert!(mount_args("r", "X:", "v", Some(&bw), &MountCache::default()).contains(&"200k:100k".to_string()));
    }

    #[test]
    fn read_only_never_pushes_to_remote() {
        let a = sync_args(&PathBuf::from("C:/l"), "r:p", &FilterSet::default(), true, None, None, 50);
        assert_eq!(&a[..3], ["sync", "r:p", "C:/l"]);
        assert!(!a.contains(&"bisync".to_string()));
    }

    #[test]
    fn bisync_includes_filters_and_backup() {
        let f = FilterSet::new(vec![".git".into()], vec![]);
        let a = sync_args(&PathBuf::from("C:/l"), "r:p", &f, false, None, Some(Path::new("T")), 30);
        assert_eq!(a[0], "bisync");
        assert!(a.contains(&"- .git/**".to_string()));
        assert!(a.contains(&"--backup-dir1".to_string()));
        let i = a.iter().position(|x| x == "--max-delete").unwrap();
        assert_eq!(a[i + 1], "30");
    }

    #[test]
    fn mount_applies_cache_settings() {
        let cache = MountCache { max_age_hours: 48, max_size_gb: Some(5) };
        let a = mount_args("r", "X:", "v", None, &cache);
        let val = |flag: &str| a[a.iter().position(|x| x == flag).unwrap() + 1].clone();
        assert_eq!(val("--vfs-cache-max-age"), "48h");
        assert_eq!(val("--vfs-cache-max-size"), "5G");
        let none = mount_args("r", "X:", "v", None, &MountCache { max_size_gb: None, ..MountCache::default() });
        assert!(!none.contains(&"--vfs-cache-max-size".to_string()));
    }
}
