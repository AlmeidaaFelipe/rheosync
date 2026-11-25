//! Relatório para suporte, sem tokens, segredos, e-mails ou a pasta do usuário.

use crate::{offline, prereqs, rclone_runner as rc, runtime::Runtime, status, vault};
use rheosync_core::history;
use std::fmt::Write as _;

/// Troca cada segredo conhecido, pelo valor exato, e a pasta do usuário por `~`.
pub fn redact(text: &str, secrets: &[String], home: &str) -> String {
    let mut out = text.to_string();
    let mut secrets: Vec<&String> = secrets.iter().filter(|s| s.len() >= 4).collect();
    // Os maiores primeiro, para um segredo não deixar sobra de outro.
    secrets.sort_by_key(|s| std::cmp::Reverse(s.len()));
    for s in secrets {
        out = out.replace(s.as_str(), "[redacted]");
    }
    if home.len() >= 4 {
        for form in [home.to_string(), home.replace('\\', "/"), home.replace('\\', "\\\\")] {
            out = out.replace(&form, "~");
        }
    }
    out
}

/// Todos os valores sensíveis que o app conhece.
fn secrets(rt: &Runtime) -> Vec<String> {
    let state = rt.state.lock().unwrap().clone();
    let mut out = Vec::new();
    for a in &state.accounts {
        out.push(a.email.clone());
        out.push(offline::safe_name(&a.email));
        if let Ok(token) = keyring::Entry::new("rheosync", &a.id).and_then(|e| e.get_password()) {
            if let Ok(json) = serde_json::from_str::<serde_json::Value>(&token) {
                for key in ["access_token", "refresh_token", "id_token"] {
                    if let Some(v) = json.get(key).and_then(|v| v.as_str()) {
                        out.push(v.to_string());
                    }
                }
            }
            out.push(token);
        }
        if let Some((id, secret)) = rc::client_credentials(a.provider.rclone_backend()) {
            out.extend([id, secret]);
        }
    }
    for f in state.folders.iter().filter(|f| f.encrypted) {
        out.extend(vault::password(&f.id).ok());
    }
    out
}

fn reaches(host: &str) -> bool {
    use std::net::{TcpStream, ToSocketAddrs};
    (host, 443)
        .to_socket_addrs()
        .ok()
        .and_then(|mut a| a.next())
        .is_some_and(|addr| TcpStream::connect_timeout(&addr, std::time::Duration::from_secs(5)).is_ok())
}

pub fn report(rt: &Runtime, app_version: &str) -> String {
    let mut r = String::new();
    let pre = prereqs::check();
    let state = rt.state.lock().unwrap().clone();
    let rclone = rc::run(&["version".into()], &[]).unwrap_or_else(|e| e);
    let _ = writeln!(r, "Rheosync {app_version} diagnostics — {}", chrono::Local::now().to_rfc3339());
    let _ = writeln!(r, "OS: {} {}", std::env::consts::OS, std::env::consts::ARCH);
    let _ = writeln!(r, "rclone found: {} | {}: {}", pre.rclone, pre.fs_driver_name, pre.fs_driver);
    let _ = writeln!(r, "{}", rclone.lines().take(6).collect::<Vec<_>>().join("\n"));
    let _ = writeln!(r, "\n[doctor]");
    let _ = writeln!(r, "connectivity www.googleapis.com:443 (direct): {}", reaches("www.googleapis.com"));
    for f in &state.folders {
        let _ = writeln!(r, "folder {} exists: {}", f.path.display(), f.path.is_dir());
    }
    let _ = writeln!(r, "mounts: {:?}", status::snapshot(rt).mounts);
    let _ = writeln!(r, "\n[accounts]");
    for a in &state.accounts {
        let _ = writeln!(r, "{} {}", a.id, a.provider.display_name());
    }
    let _ = writeln!(r, "\n[settings]\n{}", serde_json::to_string_pretty(&state.settings).unwrap_or_default());
    let _ = writeln!(r, "\n[folders]\n{}", serde_json::to_string_pretty(&state.folders).unwrap_or_default());
    let _ = writeln!(r, "\n[status]");
    for f in status::folder_statuses(rt) {
        let _ = writeln!(r, "{}: {}", f.folder, f.state);
    }
    let _ = writeln!(r, "\n[recent syncs]");
    for e in history::read(&rt.history_path(), 50) {
        let _ = writeln!(r, "{}", serde_json::to_string(&e).unwrap_or_default());
    }
    let home = std::env::var("USERPROFILE").or_else(|_| std::env::var("HOME")).unwrap_or_default();
    redact(&r, &secrets(rt), &home)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn removes_secrets_and_home_in_every_form() {
        let secrets = vec!["tok-123456".to_string(), "me@x.com".to_string(), "".to_string()];
        let text = r#"tok-123456 me@x.com C:\Users\me\a C:/Users/me/b "C:\\Users\\me\\c""#;
        let out = redact(text, &secrets, r"C:\Users\me");
        assert!(!out.contains("tok-123456") && !out.contains("me@x.com") && !out.contains("Users"));
        assert!(out.contains(r"~\a") && out.contains("~/b"));
    }
}
