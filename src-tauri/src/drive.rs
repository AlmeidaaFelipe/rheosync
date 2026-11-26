//! Operações pontuais num item do Drive: abrir na web, link público, subpastas.

use crate::{i18n::tr, rclone_runner as rc};
use rheosync_core::{
    rclone::remote_name,
    state::{valid_rel_path, Account},
};
use serde_json::Value;

fn target(account: &Account, path: &str) -> Result<String, String> {
    if !path.is_empty() && !valid_rel_path(path) {
        return Err(tr("invalid path", "caminho inválido").to_string());
    }
    Ok(format!("{}:{}", remote_name(&account.id), path))
}

fn run(account: &Account, args: &[&str], path: &str) -> Result<String, String> {
    let mut full: Vec<String> = args.iter().map(|s| s.to_string()).collect();
    full.push(target(account, path)?);
    rc::run(&full, &rc::account_env(account)?)
        .map_err(|e| e.lines().last().unwrap_or("rclone").to_string())
}

/// Primeiro JSON na saída (o rclone pode escrever avisos junto).
fn json(out: &str) -> Option<Value> {
    let start = out.find(['{', '['])?;
    serde_json::Deserializer::from_str(&out[start..]).into_iter::<Value>().next()?.ok()
}

fn web_url_from(item: &Value) -> Option<String> {
    let id = item.get("ID")?.as_str()?;
    let safe = !id.is_empty() && id.chars().all(|c| c.is_ascii_alphanumeric() || c == '-' || c == '_');
    safe.then(|| {
        if item.get("IsDir").and_then(Value::as_bool) == Some(true) {
            format!("https://drive.google.com/drive/folders/{id}")
        } else {
            format!("https://drive.google.com/file/d/{id}/view")
        }
    })
}

fn find_url(listing: &Value, name: &str) -> Option<String> {
    let item = listing.as_array()?.iter().find(|i| i.get("Name").and_then(Value::as_str) == Some(name))?;
    web_url_from(item)
}

pub fn web_url(account: &Account, path: &str) -> Result<String, String> {
    if path.is_empty() {
        return Ok("https://drive.google.com/drive/my-drive".into());
    }
    // `lsjson --stat` numa pasta do Drive não traz o ID: procura na pasta pai.
    let (parent, name) = path.rsplit_once('/').unwrap_or(("", path));
    let missing = || tr("item not found on Drive", "item não encontrado no Drive").to_string();
    let out = run(account, &["lsjson"], parent).map_err(|_| missing())?;
    json(&out).as_ref().and_then(|list| find_url(list, name)).ok_or_else(missing)
}

/// Cria o link "qualquer pessoa com o link". A confirmação é da interface.
pub fn public_link(account: &Account, path: &str) -> Result<String, String> {
    if path.is_empty() {
        return Err(tr("choose a file or folder", "escolha um arquivo ou pasta").to_string());
    }
    run(account, &["link"], path)?
        .lines()
        .rev()
        .map(str::trim)
        .find(|l| l.starts_with("https://"))
        .map(str::to_string)
        .ok_or_else(|| tr("the provider returned no link", "o provedor não devolveu um link").to_string())
}

pub fn subfolders(account: &Account, path: &str) -> Result<Vec<String>, String> {
    let out = match run(account, &["lsjson", "--dirs-only"], path) {
        Ok(out) => out,
        Err(e) if e.contains("directory not found") => return Ok(Vec::new()),
        Err(e) => return Err(e),
    };
    let mut names: Vec<String> = json(&out)
        .and_then(|v| v.as_array().cloned())
        .unwrap_or_default()
        .iter()
        .filter_map(|v| v.get("Name")?.as_str().map(str::to_string))
        .filter(|n| valid_rel_path(n))
        .collect();
    names.sort_by_key(|n| n.to_lowercase());
    Ok(names)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn web_url_uses_only_safe_ids() {
        let stat = |s: &str| web_url_from(&serde_json::from_str(s).unwrap());
        assert_eq!(stat(r#"{"ID":"a_B-1","IsDir":true}"#).unwrap(), "https://drive.google.com/drive/folders/a_B-1");
        assert_eq!(stat(r#"{"ID":"x","IsDir":false}"#).unwrap(), "https://drive.google.com/file/d/x/view");
        assert!(stat(r#"{"ID":"../evil?x=1"}"#).is_none());
        assert!(stat(r#"{"Name":"local"}"#).is_none());
    }

    #[test]
    fn finds_folders_and_files_by_name_in_the_parent_listing() {
        let list = json(r#"[{"Name":"bw","IsDir":true,"ID":"d1"},{"Name":"a.txt","IsDir":false,"ID":"f1"}]"#).unwrap();
        assert_eq!(find_url(&list, "bw").unwrap(), "https://drive.google.com/drive/folders/d1");
        assert_eq!(find_url(&list, "a.txt").unwrap(), "https://drive.google.com/file/d/f1/view");
        assert!(find_url(&list, "missing").is_none());
    }

    #[test]
    fn json_skips_log_noise() {
        assert_eq!(json("{\"a\":1}\n2026 NOTICE: x").unwrap()["a"], 1);
    }
}
