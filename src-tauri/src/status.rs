//! Estado agregado de sincronização (comando `sync_status` e IPC).

use crate::runtime::Runtime;
use chrono::Local;
use rheosync_core::{ipc::FolderStatus, schedule::next_run};
use serde::Serialize;
use std::sync::atomic::Ordering;

#[derive(Serialize)]
pub struct SyncStatus {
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
        paused: rt.paused.load(Ordering::Relaxed),
        last_sync: rt.last_sync.lock().unwrap().clone(),
        next_sync,
        folders: folder_statuses(rt),
        mounts: rt.mounts.lock().unwrap().values().map(|(_, p)| p.clone()).collect(),
    }
}
