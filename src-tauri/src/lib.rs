mod commands;
mod diagnostics;
mod drive;
mod i18n;
mod ipc_server;
mod mounts;
mod notifier;
mod offline;
mod oauth;
mod power;
mod prereqs;
mod proxy;
mod rclone_runner;
mod runtime;
mod shell_menu;
mod status;
mod sync;
mod tray;
mod vault;
#[cfg(windows)]
mod winreg;

use rheosync_core::state::AppState;
use runtime::Runtime;
use std::{
    collections::{HashMap, HashSet},
    sync::{atomic::AtomicBool, mpsc, Arc, Mutex},
};
use tauri::{AppHandle, Emitter, Manager, RunEvent, Window, WindowEvent};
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

/// Esconde na bandeja (avisando na primeira vez) ou encerra o app.
fn close_main(window: &Window) {
    let app = window.app_handle();
    let Some(rt) = app.try_state::<Arc<Runtime>>() else {
        let _ = window.hide();
        return;
    };
    if !rt.state.lock().unwrap().settings.close_to_tray {
        return app.exit(0); // RunEvent::Exit desmonta as unidades.
    }
    if close_notice(&rt).exists() {
        let _ = window.hide();
        return;
    }
    // Aviso em modal próprio (SDD 4.1); mostra a janela caso venha minimizada.
    tray::show_main(app);
    let _ = app.emit("close-notice", ());
}

/// Marca à parte: no state.json, um save desatualizado do frontend a apagaria.
fn close_notice(rt: &Runtime) -> std::path::PathBuf {
    rt.data_dir.join("close_notice_shown")
}

/// Usuário leu o aviso: não repete e esconde a janela.
#[tauri::command]
fn ack_close_notice(window: Window, rt: tauri::State<'_, Arc<Runtime>>) {
    let _ = std::fs::write(close_notice(&rt), "");
    let _ = window.hide();
}

/// Pedido vindo do menu de clique direito: valida o caminho e leva pra janela.
fn handle_shell_args(app: &AppHandle, rt: &Runtime, args: &[String]) {
    let Some((action, path)) = shell_menu::parse_args(args) else { return };
    let mounts = rt.mounts.lock().unwrap().iter().map(|(id, (_, p))| (id.clone(), p.clone())).collect();
    let target = {
        let s = rt.state.lock().unwrap();
        // Só consulta o disco depois de o caminho ser aceito (um UNC alheio
        // faria o Windows autenticar na rede).
        shell_menu::resolve(action, &path, false, &s.accounts, &s.folders, &mounts)
            .map(|t| shell_menu::Target { is_dir: std::path::Path::new(&path).is_dir(), ..t })
    };
    match target {
        Some(target) => {
            *rt.pending_action.lock().unwrap() = Some(target);
            tray::show_main(app);
            let _ = app.emit("shell-action", ());
        }
        None => notifier::send(
            app,
            "Rheosync",
            i18n::tr("This item is not in a Rheosync drive or folder.", "Este item não está num drive ou pasta do Rheosync."),
        ),
    }
}

/// Sugestões pré-populadas do filtro global (SDD 6.1).
#[tauri::command]
fn default_filter_suggestions() -> Vec<String> {
    rheosync_core::FilterSet::default_global_suggestions()
}

#[cfg_attr(mobile, tauri::mobile_entry_point)]
pub fn run() {
    let app = tauri::Builder::default()
        .plugin(tauri_plugin_single_instance::init(|app, args, _| {
            // Pedido do instalador: sair desmontando as unidades.
            if args.iter().any(|a| a == "--quit") {
                return app.exit(0);
            }
            match app.try_state::<Arc<Runtime>>() {
                Some(rt) if shell_menu::parse_args(&args).is_some() => handle_shell_args(app, &rt, &args),
                _ => tray::show_main(app),
            }
        }))
        .plugin(tauri_plugin_opener::init())
        .plugin(tauri_plugin_dialog::init())
        .plugin(tauri_plugin_notification::init())
        .plugin(tauri_plugin_updater::Builder::new().build())
        .plugin(tauri_plugin_autostart::init(
            tauri_plugin_autostart::MacosLauncher::LaunchAgent,
            Some(vec!["--hidden"]),
        ))
        .on_window_event(|window, event| {
            // Botão fechar, Alt+F4 e "Fechar janela" da barra de tarefas (SDD 7.3).
            if let WindowEvent::CloseRequested { api, .. } = event {
                api.prevent_close();
                close_main(window);
            }
        })
        .setup(|app| {
            // `--quit` sem app aberto: não há o que fechar.
            if std::env::args().any(|a| a == "--quit") {
                std::process::exit(0);
            }
            let data_dir = app.path().app_data_dir()?;
            let state_path = data_dir.join("state.json");
            let state = AppState::load(&state_path);
            let sync_on_open = state.settings.sync_on_open;
            proxy::set(&state.settings.proxy);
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
                progress: Mutex::new(None),
                auto_pause: Mutex::new(None),
                pending_action: Mutex::new(None),
            });
            app.manage(rt.clone());

            tray::build(app.handle(), rt.clone())?;
            sync::spawn_worker(app.handle().clone(), rt.clone(), rx);
            sync::spawn_scheduler(rt.clone());
            ipc_server::spawn(rt.clone());
            power::spawn_monitor(app.handle().clone(), rt.clone());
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
                // Aberto pelo menu de clique direito: só agora há drives para resolver o caminho.
                let args: Vec<String> = std::env::args().collect();
                handle_shell_args(&handle, &rt, &args);
            });
            Ok(())
        })
        .invoke_handler(tauri::generate_handler![
            app_ready,
            ack_close_notice,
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
            commands::open_in_drive,
            commands::remote_dirs,
            commands::make_offline,
            commands::set_folder_password,
            commands::preview_sync,
            commands::sync_history,
            commands::list_conflicts,
            commands::resolve_conflict,
            commands::export_diagnostics,
            commands::take_shell_action,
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
