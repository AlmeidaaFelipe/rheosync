//! Proxy aplicado a todo processo rclone (e ao pedido de e-mail do login).

use rheosync_core::state::{Proxy, ProxyMode};
use std::{process::Command, sync::Mutex};

static CURRENT: Mutex<Option<Proxy>> = Mutex::new(None);

const VARS: [&str; 6] = ["HTTP_PROXY", "HTTPS_PROXY", "NO_PROXY", "http_proxy", "https_proxy", "no_proxy"];

pub fn set(proxy: &Proxy) {
    *CURRENT.lock().unwrap() = Some(proxy.clone());
}

fn current() -> Proxy {
    CURRENT.lock().unwrap().clone().unwrap_or_default()
}

/// `ProxyServer` do WinINet: `host:porta` ou `http=a:1;https=b:2;...`.
fn parse_wininet(value: &str) -> Option<String> {
    let value = value.trim();
    let pick = if value.contains('=') {
        let of = |scheme: &str| {
            value.split(';').find_map(|p| {
                let (k, v) = p.split_once('=')?;
                k.trim().eq_ignore_ascii_case(scheme).then(|| v.trim())
            })
        };
        of("https").or_else(|| of("http"))?
    } else {
        value
    };
    (!pick.is_empty()).then(|| if pick.contains("://") { pick.to_string() } else { format!("http://{pick}") })
}

/// Proxy manual do Windows. Script PAC/WPAD não é suportado.
fn system_proxy() -> Option<String> {
    #[cfg(windows)]
    {
        const KEY: &str = r"Software\Microsoft\Windows\CurrentVersion\Internet Settings";
        if crate::winreg::read_dword(KEY, "ProxyEnable") == Some(1) {
            return crate::winreg::read_string(KEY, "ProxyServer").as_deref().and_then(parse_wininet);
        }
    }
    None
}

/// Endereço em uso, se o modo escolhido definir um.
pub fn url() -> Option<String> {
    let p = current();
    match p.mode {
        ProxyMode::Manual => Some(p.url),
        ProxyMode::System => system_proxy(),
        ProxyMode::None => None,
    }
}

pub fn apply(cmd: &mut Command) {
    let mode = current().mode;
    if mode == ProxyMode::None {
        for v in VARS {
            cmd.env_remove(v);
        }
        cmd.env("NO_PROXY", "*");
    } else if let Some(url) = url() {
        for v in VARS {
            cmd.env_remove(v);
        }
        cmd.env("HTTP_PROXY", &url).env("HTTPS_PROXY", &url);
    }
    // Modo "sistema" sem proxy no Windows: o processo herda o ambiente.
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn parses_wininet_forms() {
        assert_eq!(parse_wininet("proxy:8080").as_deref(), Some("http://proxy:8080"));
        assert_eq!(parse_wininet("http=a:1;https=b:2;ftp=c:3").as_deref(), Some("http://b:2"));
        assert_eq!(parse_wininet("http=a:1").as_deref(), Some("http://a:1"));
        assert_eq!(parse_wininet("ftp=c:3"), None);
        assert_eq!(parse_wininet("  "), None);
    }
}
