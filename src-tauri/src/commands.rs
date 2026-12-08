//! Comandos expostos ao frontend (`invoke`).

use crate::{
    diagnostics, drive, i18n, mounts, oauth, offline, prereqs, proxy, rclone_runner as rc,
    runtime::Runtime,
    shell_menu::Target,
    status::{self, SyncStatus},
    sync, tray, vault,
};
use rheosync_core::{
    conflict, history,
    state::{valid_rel_path, Account, AppState, Folder},
    trash, Provider,
};
use serde::Serialize;
use std::{path::Path, sync::Arc, time::SystemTime};
use tauri::{AppHandle, Manager, State};
use tauri_plugin_autostart::ManagerExt as _;
use tauri_plugin_dialog::DialogExt;
use tauri_plugin_opener::OpenerExt;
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
    let w = &s.settings.bandwidth_schedule;
    serde_json::to_string(&(&s.settings.bandwidth, w, &s.settings.cache, &s.settings.proxy.url, s.settings.proxy.mode, letters))
        .unwrap_or_default()
}

/// Salva o estado, reaplica watchers e (em segundo plano) os mounts.
fn check_state(state: &AppState) -> Result<(), String> {
    state.validate()?;
    match state.colliding_folder_name() {
        Some(name) => Err(i18n::trf(
            "A folder named \"{name}\" already exists in this account. Rename one of them or use another account.",
            "Já existe uma pasta chamada \"{name}\" nesta conta. Renomeie uma delas ou use outra conta.",
            &[("name", &name)],
        )),
        None => Ok(()),
    }
}

#[tauri::command]
pub fn save_state(rt: Rt, state: AppState) -> Result<(), String> {
    check_state(&state)?;
    {
        let current = rt.state.lock().unwrap();
        if current.breaks_encryption(&state) {
            return Err(i18n::tr(
                "Encryption, Drive path and account of an encrypted folder cannot change. Remove it and add a new one.",
                "Criptografia, caminho no Drive e conta de uma pasta cifrada não podem mudar. Remova e adicione outra.",
            )
            .to_string());
        }
        if state.folders.iter().any(|f| f.encrypted && !vault::has_password(&f.id)) {
            return Err(i18n::tr("set the encryption password first", "defina a senha de criptografia primeiro").to_string());
        }
    }
    proxy::set(&state.settings.proxy);
    let remount = mount_key(&rt.state.lock().unwrap()) != mount_key(&state);
    let added = sync::new_mirror_ids(&rt.state.lock().unwrap().folders, &state.folders);
    *rt.state.lock().unwrap() = state;
    persist(&rt)?;
    sync::restart_watchers(&rt);
    sync::enqueue(&rt, &added);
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

fn account_of(rt: &Runtime, id: &str) -> Result<Account, String> {
    rt.state
        .lock()
        .unwrap()
        .accounts
        .iter()
        .find(|a| a.id == id)
        .cloned()
        .ok_or_else(|| i18n::tr("account not found", "conta não encontrada").to_string())
}

/// Trabalho com rede ou disco fora da thread da interface.
async fn blocking<T: Send + 'static>(
    work: impl FnOnce() -> Result<T, String> + Send + 'static,
) -> Result<T, String> {
    tauri::async_runtime::spawn_blocking(work).await.map_err(|e| e.to_string())?
}

/// Link público (qualquer pessoa com o link). A interface confirma antes.
#[tauri::command]
pub async fn share_link(rt: Rt<'_>, account_id: String, path: String) -> Result<String, String> {
    let account = account_of(&rt, &account_id)?;
    blocking(move || drive::public_link(&account, &path)).await
}

#[tauri::command]
pub async fn open_in_drive(app: AppHandle, rt: Rt<'_>, account_id: String, path: String) -> Result<(), String> {
    let account = account_of(&rt, &account_id)?;
    if account.provider != Provider::GoogleDrive {
        return Err(i18n::tr("only available for Google Drive", "disponível só para o Google Drive").to_string());
    }
    let url = blocking(move || drive::web_url(&account, &path)).await?;
    app.opener().open_url(url, None::<&str>).map_err(|e| e.to_string())
}

#[tauri::command]
pub async fn remote_dirs(rt: Rt<'_>, account_id: String, path: String) -> Result<Vec<String>, String> {
    let account = account_of(&rt, &account_id)?;
    blocking(move || drive::subfolders(&account, &path)).await
}

#[tauri::command]
pub fn make_offline(app: AppHandle, rt: Rt, account_id: String, path: String, is_dir: bool) -> Result<Folder, String> {
    if !valid_rel_path(&path) {
        return Err(i18n::tr("invalid path", "caminho inválido").to_string());
    }
    let account = account_of(&rt, &account_id)?;
    let root = app.path().home_dir().map_err(|e| e.to_string())?.join("Rheosync Offline");
    let mut next = rt.state.lock().unwrap().clone();
    let folder = offline::add(&mut next.folders, &account, &path, is_dir, &root);
    check_state(&next)?;
    std::fs::create_dir_all(&folder.path).map_err(|e| e.to_string())?;
    *rt.state.lock().unwrap() = next;
    persist(&rt)?;
    sync::restart_watchers(&rt);
    mounts::refresh_menu(&rt);
    sync::enqueue(&rt, std::slice::from_ref(&folder.id));
    Ok(folder)
}

/// Chamado antes de salvar uma pasta cifrada nova.
#[tauri::command]
pub async fn set_folder_password(rt: Rt<'_>, folder: Folder, password: String) -> Result<(), String> {
    let account = account_of(&rt, &folder.account_id)?;
    let mut next = rt.state.lock().unwrap().clone();
    if next.folders.iter().any(|f| f.id == folder.id) {
        return Err(i18n::tr("the folder already exists", "a pasta já existe").to_string());
    }
    next.folders.push(folder.clone());
    check_state(&next)?;
    blocking(move || vault::set_password(&account, &folder, &password)).await
}

/// O que a primeira sincronização faria, sem alterar nada.
#[tauri::command]
pub async fn preview_sync(rt: Rt<'_>, folder: Folder) -> Result<sync::Preview, String> {
    let account = account_of(&rt, &folder.account_id)?;
    let rt = rt.inner().clone();
    let mut next = rt.state.lock().unwrap().clone();
    next.folders.retain(|f| f.id != folder.id);
    next.folders.push(folder.clone());
    check_state(&next)?;
    blocking(move || sync::preview(&rt.data_dir, &folder, &account, &next.settings)).await
}

#[tauri::command]
pub fn sync_history(rt: Rt) -> Vec<history::Entry> {
    history::read(&rt.history_path(), 100)
}

#[derive(Serialize)]
pub struct FolderConflicts {
    folder_id: String,
    path: String,
    conflicts: Vec<conflict::Group>,
}

#[tauri::command]
pub async fn list_conflicts(rt: Rt<'_>) -> Result<Vec<FolderConflicts>, String> {
    let s = rt.state.lock().unwrap().clone();
    blocking(move || {
        Ok(s.folders
            .iter()
            .filter(|f| !f.read_only)
            .filter_map(|f| {
                let conflicts = conflict::scan(&f.path, &|rel| f.ignores(&s.settings.global_filter, rel));
                (!conflicts.is_empty()).then(|| FolderConflicts {
                    folder_id: f.id.clone(),
                    path: f.path.to_string_lossy().into_owned(),
                    conflicts,
                })
            })
            .collect())
    })
    .await
}

/// `keep` = versão que fica com o nome original; ausente = manter todas.
#[tauri::command]
pub fn resolve_conflict(rt: Rt, folder_id: String, original: String, keep: Option<String>) -> Result<(), String> {
    let folder = rt
        .state
        .lock()
        .unwrap()
        .folders
        .iter()
        .find(|f| f.id == folder_id)
        .cloned()
        .ok_or_else(|| i18n::tr("folder not found", "pasta não encontrada").to_string())?;
    let now = SystemTime::now();
    let dir = trash::run_dir(&rt.data_dir.join("trash").join(&folder.id), now);
    conflict::resolve(&folder.path, &original, keep.as_deref(), &dir, now).map_err(|e| e.to_string())?;
    sync::enqueue(&rt, std::slice::from_ref(&folder.id));
    Ok(())
}

/// Salva o relatório onde o usuário escolher; `None` = cancelou.
#[tauri::command]
pub async fn export_diagnostics(app: AppHandle, rt: Rt<'_>) -> Result<Option<String>, String> {
    let rt = rt.inner().clone();
    blocking(move || {
        let Some(file) = app
            .dialog()
            .file()
            .set_file_name("rheosync-diagnostics.txt")
            .blocking_save_file()
            .and_then(|p| p.into_path().ok())
        else {
            return Ok(None);
        };
        let report = diagnostics::report(&rt, &app.package_info().version.to_string());
        std::fs::write(&file, report).map_err(|e| e.to_string())?;
        Ok(Some(file.to_string_lossy().into_owned()))
    })
    .await
}

#[tauri::command]
pub fn take_shell_action(rt: Rt) -> Option<Target> {
    rt.pending_action.lock().unwrap().take()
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
