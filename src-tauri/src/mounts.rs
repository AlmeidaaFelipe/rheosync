//! Drive Virtual (SDD 3.1): um `rclone mount` por conta enquanto o app roda.

use crate::{i18n::trf, prereqs, rclone_runner as rc, runtime::Runtime, shell_menu};
use rheosync_core::rclone::{bwlimit, mount_args, remote_name};
use std::path::Path;

/// Letra escolhida pelo usuário, se estiver livre; senão a última livre (Z → D).
#[cfg(windows)]
fn free_mountpoint(_email: &str, preferred: Option<char>) -> Option<String> {
    let free = |d: &String| !Path::new(&format!("{d}\\")).exists();
    preferred
        .map(|l| format!("{}:", l.to_ascii_uppercase()))
        .filter(free)
        .or_else(|| ('D'..='Z').rev().map(|l| format!("{l}:")).find(free))
}

#[cfg(not(windows))]
fn free_mountpoint(email: &str, _preferred: Option<char>) -> Option<String> {
    let dir = std::env::var_os("HOME").map(|h| Path::new(&h).join("Rheosync").join(email))?;
    std::fs::create_dir_all(&dir).ok()?;
    Some(dir.to_string_lossy().into_owned())
}

/// Monta contas ainda não montadas. Devolve erro legível se faltar WinFsp/macFUSE.
pub fn mount_all(rt: &Runtime) -> Result<(), String> {
    let result = mount_missing(rt);
    refresh_menu(rt);
    result
}

/// Atualiza o menu de clique direito com os drives e pastas atuais.
pub fn refresh_menu(rt: &Runtime) {
    let points: Vec<String> = rt.mounts.lock().unwrap().values().map(|(_, p)| p.clone()).collect();
    let s = rt.state.lock().unwrap().clone();
    let mirrors: Vec<&Path> = s.folders.iter().filter(|f| !f.encrypted).map(|f| f.path.as_path()).collect();
    if let Err(e) = shell_menu::apply(s.settings.context_menu, &points, &mirrors) {
        eprintln!("context menu: {e}");
    }
}

fn mount_missing(rt: &Runtime) -> Result<(), String> {
    if !prereqs::check().fs_driver {
        return Err(trf("{name} is not installed: Virtual Drive unavailable", "{name} não instalado: Drive Virtual indisponível", &[("name", prereqs::fs_driver_name())]));
    }
    let (accounts, bw, cache) = {
        let s = rt.state.lock().unwrap();
        let limit = bwlimit(s.settings.bandwidth.as_ref(), s.settings.bandwidth_schedule.as_ref());
        (s.accounts.clone(), limit, s.settings.cache.clone())
    };
    let mut mounts = rt.mounts.lock().unwrap();
    mounts.retain(|_, (child, _)| child.try_wait().is_ok_and(|s| s.is_none()));
    for account in accounts {
        if mounts.contains_key(&account.id) {
            continue;
        }
        let Some(point) = free_mountpoint(&account.email, account.mount_letter) else { continue };
        let args = mount_args(&remote_name(&account.id), &point, &account.email, bw.as_deref(), &cache);
        let child = rc::command(&args, &rc::account_env(&account)?)?
            .spawn()
            .map_err(|e| format!("falha ao montar {}: {e}", account.email))?;
        mounts.insert(account.id.clone(), (child, point));
    }
    Ok(())
}

/// Reaplica as opções do mount (banda, cache, letra): o rclone só lê os flags ao montar.
pub fn remount(rt: &Runtime) -> Result<(), String> {
    unmount_all(rt);
    // Dá tempo ao Windows de liberar a letra antes de montar de novo.
    std::thread::sleep(std::time::Duration::from_millis(800));
    mount_all(rt)
}

/// Encerra os mounts (nunca deixa unidade "fantasma" — SDD 3.1).
pub fn unmount_all(rt: &Runtime) {
    for (_, (mut child, _)) in rt.mounts.lock().unwrap().drain() {
        let _ = child.kill();
        let _ = child.wait();
    }
}

pub fn unmount(rt: &Runtime, account_id: &str) {
    if let Some((mut child, _)) = rt.mounts.lock().unwrap().remove(account_id) {
        let _ = child.kill();
        let _ = child.wait();
    }
}
