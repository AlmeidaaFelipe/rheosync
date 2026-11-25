//! Comandos expostos ao frontend (`invoke`).

use crate::{
    i18n, mounts, oauth, prereqs, rclone_runner as rc,
    runtime::Runtime,
    status::{self, SyncStatus},
    sync, tray,
};
use rheosync_core::{
    rclone::remote_name,
    state::{Account, AppState},
    Provider,
};
use std::{path::Path, sync::Arc};
use tauri::{AppHandle, State};
use tauri_plugin_autostart::ManagerExt as _;
use tauri_plugin_dialog::DialogExt;
use tauri_plugin_updater::UpdaterExt;

type Rt<'a> = State<'a, Arc<Runtime>>;

#[tauri::command]
pub fn get_state(rt: Rt) -> AppState {
    rt.state.lock().unwrap().clone()
}

fn persist(rt: &Runtime) -> Result<(), String> {
    rt.state
        .lock()
        .unwrap()
        .save(&rt.state_path)
        .map_err(|e| i18n::trf("could not save the state: {e}", "não foi possível salvar o estado: {e}", &[("e", &e.to_string())]))
}

/// O que muda a linha de comando do `rclone mount`: se mudar, é preciso remontar.
fn mount_key(s: &AppState) -> String {
    let letters: Vec<_> = s.accounts.iter().map(|a| (&a.id, a.mount_letter)).collect();
    serde_json::to_string(&(&s.settings.bandwidth, &s.settings.cache, letters)).unwrap_or_default()
}

/// Salva o estado, reaplica watchers e (em segundo plano) os mounts.
#[tauri::command]
pub fn save_state(rt: Rt, state: AppState) -> Result<(), String> {
    state.validate()?;
    if let Some(name) = state.colliding_folder_name() {
        return Err(i18n::trf(
            "A folder named \"{name}\" already exists in this account. Rename one of them or use another account.",
            "Já existe uma pasta chamada \"{name}\" nesta conta. Renomeie uma delas ou use outra conta.",
            &[("name", &name)],
        ));
    }
    let remount = mount_key(&rt.state.lock().unwrap()) != mount_key(&state);
    *rt.state.lock().unwrap() = state;
    persist(&rt)?;
    sync::restart_watchers(&rt);
    let rt = rt.inner().clone();
    std::thread::spawn(move || {
        let _ = if remount { mounts::remount(&rt) } else { mounts::mount_all(&rt) };
    });
    Ok(())
}

#[tauri::command]
pub async fn pick_folder(app: AppHandle) -> Option<String> {
    app.dialog()
        .file()
        .blocking_pick_folder()
        .and_then(|p| p.into_path().ok())
        .map(|p| p.to_string_lossy().into_owned())
}

const COMMON_EXCLUSIONS: [&str; 7] = ["node_modules", ".git", "dist", ".env", "__pycache__", "target", ".venv"];

/// Detecta exclusões comuns presentes até 2 níveis dentro da pasta (SDD 6.1).
#[tauri::command]
pub fn suggest_exclusions(path: String) -> Vec<String> {
    fn scan(dir: &Path, depth: u8, found: &mut Vec<String>) {
        for entry in std::fs::read_dir(dir).into_iter().flatten().flatten() {
            let name = entry.file_name().to_string_lossy().into_owned();
            if COMMON_EXCLUSIONS.contains(&name.as_str()) && !found.contains(&name) {
                found.push(name);
            } else if depth > 0 && entry.path().is_dir() {
                scan(&entry.path(), depth - 1, found);
            }
        }
    }
    let mut found = Vec::new();
    scan(Path::new(&path), 1, &mut found);
    found
}

#[tauri::command]
pub async fn add_account(rt: Rt<'_>, provider: String) -> Result<Account, String> {
    let provider: Provider = serde_json::from_value(serde_json::Value::String(provider))
        .map_err(|_| i18n::tr("invalid provider", "provedor inválido").to_string())?;
    let rt = rt.inner().clone();
    tauri::async_runtime::spawn_blocking(move || {
        let account = oauth::add_account(&rt, provider)?;
        rt.state.lock().unwrap().accounts.push(account.clone());
        persist(&rt)?;
        let _ = mounts::mount_all(&rt);
        Ok(account)
    })
    .await
    .map_err(|e| e.to_string())?
}

/// Cancela o login OAuth em andamento (fechar a aba do navegador não avisa o app).
#[tauri::command]
pub fn cancel_login() {
    oauth::CANCEL_LOGIN.store(true, std::sync::atomic::Ordering::Relaxed);
}

#[tauri::command]
pub fn remove_account(rt: Rt, id: String) -> Result<(), String> {
    mounts::unmount(&rt, &id);
    rc::delete_token(&id);
    {
        let mut s = rt.state.lock().unwrap();
        s.accounts.retain(|a| a.id != id);
        s.folders.retain(|f| f.account_id != id);
    }
    persist(&rt)?;
    sync::restart_watchers(&rt);
    Ok(())
}

#[tauri::command]
pub fn set_paused(rt: Rt, paused: bool) {
    tray::set_paused(&rt, paused);
}

#[tauri::command]
pub fn sync_now(rt: Rt) {
    sync::enqueue_all(&rt);
}

#[tauri::command]
pub fn sync_status(rt: Rt) -> SyncStatus {
    status::snapshot(&rt)
}

#[tauri::command]
pub fn check_prerequisites() -> prereqs::Prereqs {
    prereqs::check()
}

/// Link de compartilhamento do provedor (SDD 6.10). `path` relativo à raiz da conta.
#[tauri::command]
pub async fn share_link(rt: Rt<'_>, account_id: String, path: String) -> Result<String, String> {
    let account = rt
        .state
        .lock()
        .unwrap()
        .accounts
        .iter()
        .find(|a| a.id == account_id)
        .cloned()
        .ok_or(i18n::tr("account not found", "conta não encontrada"))?;
    tauri::async_runtime::spawn_blocking(move || {
        let env = rc::account_env(&account)?;
        let target = format!("{}:{}", remote_name(&account.id), path);
        rc::run(&["link".into(), target], &env).map(|s| s.trim().to_string())
    })
    .await
    .map_err(|e| e.to_string())?
}

/// Idioma efetivo resolvido pelo frontend (`en` ou `pt-BR`): bandeja, notificações e erros.
#[tauri::command]
pub fn set_locale(rt: Rt, lang: String) {
    i18n::set_pt(lang == "pt-BR");
    tray::relabel(&rt);
}

#[tauri::command]
pub fn set_autostart(app: AppHandle, enabled: bool) -> Result<(), String> {
    let mgr = app.autolaunch();
    let result = if enabled { mgr.enable() } else { mgr.disable() };
    result.map_err(|e| e.to_string())
}

/// Versão disponível, se houver atualização.
#[tauri::command]
pub async fn check_update(app: AppHandle) -> Result<Option<String>, String> {
    let update = app
        .updater()
        .map_err(|e| e.to_string())?
        .check()
        .await
        .map_err(|e| e.to_string())?;
    Ok(update.map(|u| u.version))
}

#[tauri::command]
pub async fn install_update(app: AppHandle) -> Result<(), String> {
    let update = app
        .updater()
        .map_err(|e| e.to_string())?
        .check()
        .await
        .map_err(|e| e.to_string())?
        .ok_or(i18n::tr("no update available", "nenhuma atualização disponível"))?;
    update
        .download_and_install(|_, _| {}, || {})
        .await
        .map_err(|e| e.to_string())
}
