mod commands;
mod i18n;
mod ipc_server;
mod mounts;
mod notifier;
mod oauth;
mod prereqs;
mod rclone_runner;
mod runtime;
mod status;
mod sync;
mod tray;

use rheosync_core::state::AppState;
use runtime::Runtime;
use std::{
    collections::{HashMap, HashSet},
    sync::{atomic::AtomicBool, mpsc, Arc, Mutex},
};
use tauri::{Manager, RunEvent, WindowEvent};
use tauri_plugin_updater::UpdaterExt;

// Bug conhecido (ver docs/SDD.md 4.2): janela fantasma no startup se a
// janela abrir visível antes do frontend terminar de carregar. Corrigido
// aqui com `visible: false` em tauri.conf.json + show() manual disparado
// só depois que o React invoca este comando. Com `--hidden` (autostart)
// o app fica só na bandeja.
#[tauri::command]
fn app_ready(app: tauri::AppHandle) {
    if std::env::args().any(|a| a == "--hidden") {
        return;
    }
    tray::show_main(&app);
}

/// Sugestões pré-populadas do filtro global (SDD 6.1).
#[tauri::command]
fn default_filter_suggestions() -> Vec<String> {
    rheosync_core::FilterSet::default_global_suggestions()
}

#[cfg_attr(mobile, tauri::mobile_entry_point)]
pub fn run() {
    let app = tauri::Builder::default()
        .plugin(tauri_plugin_single_instance::init(|app, _, _| tray::show_main(app)))
        .plugin(tauri_plugin_opener::init())
        .plugin(tauri_plugin_dialog::init())
        .plugin(tauri_plugin_notification::init())
        .plugin(tauri_plugin_updater::Builder::new().build())
        .plugin(tauri_plugin_autostart::init(
            tauri_plugin_autostart::MacosLauncher::LaunchAgent,
            Some(vec!["--hidden"]),
        ))
        .on_window_event(|window, event| {
            // Fechar só esconde — o app segue na bandeja (SDD 7.3).
            if let WindowEvent::CloseRequested { api, .. } = event {
                api.prevent_close();
                let _ = window.hide();
            }
        })
        .setup(|app| {
            let data_dir = app.path().app_data_dir()?;
            let state_path = data_dir.join("state.json");
            let state = AppState::load(&state_path);
            let sync_on_open = state.settings.sync_on_open;
            let (tx, rx) = mpsc::channel();
            let rt = Arc::new(Runtime {
                state: Mutex::new(state),
                state_path,
                data_dir,
                paused: AtomicBool::new(false),
                statuses: Mutex::new(HashMap::new()),
                last_sync: Mutex::new(None),
                mounts: Mutex::new(HashMap::new()),
                watchers: Mutex::new(Vec::new()),
                paused_folders: Mutex::new(HashSet::new()),
                jobs: tx,
                tray_status: Mutex::new(None),
                tray_labels: Mutex::new(None),
            });
            app.manage(rt.clone());

            tray::build(app.handle(), rt.clone())?;
            sync::spawn_worker(app.handle().clone(), rt.clone(), rx);
            sync::spawn_scheduler(rt.clone());
            ipc_server::spawn(rt.clone());
            sync::restart_watchers(&rt);
            if sync_on_open {
                sync::enqueue_all(&rt);
            }
            // Procura versão nova ao abrir; só avisa (instalar é ação do usuário em Sobre).
            let updater_handle = app.handle().clone();
            tauri::async_runtime::spawn(async move {
                let found = match updater_handle.updater() {
                    Ok(u) => u.check().await.ok().flatten(),
                    Err(_) => None,
                };
                if let Some(update) = found {
                    notifier::send(
                        &updater_handle,
                        i18n::tr("Update available", "Atualização disponível"),
                        &i18n::trf("Rheosync {v} is available. Install it in About.", "O Rheosync {v} está disponível. Instale em Sobre.", &[("v", &update.version)]),
                    );
                }
            });
            let handle = app.handle().clone();
            std::thread::spawn(move || {
                if let Err(e) = mounts::mount_all(&rt) {
                    notifier::send(&handle, i18n::tr("Virtual Drive", "Drive Virtual"), &e);
                }
            });
            Ok(())
        })
        .invoke_handler(tauri::generate_handler![
            app_ready,
            default_filter_suggestions,
            commands::get_state,
            commands::save_state,
            commands::pick_folder,
            commands::suggest_exclusions,
            commands::add_account,
            commands::remove_account,
            commands::cancel_login,
            commands::set_paused,
            commands::sync_now,
            commands::sync_status,
            commands::check_prerequisites,
            commands::share_link,
            commands::set_autostart,
            commands::set_locale,
            commands::check_update,
            commands::install_update,
        ])
        .build(tauri::generate_context!())
        .expect("error while building tauri application");

    app.run(|handle, event| {
        if let RunEvent::Exit = event {
            if let Some(rt) = handle.try_state::<Arc<Runtime>>() {
                mounts::unmount_all(&rt);
            }
        }
    });
}
