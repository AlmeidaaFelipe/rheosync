//! Execução do rclone (sidecar) e credenciais por conta.
//!
//! Tokens OAuth ficam só no cofre do SO (`keyring`); o remote é montado
//! em variáveis de ambiente por processo — nada é escrito em rclone.conf.

use rheosync_core::{
    rclone::remote_name,
    runlog::{parse_line, Event},
    state::{Account, Folder},
};
use std::{
    io::{BufRead, BufReader, Read},
    path::PathBuf,
    process::{Command, Stdio},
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

/// Executa e devolve stdout; em falha devolve stderr.
pub fn run(args: &[String], env: &[(String, String)]) -> Result<String, String> {
    let out = command(args, env)?
        .output()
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
pub fn stream(args: &[String], env: &[(String, String)], mut on_event: impl FnMut(&Event)) -> Result<(), String> {
    let mut full = args.to_vec();
    full.extend(["--use-json-log", "-v", "--stats", "1s"].map(String::from));
    let mut child = command(&full, env)?
        .stdout(Stdio::null())
        .stderr(Stdio::piped())
        .spawn()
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
        let line = String::from_utf8_lossy(&buf);
        match parse_line(&line) {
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
    if status.success() {
        return Ok(());
    }
    let all = if errors.is_empty() { plain } else { errors };
    Err(if all.is_empty() { format!("rclone: {status}") } else { all.join("\n") })
}

/// Marcador do erro devolvido por `run_with_timeout` quando o prazo estoura.
pub const TIMEOUT_ERROR: &str = "tempo esgotado";

/// Marcador do erro devolvido por `run_with_timeout` quando `cancel` é acionado.
pub const CANCELED_ERROR: &str = "cancelado";

/// Como `run`, mas encerra o processo se passar de `timeout` ou se `cancel` virar true.
pub fn run_with_timeout(
    args: &[String],
    env: &[(String, String)],
    timeout: Duration,
    cancel: &AtomicBool,
) -> Result<String, String> {
    let mut child = command(args, env)?
        .stdout(Stdio::piped())
        .stderr(Stdio::piped())
        .spawn()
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
