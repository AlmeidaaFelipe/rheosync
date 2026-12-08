//! Execução do rclone (sidecar) e credenciais por conta.
//!
//! Tokens OAuth ficam só no cofre do SO (`keyring`); o remote é montado
//! em variáveis de ambiente por processo — nada é escrito em rclone.conf.

use rheosync_core::{
    rclone::remote_name,
    runlog::{parse_line, Event, Stats},
    state::{Account, Folder},
};
use std::{
    io::{BufRead, BufReader, Read},
    path::PathBuf,
    process::{Child, Command, Stdio},
    sync::atomic::{AtomicBool, Ordering},
    thread,
    time::{Duration, Instant},
};

const KEYRING_SERVICE: &str = "rheosync";

pub fn rclone_path() -> Option<PathBuf> {
    // Override por env e caminho do repo só em dev: em release o rclone é
    // sempre o sidecar empacotado ao lado do executável.
    if cfg!(debug_assertions) {
        if let Ok(p) = std::env::var("RHEOSYNC_RCLONE") {
            return Some(PathBuf::from(p));
        }
    }
    let exe_dir = std::env::current_exe().ok()?.parent()?.to_path_buf();
    let ext = if cfg!(windows) { ".exe" } else { "" };
    let mut candidates = vec![exe_dir.join(format!("rclone{ext}"))];
    // Dev: binário baixado por scripts/fetch-rclone.ps1.
    if let Some(manifest) = option_env!("CARGO_MANIFEST_DIR").filter(|_| cfg!(debug_assertions)) {
        candidates.push(
            PathBuf::from(manifest)
                .join("binaries")
                .join(format!("rclone-{}{ext}", target_triple())),
        );
    }
    candidates.into_iter().find(|p| p.exists())
}

fn target_triple() -> &'static str {
    if cfg!(all(windows, target_arch = "x86_64")) {
        "x86_64-pc-windows-msvc"
    } else if cfg!(all(target_os = "macos", target_arch = "aarch64")) {
        "aarch64-apple-darwin"
    } else if cfg!(target_os = "macos") {
        "x86_64-apple-darwin"
    } else {
        "x86_64-unknown-linux-gnu"
    }
}

pub fn command(args: &[String], env: &[(String, String)]) -> Result<Command, String> {
    let path = rclone_path()
        .ok_or(crate::i18n::tr("rclone not found. Run scripts/fetch-rclone.ps1 or set RHEOSYNC_RCLONE.", "rclone não encontrado. Rode scripts/fetch-rclone.ps1 ou defina RHEOSYNC_RCLONE."))?;
    let mut cmd = Command::new(path);
    cmd.args(args).stdin(Stdio::null());
    crate::proxy::apply(&mut cmd);
    cmd.envs(env.iter().cloned());
    #[cfg(windows)]
    {
        use std::os::windows::process::CommandExt;
        cmd.creation_flags(0x0800_0000); // CREATE_NO_WINDOW
    }
    Ok(cmd)
}

/// Job do Windows que encerra o rclone se o app morrer de qualquer jeito: um
/// rclone órfão deixa a unidade montada e trava o `rclone.exe` na atualização.
/// `SILENT_BREAKAWAY` deixa de fora o que o rclone abrir (o navegador do login).
#[cfg(windows)]
fn kill_on_close_job() -> windows::core::Result<windows::Win32::Foundation::HANDLE> {
    use windows::Win32::System::JobObjects::{
        CreateJobObjectW, JobObjectExtendedLimitInformation, SetInformationJobObject,
        JOBOBJECT_EXTENDED_LIMIT_INFORMATION, JOB_OBJECT_LIMIT_KILL_ON_JOB_CLOSE,
        JOB_OBJECT_LIMIT_SILENT_BREAKAWAY_OK,
    };
    let mut info = JOBOBJECT_EXTENDED_LIMIT_INFORMATION::default();
    info.BasicLimitInformation.LimitFlags =
        JOB_OBJECT_LIMIT_KILL_ON_JOB_CLOSE | JOB_OBJECT_LIMIT_SILENT_BREAKAWAY_OK;
    unsafe {
        let job = CreateJobObjectW(None, windows::core::PCWSTR::null())?;
        SetInformationJobObject(
            job,
            JobObjectExtendedLimitInformation,
            std::ptr::from_ref(&info).cast(),
            std::mem::size_of_val(&info) as u32,
        )?;
        Ok(job)
    }
}

#[cfg(windows)]
fn app_job() -> Option<windows::Win32::Foundation::HANDLE> {
    // O handle nunca é fechado: o Windows fecha quando o processo termina.
    static JOB: std::sync::OnceLock<Option<usize>> = std::sync::OnceLock::new();
    JOB.get_or_init(|| kill_on_close_job().ok().map(|h| h.0 as usize))
        .map(|h| windows::Win32::Foundation::HANDLE(h as *mut _))
}

/// Todo rclone nasce por aqui, para não sobreviver ao app.
pub fn spawn(cmd: &mut Command) -> std::io::Result<Child> {
    let child = cmd.spawn()?;
    #[cfg(windows)]
    {
        use std::os::windows::io::AsRawHandle;
        use windows::Win32::{Foundation::HANDLE, System::JobObjects::AssignProcessToJobObject};
        if let Some(job) = app_job() {
            // Falha aqui não impede o uso; só perde a garantia acima.
            if let Err(e) = unsafe { AssignProcessToJobObject(job, HANDLE(child.as_raw_handle())) } {
                eprintln!("job object: {e}");
            }
        }
    }
    Ok(child)
}

/// Executa e devolve stdout; em falha devolve stderr.
pub fn run(args: &[String], env: &[(String, String)]) -> Result<String, String> {
    let mut cmd = command(args, env)?;
    cmd.stdout(Stdio::piped()).stderr(Stdio::piped());
    let out = spawn(&mut cmd)
        .and_then(Child::wait_with_output)
        .map_err(|e| format!("falha ao executar rclone: {e}"))?;
    let stdout = String::from_utf8_lossy(&out.stdout).into_owned();
    let stderr = String::from_utf8_lossy(&out.stderr).into_owned();
    if out.status.success() {
        Ok(format!("{stdout}{stderr}"))
    } else {
        Err(format!("{stderr}{stdout}").trim().to_string())
    }
}

/// Como `run`, mas com log JSON lido linha a linha enquanto o rclone trabalha.
pub fn stream(args: &[String], env: &[(String, String)], on_event: impl FnMut(&Event)) -> Result<(), String> {
    stream_until(args, env, &|| false, None, on_event)
}

/// Como `stream`, mas encerra o rclone quando `stop` virar true (pausa).
pub fn stream_until(
    args: &[String],
    env: &[(String, String)],
    stop: &dyn Fn() -> bool,
    mut log: Option<&mut RunLog>,
    mut on_event: impl FnMut(&Event),
) -> Result<(), String> {
    let mut full = args.to_vec();
    full.extend(["--use-json-log", "-v", "--stats", "1s"].map(String::from));
    let mut cmd = command(&full, env)?;
    let secrets = secret_values(&cmd);
    if let Some(log) = log.as_deref_mut() {
        log.write(&format!("rclone {}", args.join(" ")), &secrets);
    }
    let mut child = spawn(cmd.stdout(Stdio::null()).stderr(Stdio::piped()))
        .map_err(|e| format!("falha ao executar rclone: {e}"))?;
    let mut reader = BufReader::new(child.stderr.take().ok_or("stderr")?);
    let mut errors: Vec<String> = Vec::new();
    let mut plain: Vec<String> = Vec::new();
    let mut buf = Vec::new();
    loop {
        buf.clear();
        match reader.read_until(b'\n', &mut buf) {
            Ok(0) | Err(_) => break,
            Ok(_) => {}
        }
        // `--stats 1s` garante uma linha por segundo, então a pausa pega logo.
        if stop() {
            let _ = child.kill();
            let _ = child.wait();
            if let Some(log) = log.as_deref_mut() {
                log.write("interrompido pela pausa", &secrets);
            }
            return Err(CANCELED_ERROR.to_string());
        }
        let line = String::from_utf8_lossy(&buf);
        let event = parse_line(&line);
        if let Some(log) = log.as_deref_mut() {
            match &event {
                Some(Event::Stats(s)) => log.stats(s, &secrets),
                _ => log.write(line.trim_end(), &secrets),
            }
        }
        match event {
            Some(event) => {
                if let Event::Error(e) = &event {
                    errors.push(e.clone());
                }
                on_event(&event);
            }
            None if !line.trim_start().starts_with('{') && !line.trim().is_empty() => {
                plain.push(line.trim().to_string());
            }
            None => {}
        }
    }
    let status = child.wait().map_err(|e| e.to_string())?;
    if let Some(log) = log {
        log.write(&format!("fim: {status}"), &secrets);
    }
    if status.success() {
        return Ok(());
    }
    let all = if errors.is_empty() { plain } else { errors };
    Err(if all.is_empty() { format!("rclone: {status}") } else { all.join("\n") })
}

/// Valores que nunca podem ir para o log: tokens, segredos, senhas e proxy.
fn secret_values(cmd: &Command) -> Vec<String> {
    let mut out = Vec::new();
    for (key, value) in cmd.get_envs() {
        let key = key.to_string_lossy().to_uppercase();
        let Some(value) = value.map(|v| v.to_string_lossy().into_owned()) else { continue };
        if !["TOKEN", "SECRET", "PASS", "PROXY"].iter().any(|k| key.contains(k)) {
            continue;
        }
        // O token é um JSON: um erro pode citar só um dos campos.
        if let Ok(serde_json::Value::Object(fields)) = serde_json::from_str(&value) {
            out.extend(fields.values().filter_map(|v| v.as_str()).map(String::from));
        }
        out.push(value);
    }
    out
}

const LOG_MAX: u64 = 10 * 1024 * 1024;
const STATS_EVERY: Duration = Duration::from_secs(60);

/// Log do rclone em arquivo, para diagnosticar rodadas paradas. Guarda o
/// arquivo atual e o anterior (`.old`); falha de escrita não afeta a sync.
pub struct RunLog {
    path: PathBuf,
    file: Option<std::fs::File>,
    size: u64,
    last_stats: Option<Instant>,
}

impl RunLog {
    pub fn open(path: PathBuf) -> Self {
        let mut log = RunLog { path, file: None, size: 0, last_stats: None };
        log.rotate();
        log
    }

    fn rotate(&mut self) {
        self.file = None;
        if let Some(dir) = self.path.parent() {
            let _ = std::fs::create_dir_all(dir);
        }
        let _ = std::fs::rename(&self.path, self.path.with_extension("old"));
        self.file = std::fs::File::create(&self.path).ok();
        self.size = 0;
    }

    fn write(&mut self, line: &str, secrets: &[String]) {
        use std::io::Write;
        if self.size > LOG_MAX {
            self.rotate();
        }
        let time = chrono::Local::now().format("%F %T");
        let text = format!("{time} {}\n", crate::diagnostics::redact(line, secrets, ""));
        if let Some(file) = &mut self.file {
            let _ = file.write_all(text.as_bytes());
            self.size += text.len() as u64;
        }
    }

    /// O rclone manda um resumo por segundo; no arquivo basta um por minuto.
    fn stats(&mut self, s: &Stats, secrets: &[String]) {
        if self.last_stats.is_some_and(|t| t.elapsed() < STATS_EVERY) {
            return;
        }
        self.last_stats = Some(Instant::now());
        let line = format!(
            "stats listed={} checks={} transfers={} bytes={}/{} errors={}",
            s.listed, s.checks, s.transfers, s.bytes, s.total_bytes, s.errors
        );
        self.write(&line, secrets);
    }
}

/// Marcador do erro devolvido por `run_with_timeout` quando o prazo estoura.
pub const TIMEOUT_ERROR: &str = "tempo esgotado";

/// Marcador do erro de rclone encerrado a pedido (`cancel` ou `stop`).
pub const CANCELED_ERROR: &str = "cancelado";

/// Como `run`, mas encerra o processo se passar de `timeout` ou se `cancel` virar true.
pub fn run_with_timeout(
    args: &[String],
    env: &[(String, String)],
    timeout: Duration,
    cancel: &AtomicBool,
) -> Result<String, String> {
    let mut child = spawn(command(args, env)?.stdout(Stdio::piped()).stderr(Stdio::piped()))
        .map_err(|e| format!("falha ao executar rclone: {e}"))?;
    let drain = |pipe: Option<Box<dyn Read + Send>>| {
        thread::spawn(move || {
            let mut buf = Vec::new();
            if let Some(mut p) = pipe {
                let _ = p.read_to_end(&mut buf);
            }
            String::from_utf8_lossy(&buf).into_owned()
        })
    };
    let out = drain(child.stdout.take().map(|p| Box::new(p) as _));
    let err = drain(child.stderr.take().map(|p| Box::new(p) as _));

    let start = Instant::now();
    let status = loop {
        match child.try_wait().map_err(|e| e.to_string())? {
            Some(status) => break status,
            None if cancel.load(Ordering::Relaxed) || start.elapsed() >= timeout => {
                let canceled = cancel.load(Ordering::Relaxed);
                let _ = child.kill();
                let _ = child.wait();
                return Err(if canceled { CANCELED_ERROR } else { TIMEOUT_ERROR }.to_string());
            }
            None => thread::sleep(Duration::from_millis(200)),
        }
    };
    let (stdout, stderr) = (out.join().unwrap_or_default(), err.join().unwrap_or_default());
    if status.success() {
        Ok(format!("{stdout}{stderr}"))
    } else {
        Err(format!("{stderr}{stdout}").trim().to_string())
    }
}

pub fn save_token(account_id: &str, token: &str) -> Result<(), String> {
    keyring::Entry::new(KEYRING_SERVICE, account_id)
        .and_then(|e| e.set_password(token))
        .map_err(|e| format!("cofre do sistema: {e}"))
}

pub fn delete_token(account_id: &str) {
    if let Ok(e) = keyring::Entry::new(KEYRING_SERVICE, account_id) {
        let _ = e.delete_credential();
    }
}

pub fn client_credentials(backend: &str) -> Option<(String, String)> {
    let key = backend.to_uppercase();
    let id = std::env::var(format!("RHEOSYNC_{key}_CLIENT_ID")).ok();
    let secret = std::env::var(format!("RHEOSYNC_{key}_CLIENT_SECRET")).ok();
    match (id, secret) {
        (Some(id), Some(secret)) => Some((id, secret)),
        _ => embedded_credentials(backend),
    }
}

/// Client OAuth embutido na compilação (build de release): o usuário final só
/// instala o app, sem configurar variáveis. Em app "Desktop" o secret do
/// Google não é confidencial (o próprio Google documenta isso).
fn embedded_credentials(backend: &str) -> Option<(String, String)> {
    match backend {
        "drive" => Some((
            option_env!("RHEOSYNC_DRIVE_CLIENT_ID")?.to_string(),
            option_env!("RHEOSYNC_DRIVE_CLIENT_SECRET")?.to_string(),
        )),
        _ => None,
    }
}

/// Variáveis `RCLONE_CONFIG_<REMOTE>_*` que definem o remote da conta.
pub fn account_env(account: &Account) -> Result<Vec<(String, String)>, String> {
    let token = keyring::Entry::new(KEYRING_SERVICE, &account.id)
        .and_then(|e| e.get_password())
        .map_err(|e| crate::i18n::trf("token for account {email} unavailable: {e}", "token da conta {email} indisponível: {e}", &[("email", &account.email), ("e", &e.to_string())]))?;
    let backend = account.provider.rclone_backend();
    let prefix = format!("RCLONE_CONFIG_{}_", remote_name(&account.id).to_uppercase());
    let mut env = vec![
        (format!("{prefix}TYPE"), backend.to_string()),
        (format!("{prefix}TOKEN"), token),
    ];
    if let Some((id, secret)) = client_credentials(backend) {
        env.push((format!("{prefix}CLIENT_ID"), id));
        env.push((format!("{prefix}CLIENT_SECRET"), secret));
    }
    Ok(env)
}

/// Ambiente e destino remoto de uma pasta espelhada (cifrado ou não).
pub fn folder_env(account: &Account, folder: &Folder) -> Result<(Vec<(String, String)>, String), String> {
    let mut env = account_env(account)?;
    let base = format!("{}:{}", remote_name(&account.id), folder.remote_subpath());
    if !folder.encrypted {
        return Ok((env, base));
    }
    let (more, remote) = crate::vault::crypt_env(&folder.id, &base, &crate::vault::password(&folder.id)?)?;
    env.extend(more);
    Ok((env, remote))
}

#[cfg(all(test, windows))]
mod tests {
    use super::*;

    #[test]
    fn run_log_hides_secrets_and_keeps_the_previous_file() {
        let dir = tempfile::tempdir().unwrap();
        let path = dir.path().join("logs").join("f.log");
        let mut cmd = Command::new("rclone");
        cmd.env("RCLONE_CONFIG_X_TOKEN", r#"{"access_token":"abc-secret-123"}"#).env("RCLONE_X", "visible");
        let secrets = secret_values(&cmd);
        RunLog::open(path.clone()).write("error abc-secret-123 visible", &secrets);
        let text = std::fs::read_to_string(&path).unwrap();
        assert!(text.contains("visible") && !text.contains("abc-secret-123"), "{text}");
        RunLog::open(path.clone());
        assert!(std::fs::read_to_string(path.with_extension("old")).unwrap().contains("error"));
    }

    #[test]
    fn spawned_processes_join_the_kill_on_close_job() {
        use std::os::windows::io::AsRawHandle;
        use windows::Win32::{Foundation::HANDLE, System::JobObjects::IsProcessInJob};
        let mut child = spawn(Command::new("ping").args(["-n", "30", "127.0.0.1"]).stdout(Stdio::null())).unwrap();
        let mut inside = Default::default();
        unsafe { IsProcessInJob(HANDLE(child.as_raw_handle()), app_job(), &mut inside) }.unwrap();
        let _ = child.kill();
        let _ = child.wait();
        assert!(inside.as_bool());
    }
}
