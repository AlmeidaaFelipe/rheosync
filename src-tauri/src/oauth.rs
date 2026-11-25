//! Adicionar conta via `rclone authorize` (OAuth no navegador).

use crate::{i18n::tr, rclone_runner as rc, runtime::Runtime};
use rheosync_core::{
    rclone::{authorize_args, remote_name},
    state::Account,
    Provider,
};
use std::{
    sync::atomic::{AtomicBool, Ordering},
    time::{Duration, SystemTime, UNIX_EPOCH},
};

/// Prazo pro usuário concluir o login no navegador.
const LOGIN_TIMEOUT: Duration = Duration::from_secs(5 * 60);

/// Pedido de cancelamento do login em andamento (`cancel_login`).
pub static CANCEL_LOGIN: AtomicBool = AtomicBool::new(false);

/// Extrai o JSON do token entre os marcadores que o `rclone authorize` imprime.
pub fn extract_token(output: &str) -> Option<String> {
    let start = output.find("--->")? + 4;
    let end = output.find("<---End paste")?;
    let token = output.get(start..end)?.trim();
    (token.starts_with('{') && token.ends_with('}')).then(|| token.to_string())
}

fn parse_email(userinfo: &str) -> Option<String> {
    userinfo.lines().find_map(|l| {
        let (k, v) = l.split_once(':')?;
        k.trim().eq_ignore_ascii_case("email").then(|| v.trim().to_string())
    })
}

/// Traduz a saída crua do `rclone authorize` numa mensagem curta pro usuário.
fn friendly_authorize_error(raw: &str) -> String {
    let lower = raw.to_lowercase();
    if raw == rc::CANCELED_ERROR {
        tr("Login canceled.", "Login cancelado.")
    } else if raw == rc::TIMEOUT_ERROR {
        tr("Timed out waiting for the browser login. Try again.", "Tempo esgotado esperando o login no navegador. Tente novamente.")
    } else if lower.contains("access_denied") {
        tr("Access denied by the provider. If the app is in testing mode, add your account as a test user.", "Acesso negado pelo provedor. Se o app está em modo de teste, adicione sua conta como usuário de teste.")
    } else if lower.contains("address already in use") || lower.contains("only one usage") {
        tr("A login is already in progress (port 53682 is busy). Finish or close it and try again.", "Já existe um login em andamento (porta 53682 ocupada). Conclua ou feche-o e tente de novo.")
    } else {
        tr("Login canceled or interrupted. Try again.", "Login cancelado ou interrompido. Tente novamente.")
    }
    .to_string()
}

pub fn add_account(rt: &Runtime, provider: Provider) -> Result<Account, String> {
    // Credenciais vão por env do processo filho, não por argv: argumentos
    // aparecem na lista de processos, variáveis de ambiente não.
    let backend = provider.rclone_backend();
    let env: Vec<(String, String)> = rc::client_credentials(backend)
        .map(|(id, secret)| {
            let key = backend.to_uppercase();
            vec![(format!("RCLONE_{key}_CLIENT_ID"), id), (format!("RCLONE_{key}_CLIENT_SECRET"), secret)]
        })
        .unwrap_or_default();
    CANCEL_LOGIN.store(false, Ordering::Relaxed);
    let output = rc::run_with_timeout(&authorize_args(provider), &env, LOGIN_TIMEOUT, &CANCEL_LOGIN).map_err(|raw| {
        eprintln!("rclone authorize falhou: {raw}");
        friendly_authorize_error(&raw)
    })?;
    let token = extract_token(&output).ok_or(tr("could not read the provider token", "não foi possível ler o token do provedor"))?;

    let nanos = SystemTime::now().duration_since(UNIX_EPOCH).map_or(0, |d| d.as_nanos());
    let id = format!("{nanos:x}");
    rc::save_token(&id, &token)?;

    let mut account = Account { id, provider, email: String::new(), mount_letter: None };
    let email = match provider {
        // O backend `drive` do rclone não suporta `config userinfo`.
        Provider::GoogleDrive => drive_email(&token),
        _ => {
            let remote = format!("{}:", remote_name(&account.id));
            rc::account_env(&account)
                .and_then(|env| rc::run(&["config".into(), "userinfo".into(), remote], &env))
                .ok()
                .as_deref()
                .and_then(parse_email)
        }
    };
    let n = rt.state.lock().unwrap().accounts.iter().filter(|a| a.provider == provider).count() + 1;
    account.email = email.unwrap_or_else(|| format!("{} #{n}", provider.display_name()));
    Ok(account)
}

/// E-mail da conta Google via Drive API, com o token recém-obtido no login.
fn drive_email(token_json: &str) -> Option<String> {
    let access: String = serde_json::from_str::<serde_json::Value>(token_json)
        .ok()?
        .get("access_token")?
        .as_str()?
        .to_string();
    let mut config = ureq::Agent::config_builder().timeout_global(Some(Duration::from_secs(10)));
    if let Some(proxy) = crate::proxy::url().and_then(|u| ureq::Proxy::new(&u).ok()) {
        config = config.proxy(Some(proxy));
    }
    let agent: ureq::Agent = config.build().into();
    let body = agent
        .get("https://www.googleapis.com/drive/v3/about?fields=user(emailAddress)")
        .header("Authorization", format!("Bearer {access}"))
        .call()
        .ok()?
        .body_mut()
        .read_to_string()
        .ok()?;
    parse_drive_email(&body)
}

fn parse_drive_email(body: &str) -> Option<String> {
    serde_json::from_str::<serde_json::Value>(body)
        .ok()?
        .pointer("/user/emailAddress")?
        .as_str()
        .map(str::to_string)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn extracts_token_between_markers() {
        let out = "Paste the following into your remote machine --->\n{\"access_token\":\"a\"}\n<---End paste";
        assert_eq!(extract_token(out).unwrap(), "{\"access_token\":\"a\"}");
    }

    #[test]
    fn missing_markers_gives_none() {
        assert!(extract_token("erro qualquer").is_none());
    }

    #[test]
    fn maps_authorize_errors_to_friendly_messages() {
        assert!(friendly_authorize_error("Error: access_denied").contains("test user"));
        assert!(friendly_authorize_error("listen tcp: address already in use").contains("53682"));
        assert!(friendly_authorize_error(rc::TIMEOUT_ERROR).contains("Timed out"));
        assert_eq!(friendly_authorize_error(rc::CANCELED_ERROR), "Login canceled.");
        let raw = "NOTICE: Waiting for code...";
        assert_eq!(friendly_authorize_error(raw), "Login canceled or interrupted. Try again.");
    }

    #[test]
    fn parses_drive_about_email() {
        let body = r#"{"user":{"emailAddress":"a@b.c"}}"#;
        assert_eq!(parse_drive_email(body).unwrap(), "a@b.c");
        assert!(parse_drive_email("{}").is_none());
    }

    #[test]
    fn parses_email_line() {
        assert_eq!(parse_email("Name: X\nEmail: a@b.c\n").unwrap(), "a@b.c");
    }
}
