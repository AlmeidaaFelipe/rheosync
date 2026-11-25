//! Estado de execução compartilhado entre comandos, watcher, mounts e tray.

use crate::{power::Reason, shell_menu::Target, status::Progress};
use notify::RecommendedWatcher;
use rheosync_core::state::AppState;
use std::{
    collections::{HashMap, HashSet},
    path::PathBuf,
    process::Child,
    sync::{atomic::AtomicBool, mpsc::Sender, Mutex},
};
use tauri::{
    menu::{CheckMenuItem, MenuItem},
    Wry,
};

pub struct Runtime {
    pub state: Mutex<AppState>,
    pub state_path: PathBuf,
    pub data_dir: PathBuf,
    pub paused: AtomicBool,
    /// folder id -> "synced" | "syncing" | "paused" | "error: ..."
    pub statuses: Mutex<HashMap<String, String>>,
    pub last_sync: Mutex<Option<String>>,
    /// account id -> (processo do rclone mount, ponto de montagem)
    pub mounts: Mutex<HashMap<String, (Child, String)>>,
    pub watchers: Mutex<Vec<RecommendedWatcher>>,
    /// Pastas pausadas individualmente (`rs pause <pasta>`).
    pub paused_folders: Mutex<HashSet<String>>,
    /// Fila de pastas (ids) a sincronizar.
    pub jobs: Sender<String>,
    pub tray_status: Mutex<Option<MenuItem<Wry>>>,
    /// Itens do menu da bandeja que mudam de idioma: pausar, configurações, sair.
    pub tray_labels: Mutex<Option<(CheckMenuItem<Wry>, MenuItem<Wry>, MenuItem<Wry>)>>,
    /// Arquivo em transferência na sincronização em andamento.
    pub progress: Mutex<Option<Progress>>,
    /// Pausa por regra de rede ou energia.
    pub auto_pause: Mutex<Option<Reason>>,
    /// Ação do menu de clique direito esperando a janela.
    pub pending_action: Mutex<Option<Target>>,
}

impl Runtime {
    pub fn history_path(&self) -> PathBuf {
        self.data_dir.join("history.jsonl")
    }

    pub fn set_status(&self, folder_id: &str, status: &str) {
        self.statuses
            .lock()
            .unwrap()
            .insert(folder_id.to_string(), status.to_string());
    }
}
