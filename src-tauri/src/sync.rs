//! Espelhamento (SDD 3.2): watcher em tempo real, agenda, pausa e execução.

use crate::{i18n, notifier, rclone_runner as rc, runtime::Runtime, status::Progress, tray};
use chrono::Local;
use notify::{RecursiveMode, Watcher};
use rheosync_core::{
    duplicates::find_duplicates,
    filter::rules,
    history,
    rclone::{bwlimit, resync_args, sync_args, SyncArgs},
    runlog::{Dest, Event, Stats},
    schedule::next_run,
    state::{Account, Folder, Settings},
    trash, FilterSet, SyncMode,
};
use serde::Serialize;
use std::{
    fs,
    path::{Path, PathBuf},
    sync::{atomic::Ordering, mpsc::Receiver, Arc},
    thread,
    time::{Duration, Instant, SystemTime},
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
        let (tx, root) = (rt.jobs.clone(), folder.path.clone());
        let (folder, global) = (folder.clone(), s.settings.global_filter.clone());
        let watch_root = root.clone();
        let watcher = notify::recommended_watcher(move |res: notify::Result<notify::Event>| {
            let Ok(ev) = res else { return };
            let relevant = ev.paths.iter().any(|p| {
                let rel = p.strip_prefix(&root).unwrap_or(p);
                !folder.ignores(&global, rel)
            });
            if relevant {
                let _ = tx.send(folder.id.clone());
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

/// Grava o arquivo de filtros. O rclone guarda o hash ao lado dele e exige
/// `--resync` quando o conteúdo muda.
fn write_filters(dir: &Path, folder: &Folder, global: &FilterSet) -> Result<PathBuf, String> {
    let file = dir.join(format!("{}.txt", folder.id));
    let text = rules(&folder.filters.merged(global), &folder.excluded, &folder.only_files);
    fs::create_dir_all(dir)
        .and_then(|_| fs::write(&file, text))
        .map_err(|e| e.to_string())?;
    Ok(file)
}

fn folder_args(
    folder: &Folder,
    settings: &Settings,
    remote: &str,
    filters_file: &Path,
    backup_dir: Option<&Path>,
) -> Vec<String> {
    let limit = bwlimit(settings.bandwidth.as_ref(), settings.bandwidth_schedule.as_ref());
    let mut args = sync_args(&SyncArgs {
        local: &folder.path,
        remote,
        filters_file,
        read_only: folder.read_only,
        bwlimit: limit.as_deref(),
        backup_dir,
        max_delete_percent: settings.max_delete_percent,
        conflict: folder.conflict,
    });
    // Num espelho de arquivos avulsos, uma edição muda "todos os arquivos" e o
    // bisync abortaria. `--force` só enquanto todos existem aqui: apagar a cópia
    // local continua barrado pela trava de exclusões.
    let files = &folder.only_files;
    if !folder.read_only && !files.is_empty() && files.iter().all(|f| folder.path.join(f).is_file()) {
        args.push("--force".into());
    }
    args
}

#[derive(Debug, Default)]
pub struct Round {
    pub stats: Stats,
    pub conflicts: u64,
}

/// Só estes erros pedem `--resync`. Mensagens como "retryable without
/// --resync" não: refazer a base ali ressuscitaria arquivos apagados.
fn needs_resync(error: &str) -> bool {
    error.to_lowercase().contains("must run --resync")
}

/// Uma sincronização completa, refazendo a base do bisync quando ele pede.
pub fn sync_once(
    args: &[String],
    env: &[(String, String)],
    mut on_stats: impl FnMut(&Stats),
) -> Result<Round, String> {
    let mut round = Round::default();
    let mut run = |args: &[String], round: &mut Round| {
        rc::stream(args, env, |event| match event {
            Event::Stats(s) => {
                round.stats = s.clone();
                on_stats(s);
            }
            Event::Conflict(_) => round.conflicts += 1,
            _ => {}
        })
    };
    match run(args, &mut round) {
        Err(e) if args.first().is_some_and(|a| a == "bisync") && needs_resync(&e) => {
            round = Round::default();
            run(&resync_args(args), &mut round)?;
        }
        other => other?,
    }
    Ok(round)
}

#[derive(Debug, Default, PartialEq, Serialize)]
pub struct Preview {
    pub upload: u64,
    pub download: u64,
    pub delete: u64,
}

fn count_files(dir: &Path, root: &Path, folder: &Folder, global: &FilterSet) -> u64 {
    let mut n = 0;
    for entry in fs::read_dir(dir).into_iter().flatten().flatten() {
        let path = entry.path();
        if folder.ignores(global, path.strip_prefix(root).unwrap_or(&path)) {
            continue;
        }
        match entry.file_type() {
            Ok(t) if t.is_dir() => n += count_files(&path, root, folder, global),
            Ok(t) if t.is_file() => n += 1,
            _ => {}
        }
    }
    n
}

/// `--dry-run` da primeira rodada: conta o que subiria, baixaria e seria apagado.
fn dry_run(args: &[String], env: &[(String, String)], read_only: bool) -> Result<Preview, String> {
    let mut full = if read_only { args.to_vec() } else { resync_args(args) };
    full.push("--dry-run".into());
    let mut preview = Preview::default();
    let mut dest = Dest::Local;
    rc::stream(&full, env, |event| match event {
        Event::CopiesTo(d) => dest = *d,
        Event::SkippedCopy if read_only || dest == Dest::Local => preview.download += 1,
        Event::SkippedCopy => preview.upload += 1,
        Event::SkippedDelete => preview.delete += 1,
        _ => {}
    })?;
    Ok(preview)
}

pub fn preview(data_dir: &Path, folder: &Folder, account: &Account, settings: &Settings) -> Result<Preview, String> {
    let (env, remote) = rc::folder_env(account, folder)?;
    // Área própria: a prévia não toca nos filtros nem nas listagens reais.
    let scratch = data_dir.join("preview");
    let _ = fs::remove_dir_all(&scratch);
    let result = preview_in(&scratch, folder, settings, &env, &remote);
    let _ = fs::remove_dir_all(&scratch);
    result
}

fn preview_in(
    scratch: &Path,
    folder: &Folder,
    settings: &Settings,
    env: &[(String, String)],
    remote: &str,
) -> Result<Preview, String> {
    match rc::run(&["lsf".into(), remote.into(), "--max-depth".into(), "1".into()], env) {
        Ok(_) => {}
        // Pasta ainda não existe no Drive: tudo que há aqui subiria.
        Err(e) if e.contains("directory not found") => {
            let upload = if folder.read_only {
                0
            } else {
                count_files(&folder.path, &folder.path, folder, &settings.global_filter)
            };
            return Ok(Preview { upload, ..Preview::default() });
        }
        Err(e) => return Err(e.lines().last().unwrap_or("rclone").to_string()),
    }
    let filters = write_filters(scratch, folder, &settings.global_filter)?;
    let mut args = folder_args(folder, settings, remote, &filters, None);
    if !folder.read_only {
        args.extend(["--workdir".into(), scratch.join("work").to_string_lossy().into_owned()]);
    }
    dry_run(&args, env, folder.read_only)
}

fn sync_folder(
    rt: &Runtime,
    folder: &Folder,
    account: &Account,
    settings: &Settings,
) -> Result<Round, String> {
    let (env, remote) = rc::folder_env(account, folder)?;
    let filters = write_filters(&rt.data_dir.join("filters"), folder, &settings.global_filter)?;
    let backup = settings
        .trash_days
        .map(|_| trash::run_dir(&rt.data_dir.join("trash").join(&folder.id), SystemTime::now()));
    // O bisync falha se a pasta ainda não existe no Drive. Somente leitura
    // nunca escreve no remoto.
    if !folder.read_only {
        rc::run(&["mkdir".into(), remote.clone()], &env)?;
    }
    let args = folder_args(folder, settings, &remote, &filters, backup.as_deref());
    let local = folder.path.to_string_lossy().into_owned();
    sync_once(&args, &env, |s| {
        *rt.progress.lock().unwrap() = Some(Progress {
            folder: local.clone(),
            file: s.transferring.first().map(|t| t.name.clone()).unwrap_or_default(),
            bytes: s.bytes,
            total_bytes: s.total_bytes,
            speed: s.speed,
            eta: s.eta,
        });
    })
}

pub fn run_folder(app: &AppHandle, rt: &Runtime, folder_id: &str) {
    let (folder, account, settings) = {
        let s = rt.state.lock().unwrap();
        let Some(folder) = s.folders.iter().find(|f| f.id == folder_id).cloned() else { return };
        let Some(account) = s.accounts.iter().find(|a| a.id == folder.account_id).cloned() else { return };
        (folder, account, s.settings.clone())
    };
    if rt.paused.load(Ordering::Relaxed)
        || rt.auto_pause.lock().unwrap().is_some()
        || rt.paused_folders.lock().unwrap().contains(folder_id)
    {
        rt.set_status(folder_id, "paused");
        return;
    }
    rt.set_status(folder_id, "syncing");
    tray::refresh(rt);

    let started = Instant::now();
    let result = sync_folder(rt, &folder, &account, &settings);
    *rt.progress.lock().unwrap() = None;

    let name = basename(&folder.path);
    let mut entry = history::Entry {
        time: Local::now().to_rfc3339(),
        folder: folder.path.to_string_lossy().into_owned(),
        seconds: started.elapsed().as_secs(),
        ..history::Entry::default()
    };
    match result {
        Ok(round) => {
            rt.set_status(folder_id, "synced");
            *rt.last_sync.lock().unwrap() = Some(Local::now().format("%H:%M").to_string());
            entry.ok = true;
            entry.transferred = round.stats.transfers;
            entry.deleted = round.stats.deletes;
            entry.errors = round.stats.errors;
            entry.bytes = round.stats.bytes;
            entry.conflicts = round.conflicts;
            if round.conflicts > 0 {
                notifier::send(app, i18n::tr("File conflict", "Conflito de arquivo"), &i18n::trf("Folder {name}: file changed on both sides.", "Pasta {name}: arquivo alterado nos dois lados.", &[("name", &name)]));
            }
            if settings.warn_duplicates {
                warn_duplicates(app, &folder, &settings.global_filter);
            }
        }
        Err(e) => {
            let line = e.lines().find(|l| !l.contains("Bisync aborted")).unwrap_or("error");
            let short: String = line.chars().take(160).collect();
            rt.set_status(folder_id, &format!("error: {short}"));
            notifier::send(app, i18n::tr("Sync error", "Erro de sincronização"), &format!("{name}: {short}"));
            entry.errors = 1;
            entry.message = short;
        }
    }
    if let Err(e) = history::append(&rt.history_path(), &entry) {
        eprintln!("history: {e}");
    }
    tray::refresh(rt);
}

fn collect_files(dir: &Path, folder: &Folder, global: &FilterSet, out: &mut Vec<PathBuf>) {
    for entry in fs::read_dir(dir).into_iter().flatten().flatten() {
        let path = entry.path();
        if folder.ignores(global, path.strip_prefix(&folder.path).unwrap_or(&path)) || out.len() >= MAX_HASHED_FILES {
            continue;
        }
        match entry.metadata() {
            Ok(m) if m.is_dir() => collect_files(&path, folder, global, out),
            Ok(m) if m.is_file() && m.len() <= MAX_HASHED_BYTES => out.push(path),
            _ => {}
        }
    }
}

fn warn_duplicates(app: &AppHandle, folder: &Folder, global: &FilterSet) {
    let mut files = Vec::new();
    collect_files(&folder.path, folder, global, &mut files);
    if let Ok(groups) = find_duplicates(&files) {
        if !groups.is_empty() {
            notifier::send(app, i18n::tr("Duplicate files", "Arquivos duplicados"), &i18n::trf("{n} group(s) of identical files in {name}.", "{n} grupo(s) de arquivos idênticos em {name}.", &[("n", &groups.len().to_string()), ("name", &basename(&folder.path))]));
        }
    }
}

// Roda o rclone de verdade (sidecar) em duas pastas locais: o "remoto" é a
// pasta `b`, sem conta nem rede.
#[cfg(test)]
mod tests {
    use super::*;
    use rheosync_core::{conflict, state::ConflictPolicy};

    struct World {
        dir: tempfile::TempDir,
        folder: Folder,
        settings: Settings,
    }

    impl World {
        fn new() -> Option<World> {
            rc::rclone_path()?;
            let dir = tempfile::tempdir().unwrap();
            let local = dir.path().join("a");
            fs::create_dir_all(&local).unwrap();
            let folder = Folder { id: "t".into(), path: local, ..Folder::default() };
            Some(World { dir, folder, settings: Settings::default() })
        }

        fn a(&self, rel: &str) -> PathBuf {
            self.dir.path().join("a").join(rel)
        }

        fn b(&self, rel: &str) -> PathBuf {
            self.dir.path().join("b").join(rel)
        }

        fn remote(&self) -> String {
            self.b("").to_string_lossy().replace('\\', "/")
        }

        fn put(path: PathBuf, text: &str) {
            fs::create_dir_all(path.parent().unwrap()).unwrap();
            fs::write(path, text).unwrap();
        }

        fn sync(&self) -> Result<Round, String> {
            let filters = write_filters(&self.dir.path().join("filters"), &self.folder, &self.settings.global_filter)?;
            rc::run(&["mkdir".into(), self.remote()], &[])?;
            let trash = self.dir.path().join("trash");
            let mut args = folder_args(&self.folder, &self.settings, &self.remote(), &filters, Some(&trash));
            args.extend(["--workdir".into(), self.dir.path().join("work").to_string_lossy().into_owned()]);
            sync_once(&args, &[], |_| {})
        }

        fn pause() {
            thread::sleep(Duration::from_millis(1100));
        }
    }

    #[test]
    fn preview_counts_and_changes_nothing() {
        let Some(w) = World::new() else { return };
        World::put(w.a("up.txt"), "1");
        World::put(w.a("skip.log"), "1");
        let mut settings = w.settings.clone();
        settings.global_filter = FilterSet::new(vec![], vec!["log".into()]);
        // Remoto inexistente: só o que subiria.
        let p = preview_in(&w.dir.path().join("p"), &w.folder, &settings, &[], &w.remote()).unwrap();
        assert_eq!(p, Preview { upload: 1, download: 0, delete: 0 });
        assert!(!w.b("").exists());
        World::put(w.b("down.txt"), "22");
        World::put(w.b("down2.txt"), "22");
        let p = preview_in(&w.dir.path().join("p"), &w.folder, &settings, &[], &w.remote()).unwrap();
        assert_eq!(p, Preview { upload: 1, download: 2, delete: 0 });
        assert!(!w.a("down.txt").exists() && !w.b("up.txt").exists());
    }

    #[test]
    fn first_sync_creates_remote_and_filter_change_keeps_files() {
        let Some(mut w) = World::new() else { return };
        World::put(w.a("keep.txt"), "k");
        World::put(w.a("sub/s.txt"), "s");
        let first = w.sync().unwrap();
        assert_eq!(first.stats.transfers, 2);
        assert!(w.b("sub/s.txt").exists());

        // Excluir uma subpasta não pode apagar nada em nenhum lado.
        w.folder.excluded = vec!["sub".into()];
        w.sync().unwrap();
        assert!(w.a("sub/s.txt").exists() && w.b("sub/s.txt").exists());

        // E depois disso a sincronização normal continua.
        World::put(w.a("new.txt"), "n");
        w.sync().unwrap();
        assert!(w.b("new.txt").exists());
    }

    #[test]
    fn conflict_keeps_both_and_resolution_syncs_without_loss() {
        let Some(w) = World::new() else { return };
        for i in 0..4 {
            World::put(w.a(&format!("other{i}.txt")), "o");
        }
        World::put(w.a("f.txt"), "base");
        w.sync().unwrap();
        World::pause();
        World::put(w.a("f.txt"), "local edit");
        World::pause();
        World::put(w.b("f.txt"), "remote edit!");
        let round = w.sync().unwrap();
        assert_eq!(round.conflicts, 1);

        let groups = conflict::scan(&w.folder.path, &|_| false);
        assert_eq!(groups.len(), 1);
        let remote = groups[0].versions.iter().find(|v| v.kind == "remote").unwrap().path.clone();
        let trash = w.dir.path().join("trash-ui");
        conflict::resolve(&w.folder.path, "f.txt", Some(&remote), &trash, SystemTime::now()).unwrap();
        w.sync().unwrap();
        assert_eq!(fs::read_to_string(w.b("f.txt")).unwrap(), "remote edit!");
        assert!(!w.b("f.txt.conflict1").exists() && !w.b("f.txt.conflict2").exists());
    }

    #[test]
    fn newer_policy_wins_and_keeps_the_loser() {
        let Some(mut w) = World::new() else { return };
        w.folder.conflict = ConflictPolicy::Newer;
        World::put(w.a("untouched.txt"), "u");
        World::put(w.a("f.txt"), "base");
        w.sync().unwrap();
        World::pause();
        World::put(w.a("f.txt"), "older");
        World::pause();
        World::put(w.b("f.txt"), "the newer one");
        w.sync().unwrap();
        assert_eq!(fs::read_to_string(w.a("f.txt")).unwrap(), "the newer one");
        assert_eq!(fs::read_to_string(w.a("f.txt.conflict1")).unwrap(), "older");
    }

    #[test]
    fn only_selected_file_is_mirrored() {
        let Some(mut w) = World::new() else { return };
        World::put(w.b("want.txt"), "w");
        World::put(w.b("other.txt"), "o");
        w.folder.only_files = vec!["want.txt".into()];
        w.sync().unwrap();
        assert!(w.a("want.txt").exists() && !w.a("other.txt").exists());
        assert!(w.b("other.txt").exists());

        // Editar o único arquivo sincroniza de volta.
        World::pause();
        World::put(w.a("want.txt"), "edited offline");
        w.sync().unwrap();
        assert_eq!(fs::read_to_string(w.b("want.txt")).unwrap(), "edited offline");

        // Apagar a cópia local não apaga o do Drive.
        World::pause();
        fs::remove_file(w.a("want.txt")).unwrap();
        let _ = w.sync();
        assert!(w.b("want.txt").exists());
    }

    #[test]
    fn deletions_are_not_resurrected_by_a_retryable_error() {
        assert!(!needs_resync("Bisync aborted. Error is retryable without --resync due to --resilient mode."));
        assert!(needs_resync("Bisync critical error: filters file has changed (must run --resync): x"));
        assert!(needs_resync("Bisync aborted. Must run --resync to recover."));
    }
}
