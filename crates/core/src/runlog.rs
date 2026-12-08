//! Leitura das linhas de `rclone --use-json-log -v --stats 1s` (stderr).

use serde::Deserialize;

#[derive(Debug, Clone, Default, PartialEq, Deserialize)]
#[serde(default, rename_all = "camelCase")]
pub struct Stats {
    pub bytes: u64,
    pub total_bytes: u64,
    pub speed: f64,
    pub eta: Option<f64>,
    pub transfers: u64,
    pub deletes: u64,
    pub errors: u64,
    /// Itens listados e comparados: andam enquanto ainda não há bytes a enviar.
    pub listed: u64,
    pub checks: u64,
    /// Não vem do rclone: esperando a trava de uma rodada interrompida vencer.
    #[serde(skip)]
    pub waiting: bool,
    pub transferring: Vec<Transfer>,
}

#[derive(Debug, Clone, Default, PartialEq, Deserialize)]
#[serde(default)]
pub struct Transfer {
    pub name: String,
}

/// Lado de destino das próximas cópias (path1 = local).
#[derive(Debug, Clone, Copy, PartialEq)]
pub enum Dest {
    Local,
    Remote,
}

#[derive(Debug, Clone, PartialEq)]
pub enum Event {
    Stats(Stats),
    /// `--dry-run`: cópia ou exclusão que seria feita.
    SkippedCopy,
    SkippedDelete,
    CopiesTo(Dest),
    /// Arquivo alterado dos dois lados.
    Conflict(String),
    Error(String),
}

#[derive(Deserialize)]
struct Line {
    #[serde(default)]
    level: String,
    #[serde(default)]
    msg: String,
    stats: Option<Stats>,
    skipped: Option<String>,
}

fn strip_ansi(s: &str) -> String {
    let mut out = String::with_capacity(s.len());
    let mut chars = s.chars();
    while let Some(c) = chars.next() {
        if c == '\u{1b}' {
            for c in chars.by_ref() {
                if c.is_ascii_alphabetic() {
                    break;
                }
            }
        } else {
            out.push(c);
        }
    }
    out
}

/// Trecho do erro do bisync quando há outra rodada (ou os restos dela).
pub const LOCKED: &str = "prior lock file found";

pub fn parse_line(line: &str) -> Option<Event> {
    let l: Line = serde_json::from_str(line.trim()).ok()?;
    if let Some(stats) = l.stats {
        return Some(Event::Stats(stats));
    }
    match l.skipped.as_deref() {
        Some("copy") => return Some(Event::SkippedCopy),
        Some("delete") => return Some(Event::SkippedDelete),
        _ => {}
    }
    let msg = strip_ansi(&l.msg);
    if msg.contains("Resync is copying files to") || msg.contains("Do queued copies to") {
        return match msg.trim_end().rsplit(' ').next() {
            Some("Path1") => Some(Event::CopiesTo(Dest::Local)),
            Some("Path2") => Some(Event::CopiesTo(Dest::Remote)),
            _ => None,
        };
    }
    if msg.contains("New or changed in both paths") {
        let file = msg.split_once("New or changed in both paths")?.1;
        return Some(Event::Conflict(file.trim_start().trim_start_matches('-').trim().to_string()));
    }
    // A trava de uma rodada interrompida só aparece como `notice`.
    (l.level == "error" || msg.contains(LOCKED)).then_some(Event::Error(msg))
}

#[cfg(test)]
mod tests {
    use super::*;

    // Linhas capturadas do rclone 1.76.0.
    const STATS: &str = r#"{"level":"info","msg":"\nTransferred: ...","stats":{"bytes":42987520,"checks":8,"listed":12,"deletes":0,"errors":0,"eta":0,"speed":21999867.4,"totalBytes":60000000,"transfers":0,"transferring":[{"bytes":42987520,"name":"big.bin","size":60000000}]}}"#;
    const SKIP: &str = r#"{"level":"notice","msg":"Skipped delete as --dry-run is set (size 57.220Mi)","skipped":"delete","size":60000000,"object":"big.bin"}"#;
    const DIR: &str = r#"{"level":"notice","msg":"- \u001b[34mPath2\u001b[0m    \u001b[35mResync is copying files to\u001b[0m         - \u001b[36mPath1\u001b[0m"}"#;
    const CONFLICT: &str = r#"{"level":"notice","msg":"- \u001b[34mWARNING\u001b[0m  \u001b[35mNew or changed in both paths\u001b[0m       - \u001b[36mf.txt\u001b[0m"}"#;

    #[test]
    fn parses_captured_lines() {
        let Some(Event::Stats(s)) = parse_line(STATS) else { panic!() };
        assert_eq!((s.bytes, s.total_bytes, s.transferring[0].name.as_str()), (42987520, 60000000, "big.bin"));
        assert_eq!((s.listed, s.checks), (12, 8));
        assert_eq!(parse_line(SKIP), Some(Event::SkippedDelete));
        assert_eq!(parse_line(DIR), Some(Event::CopiesTo(Dest::Local)));
        assert_eq!(parse_line(CONFLICT), Some(Event::Conflict("f.txt".into())));
        assert_eq!(parse_line("NOTICE: plain text"), None);
        assert_eq!(parse_line(r#"{"level":"error","msg":"boom"}"#), Some(Event::Error("boom".into())));
    }
}
