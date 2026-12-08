//! Construtores de argumentos do rclone (puros, sem executar nada).

use crate::{
    state::{Bandwidth, BandwidthWindow, ConflictPolicy, MountCache},
    Provider,
};
use std::path::Path;

/// Nome do remote rclone para uma conta (id estável, sem espaços).
pub fn remote_name(account_id: &str) -> String {
    format!("rheosync_{}", account_id.replace(|c: char| !c.is_ascii_alphanumeric(), "_"))
}

fn rate(kbps: u32) -> String {
    if kbps == 0 {
        "off".into()
    } else {
        format!("{kbps}k")
    }
}

fn pair(download_kbps: u32, upload_kbps: u32) -> String {
    format!("{}:{}", rate(upload_kbps), rate(download_kbps))
}

/// Valor de `--bwlimit` (`subida:descida`, na ordem do rclone). Com janela de
/// horário vira uma tabela: dentro dela o limite da janela, fora o limite base.
pub fn bwlimit(base: Option<&Bandwidth>, window: Option<&BandwidthWindow>) -> Option<String> {
    let outside = base.map(|b| pair(b.download_kbps, b.upload_kbps));
    match window {
        None => outside,
        Some(w) => {
            let mut entries = [
                (&w.from, pair(w.download_kbps, w.upload_kbps)),
                (&w.to, outside.unwrap_or_else(|| "off".into())),
            ];
            // Janela que cruza a meia-noite: a tabela segue a ordem do relógio.
            entries.sort_by(|a, b| a.0.cmp(b.0));
            Some(entries.map(|(time, limit)| format!("{time},{limit}")).join(" "))
        }
    }
}

/// `rclone mount` com VFS cache `full` (SDD 3.1).
pub fn mount_args(
    remote: &str,
    mountpoint: &str,
    volname: &str,
    bwlimit: Option<&str>,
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
    if let Some(bw) = bwlimit {
        a.extend(["--bwlimit".into(), bw.into()]);
    }
    a
}

/// Opções de uma rodada de sincronização de pasta espelhada.
#[derive(Debug, Clone)]
pub struct SyncArgs<'a> {
    pub local: &'a Path,
    /// `remote:caminho`.
    pub remote: &'a str,
    pub filters_file: &'a Path,
    /// Só baixa (`sync` remoto→local); nunca escreve no remoto.
    pub read_only: bool,
    pub bwlimit: Option<&'a str>,
    pub backup_dir: Option<&'a Path>,
    pub max_delete_percent: u8,
    pub conflict: ConflictPolicy,
}

pub fn sync_args(o: &SyncArgs) -> Vec<String> {
    let local = o.local.to_string_lossy().into_owned();
    let filters = o.filters_file.to_string_lossy().into_owned();
    let mut a: Vec<String> = if o.read_only {
        vec!["sync".into(), o.remote.into(), local, "--filter-from".into(), filters]
    } else {
        vec![
            "bisync".into(),
            local,
            o.remote.into(),
            "--resilient".into(),
            // Atualizar ou desligar interrompe a rodada: sem isto o arquivo de
            // trava ficaria para sempre.
            "--recover".into(),
            "--max-lock".into(),
            "2m".into(),
            "--max-delete".into(),
            o.max_delete_percent.to_string(),
            "--filters-file".into(),
            filters,
        ]
    };
    if !o.read_only {
        // path1 = local, path2 = remoto. Sem vencedor, o rclone guarda os dois.
        if let Some(winner) = o.conflict.rclone_value() {
            a.extend(["--conflict-resolve".into(), winner.into()]);
        }
    }
    if let Some(bw) = o.bwlimit {
        a.extend(["--bwlimit".into(), bw.into()]);
    }
    if let Some(t) = o.backup_dir {
        // bisync só aceita backup por lado; o lado 1 é a pasta local.
        let flag = if o.read_only { "--backup-dir" } else { "--backup-dir1" };
        a.extend([flag.into(), t.to_string_lossy().into_owned()]);
    }
    a
}

/// Primeira rodada ou recuperação do bisync: em divergência vence o mais novo.
pub fn resync_args(args: &[String]) -> Vec<String> {
    let mut a = args.to_vec();
    a.extend(["--resync".into(), "--resync-mode".into(), "newer".into()]);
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

    fn opts<'a>(local: &'a Path, filters: &'a Path) -> SyncArgs<'a> {
        SyncArgs {
            local,
            remote: "r:p",
            filters_file: filters,
            read_only: false,
            bwlimit: None,
            backup_dir: None,
            max_delete_percent: 30,
            conflict: ConflictPolicy::KeepBoth,
        }
    }

    fn val(a: &[String], flag: &str) -> String {
        a[a.iter().position(|x| x == flag).unwrap() + 1].clone()
    }

    #[test]
    fn mount_uses_full_vfs_cache() {
        let a = mount_args("r", "X:", "me@x.com", None, &MountCache::default());
        assert_eq!(val(&a, "--vfs-cache-mode"), "full");
    }

    #[test]
    fn bwlimit_is_upload_colon_download() {
        let base = Bandwidth { upload_kbps: 100, download_kbps: 200 };
        assert_eq!(bwlimit(Some(&base), None).unwrap(), "100k:200k");
        assert_eq!(bwlimit(None, None), None);
        let w = BandwidthWindow { from: "08:00".into(), to: "18:00".into(), upload_kbps: 50, download_kbps: 0 };
        assert_eq!(bwlimit(None, Some(&w)).unwrap(), "08:00,50k:off 18:00,off");
        assert_eq!(bwlimit(Some(&base), Some(&w)).unwrap(), "08:00,50k:off 18:00,100k:200k");
        let night = BandwidthWindow { from: "22:00".into(), to: "06:00".into(), ..w };
        assert_eq!(bwlimit(None, Some(&night)).unwrap(), "06:00,off 22:00,50k:off");
    }

    #[test]
    fn read_only_never_pushes_to_remote() {
        let (l, f) = (PathBuf::from("C:/l"), PathBuf::from("F"));
        let a = sync_args(&SyncArgs { read_only: true, conflict: ConflictPolicy::Newer, ..opts(&l, &f) });
        assert_eq!(&a[..3], ["sync", "r:p", "C:/l"]);
        assert_eq!(val(&a, "--filter-from"), "F");
        assert!(!a.contains(&"--conflict-resolve".to_string()));
    }

    #[test]
    fn bisync_includes_filters_backup_and_conflict_policy() {
        let (l, f, t) = (PathBuf::from("C:/l"), PathBuf::from("F"), PathBuf::from("T"));
        let a = sync_args(&SyncArgs { backup_dir: Some(&t), ..opts(&l, &f) });
        assert_eq!(a[0], "bisync");
        assert_eq!(val(&a, "--filters-file"), "F");
        assert_eq!(val(&a, "--backup-dir1"), "T");
        assert_eq!(val(&a, "--max-delete"), "30");
        assert!(!a.contains(&"--conflict-resolve".to_string()));
        let a = sync_args(&SyncArgs { conflict: ConflictPolicy::Local, ..opts(&l, &f) });
        assert_eq!(val(&a, "--conflict-resolve"), "path1");
    }

    #[test]
    fn resync_prefers_newer() {
        assert_eq!(resync_args(&["bisync".into()]), ["bisync", "--resync", "--resync-mode", "newer"]);
    }

    #[test]
    fn mount_applies_cache_settings() {
        let cache = MountCache { max_age_hours: 48, max_size_gb: Some(5) };
        let a = mount_args("r", "X:", "v", Some("1k:2k"), &cache);
        assert_eq!(val(&a, "--vfs-cache-max-age"), "48h");
        assert_eq!(val(&a, "--vfs-cache-max-size"), "5G");
        assert_eq!(val(&a, "--bwlimit"), "1k:2k");
        let none = mount_args("r", "X:", "v", None, &MountCache { max_size_gb: None, ..MountCache::default() });
        assert!(!none.contains(&"--vfs-cache-max-size".to_string()));
    }
}
