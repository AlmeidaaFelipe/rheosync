//! Estado agregado de sincronização (comando `sync_status` e IPC).

use crate::{power::Reason, runtime::Runtime};
use chrono::Local;
use rheosync_core::{ipc::FolderStatus, schedule::next_run};
use serde::Serialize;
use std::sync::atomic::Ordering;

#[derive(Clone, Serialize)]
pub struct Progress {
    pub folder: String,
    pub file: String,
    pub bytes: u64,
    pub total_bytes: u64,
    /// Bytes por segundo.
    pub speed: f64,
    /// Segundos restantes, quando o rclone sabe estimar.
    pub eta: Option<f64>,
    pub listed: u64,
    pub checks: u64,
    pub waiting: bool,
}

#[derive(Serialize)]
pub struct SyncStatus {
    pub progress: Option<Progress>,
    pub auto_pause: Option<Reason>,
    pub paused: bool,
    pub last_sync: Option<String>,
    pub next_sync: Option<String>,
    pub folders: Vec<FolderStatus>,
    pub mounts: Vec<String>,
}

pub fn folder_statuses(rt: &Runtime) -> Vec<FolderStatus> {
    let s = rt.state.lock().unwrap();
    let statuses = rt.statuses.lock().unwrap();
    s.folders
        .iter()
        .map(|f| FolderStatus {
            folder: f.path.to_string_lossy().into_owned(),
            state: statuses.get(&f.id).cloned().unwrap_or_else(|| "idle".into()),
        })
        .collect()
}

pub fn snapshot(rt: &Runtime) -> SyncStatus {
    let next_sync = rt.state.lock().unwrap().settings.schedule.as_ref().and_then(|sc| {
        next_run(Local::now(), sc.interval, &sc.at)
            .ok()
            .map(|d| d.format(crate::i18n::tr("%m/%d %H:%M", "%d/%m %H:%M")).to_string())
    });
    SyncStatus {
        progress: rt.progress.lock().unwrap().clone(),
        auto_pause: *rt.auto_pause.lock().unwrap(),
        paused: rt.paused.load(Ordering::Relaxed),
        last_sync: rt.last_sync.lock().unwrap().clone(),
        next_sync,
        folders: folder_statuses(rt),
        mounts: rt.mounts.lock().unwrap().values().map(|(_, p)| p.clone()).collect(),
    }
}
