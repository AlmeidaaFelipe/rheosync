//! Espelhamento (SDD 3.2): watcher em tempo real, agenda, pausa e execução.

use crate::{i18n, notifier, rclone_runner as rc, runtime::Runtime, tray};
use chrono::Local;
use notify::{RecursiveMode, Watcher};
use rheosync_core::{
    duplicates::find_duplicates,
    rclone::{remote_name, sync_args},
    schedule::next_run,
    state::Folder,
    trash, FilterSet, SyncMode,
};
use std::{
    fs,
    path::{Path, PathBuf},
    sync::{atomic::Ordering, mpsc::Receiver, Arc},
    thread,
    time::{Duration, SystemTime},
};
use tauri::AppHandle;

const DEBOUNCE: Duration = Duration::from_secs(2);
const MAX_HASHED_FILES: usize = 3000;
const MAX_HASHED_BYTES: u64 = 50 * 1024 * 1024;

pub fn spawn_worker(app: AppHandle, rt: Arc<Runtime>, rx: Receiver<String>) {
    thread::spawn(move || {
        while let Ok(first) = rx.recv() {
            thread::sleep(DEBOUNCE);
            let mut ids = vec![first];
            ids.extend(rx.try_iter());
            ids.sort();
            ids.dedup();
            for id in ids {
                run_folder(&app, &rt, &id);
            }
        }
    });
}

/// Dispara as pastas na agenda e limpa a lixeira de hora em hora.
pub fn spawn_scheduler(rt: Arc<Runtime>) {
    thread::spawn(move || {
        let mut next = None;
        let mut last_purge = SystemTime::UNIX_EPOCH;
        loop {
            thread::sleep(Duration::from_secs(5));
            let (schedule, trash_days, ids) = {
                let s = rt.state.lock().unwrap();
                (
                    s.settings.schedule.clone(),
                    s.settings.trash_days,
                    mirror_ids(&s.folders),
                )
            };
            match schedule {
                None => next = None,
                Some(sc) => {
                    let now = Local::now();
                    match next {
                        Some(n) if now >= n => {
                            enqueue(&rt, &ids);
                            next = next_run(now, sc.interval, &sc.at).ok();
                        }
                        Some(_) => {}
                        None => next = next_run(now, sc.interval, &sc.at).ok(),
                    }
                }
            }
            if let Some(days) = trash_days {
                if last_purge.elapsed().map_or(true, |e| e > Duration::from_secs(3600)) {
                    last_purge = SystemTime::now();
                    let root = rt.data_dir.join("trash");
                    for entry in fs::read_dir(&root).into_iter().flatten().flatten() {
                        let _ = trash::purge(&entry.path(), days, SystemTime::now());
                    }
                }
            }
        }
    });
}

fn mirror_ids(folders: &[Folder]) -> Vec<String> {
    folders.iter().filter(|f| f.mode == SyncMode::Mirror).map(|f| f.id.clone()).collect()
}

pub fn enqueue(rt: &Runtime, ids: &[String]) {
    for id in ids {
        let _ = rt.jobs.send(id.clone());
    }
}

pub fn enqueue_all(rt: &Runtime) {
    let ids = mirror_ids(&rt.state.lock().unwrap().folders);
    enqueue(rt, &ids);
}

/// Recria os watchers. Com agendamento ativo ou pausa global o watcher fica
/// desligado por completo (decisão do SDD 6.8).
pub fn restart_watchers(rt: &Runtime) {
    let mut watchers = rt.watchers.lock().unwrap();
    watchers.clear();
    let s = rt.state.lock().unwrap();
    if s.settings.schedule.is_some() || rt.paused.load(Ordering::Relaxed) {
        return;
    }
    for folder in s.folders.iter().filter(|f| f.mode == SyncMode::Mirror) {
        let (tx, id, root) = (rt.jobs.clone(), folder.id.clone(), folder.path.clone());
        let mut filters = folder.filters.clone();
        filters.names.extend(s.settings.global_filter.names.clone());
        filters.extensions.extend(s.settings.global_filter.extensions.clone());
        let watch_root = root.clone();
        let watcher = notify::recommended_watcher(move |res: notify::Result<notify::Event>| {
            let Ok(ev) = res else { return };
            let relevant = ev.paths.iter().any(|p| {
                let rel = p.strip_prefix(&root).unwrap_or(p);
                !filters.excludes(rel)
            });
            if relevant {
                let _ = tx.send(id.clone());
            }
        });
        if let Ok(mut w) = watcher {
            if w.watch(&watch_root, RecursiveMode::Recursive).is_ok() {
                watchers.push(w);
            }
        }
    }
}

fn basename(p: &Path) -> String {
    p.file_name().map(|n| n.to_string_lossy().into_owned()).unwrap_or_default()
}

pub fn run_folder(app: &AppHandle, rt: &Runtime, folder_id: &str) {
    let (folder, account, settings) = {
        let s = rt.state.lock().unwrap();
        let Some(folder) = s.folders.iter().find(|f| f.id == folder_id).cloned() else { return };
        let Some(account) = s.accounts.iter().find(|a| a.id == folder.account_id).cloned() else { return };
        (folder, account, s.settings.clone())
    };
    if rt.paused.load(Ordering::Relaxed) || rt.paused_folders.lock().unwrap().contains(folder_id) {
        rt.set_status(folder_id, "paused");
        return;
    }
    rt.set_status(folder_id, "syncing");
    tray::refresh(rt);

    let mut filters = folder.filters.clone();
    filters.names.extend(settings.global_filter.names.clone());
    filters.extensions.extend(settings.global_filter.extensions.clone());
    let trash_dir = settings.trash_days.map(|_| rt.data_dir.join("trash").join(&folder.id));
    let remote_path = format!("{}:{}", remote_name(&account.id), basename(&folder.path));
    let args = sync_args(
        &folder.path, &remote_path, &filters, folder.read_only,
        settings.bandwidth.as_ref(), trash_dir.as_deref(), settings.max_delete_percent,
    );

    let result = rc::account_env(&account).and_then(|env| {
        rc::run(&args, &env).or_else(|e| {
            if !folder.read_only && e.contains("--resync") {
                let mut retry = args.clone();
                retry.push("--resync".into());
                rc::run(&retry, &env)
            } else {
                Err(e)
            }
        })
    });

    match result {
        Ok(out) => {
            rt.set_status(folder_id, "synced");
            *rt.last_sync.lock().unwrap() = Some(Local::now().format("%H:%M").to_string());
            if out.to_lowercase().contains("conflict") {
                notifier::send(app, i18n::tr("File conflict", "Conflito de arquivo"), &i18n::trf("Folder {name}: file changed on both sides.", "Pasta {name}: arquivo alterado nos dois lados.", &[("name", &basename(&folder.path))]));
            }
            if settings.warn_duplicates {
                warn_duplicates(app, &folder.path, &filters);
            }
        }
        Err(e) => {
            let short: String = e.lines().last().unwrap_or("error").chars().take(160).collect();
            rt.set_status(folder_id, &format!("error: {short}"));
            notifier::send(app, i18n::tr("Sync error", "Erro de sincronização"), &format!("{}: {short}", basename(&folder.path)));
        }
    }
    tray::refresh(rt);
}

fn collect_files(dir: &Path, filters: &FilterSet, root: &Path, out: &mut Vec<PathBuf>) {
    for entry in fs::read_dir(dir).into_iter().flatten().flatten() {
        let path = entry.path();
        if filters.excludes(path.strip_prefix(root).unwrap_or(&path)) || out.len() >= MAX_HASHED_FILES {
            continue;
        }
        match entry.metadata() {
            Ok(m) if m.is_dir() => collect_files(&path, filters, root, out),
            Ok(m) if m.is_file() && m.len() <= MAX_HASHED_BYTES => out.push(path),
            _ => {}
        }
    }
}

fn warn_duplicates(app: &AppHandle, root: &Path, filters: &FilterSet) {
    let mut files = Vec::new();
    collect_files(root, filters, root, &mut files);
    if let Ok(groups) = find_duplicates(&files) {
        if !groups.is_empty() {
            notifier::send(app, i18n::tr("Duplicate files", "Arquivos duplicados"), &i18n::trf("{n} group(s) of identical files in {name}.", "{n} grupo(s) de arquivos idênticos em {name}.", &[("n", &groups.len().to_string()), ("name", &basename(root))]));
        }
    }
}
