//! Criptografia por pasta (backend `crypt`). A senha fica só no cofre do
//! sistema; perdê-la significa perder os arquivos cifrados.

use crate::{i18n::tr, rclone_runner as rc};
use rheosync_core::{
    rclone::remote_name,
    state::{Account, Folder},
};
use std::{io::Write, process::Stdio};

const MIN_PASSWORD: usize = 8;

fn entry(folder_id: &str) -> Result<keyring::Entry, String> {
    keyring::Entry::new("rheosync", &format!("crypt-{folder_id}")).map_err(|e| e.to_string())
}

pub fn has_password(folder_id: &str) -> bool {
    password(folder_id).is_ok()
}

pub fn password(folder_id: &str) -> Result<String, String> {
    entry(folder_id)?.get_password().map_err(|_| {
        tr(
            "encryption password not found in the system vault",
            "senha de criptografia não encontrada no cofre do sistema",
        )
        .to_string()
    })
}

/// `rclone obscure` lê a senha pela entrada padrão (nunca por argumento).
pub fn obscure(password: &str) -> Result<String, String> {
    let mut child = rc::command(&["obscure".into(), "-".into()], &[])?
        .stdin(Stdio::piped())
        .stdout(Stdio::piped())
        .stderr(Stdio::null())
        .spawn()
        .map_err(|e| e.to_string())?;
    child
        .stdin
        .take()
        .ok_or("stdin")?
        .write_all(password.as_bytes())
        .map_err(|e| e.to_string())?;
    let out = child.wait_with_output().map_err(|e| e.to_string())?;
    let text = String::from_utf8_lossy(&out.stdout).trim().to_string();
    if out.status.success() && !text.is_empty() {
        Ok(text)
    } else {
        Err("rclone obscure failed".into())
    }
}

/// Variáveis que definem o remote `crypt` da pasta sobre `base` (`remote:caminho`).
pub fn crypt_env(folder_id: &str, base: &str, password: &str) -> Result<(Vec<(String, String)>, String), String> {
    let name = format!("{}_crypt", remote_name(folder_id));
    let prefix = format!("RCLONE_CONFIG_{}_", name.to_uppercase());
    let env = vec![
        (format!("{prefix}TYPE"), "crypt".to_string()),
        (format!("{prefix}REMOTE"), base.to_string()),
        (format!("{prefix}PASSWORD"), obscure(password)?),
    ];
    Ok((env, format!("{name}:")))
}

fn names(target: &str, env: &[(String, String)]) -> Result<usize, String> {
    match rc::run(&["lsjson".into(), target.into()], env) {
        Ok(out) => Ok(out.lines().filter(|l| l.contains("\"Name\"")).count()),
        Err(e) if e.contains("directory not found") => Ok(0),
        Err(e) => Err(e.lines().last().unwrap_or("rclone").to_string()),
    }
}

/// O destino precisa estar vazio ou já cifrado com esta senha (com senha
/// errada o `crypt` não consegue decifrar nome nenhum).
pub fn check_target(folder_id: &str, base: &str, base_env: &[(String, String)], password: &str) -> Result<(), String> {
    if password.chars().count() < MIN_PASSWORD {
        return Err(tr("The password needs at least 8 characters.", "A senha precisa de pelo menos 8 caracteres.").to_string());
    }
    if names(base, base_env)? == 0 {
        return Ok(());
    }
    let (mut env, target) = crypt_env(folder_id, base, password)?;
    env.extend_from_slice(base_env);
    if names(&target, &env)? > 0 {
        return Ok(());
    }
    Err(tr(
        "This Drive folder already has files that this password cannot decrypt. Use an empty folder.",
        "Essa pasta do Drive já tem arquivos que esta senha não decifra. Use uma pasta vazia.",
    )
    .to_string())
}

/// Valida a senha contra o destino e guarda no cofre.
pub fn set_password(account: &Account, folder: &Folder, password: &str) -> Result<(), String> {
    let env = rc::account_env(account)?;
    let base = format!("{}:{}", remote_name(&account.id), folder.remote_subpath());
    check_target(&folder.id, &base, &env, password)?;
    entry(&folder.id)?.set_password(password).map_err(|e| e.to_string())
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::fs;

    // Roda o rclone de verdade (sidecar baixado por scripts/fetch-rclone.ps1).
    #[test]
    fn accepts_empty_or_same_password_and_rejects_the_rest() {
        if rc::rclone_path().is_none() {
            return;
        }
        let d = tempfile::tempdir().unwrap();
        let base = |name: &str| d.path().join(name).to_string_lossy().replace('\\', "/");
        assert!(check_target("t", &base("new"), &[], "short").is_err());
        check_target("t", &base("new"), &[], "correct horse").unwrap();

        let src = d.path().join("src");
        fs::create_dir_all(&src).unwrap();
        fs::write(src.join("f.txt"), "secret").unwrap();
        let (env, remote) = crypt_env("t", &base("vault"), "correct horse").unwrap();
        rc::run(&["copy".into(), src.to_string_lossy().into_owned(), remote], &env).unwrap();
        assert!(!d.path().join("vault/f.txt").exists());

        check_target("t", &base("vault"), &[], "correct horse").unwrap();
        assert!(check_target("t", &base("vault"), &[], "wrong password").is_err());
        assert!(check_target("t", &base("src"), &[], "correct horse").is_err());
    }
}
