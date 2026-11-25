use clap::{Parser, Subcommand};
use interprocess::local_socket::{prelude::*, GenericNamespaced, Stream};
use rheosync_core::{
    ipc::{Request, Response, IPC_NAME},
    platform,
    state::AppState,
};
use std::{
    io::{BufRead, BufReader, Write},
    net::{TcpStream, ToSocketAddrs},
    process::ExitCode,
    time::Duration,
};

/// Rheosync companion CLI — same subcommands in `rheosync` and `rs` (SDD 6.11).
#[derive(Parser)]
#[command(name = "rheosync", version, about)]
struct Cli {
    #[command(subcommand)]
    command: Command,
}

#[derive(Subcommand)]
enum Command {
    /// Lists the state of each folder/drive (synced, uploading, mounted).
    Status,
    /// Pauses syncing of a mirrored folder.
    Pause {
        /// Path (or id) of the mirrored folder to pause.
        folder: String,
    },
    /// Resumes syncing of a paused folder.
    Resume {
        /// Path (or id) of the mirrored folder.
        folder: String,
    },
    /// Checks WinFsp/macFUSE, folder permissions and provider connectivity.
    Doctor,
}

fn send(req: &Request) -> Result<Response, String> {
    let name = IPC_NAME.to_ns_name::<GenericNamespaced>().map_err(|e| e.to_string())?;
    let conn = Stream::connect(name)
        .map_err(|_| "the Rheosync app is not running".to_string())?;
    let mut reader = BufReader::new(conn);
    let mut line = serde_json::to_string(req).map_err(|e| e.to_string())?;
    line.push('\n');
    reader.get_mut().write_all(line.as_bytes()).map_err(|e| e.to_string())?;
    let mut resp = String::new();
    reader.read_line(&mut resp).map_err(|e| e.to_string())?;
    serde_json::from_str(resp.trim()).map_err(|e| format!("invalid response: {e}"))
}

fn report(resp: Result<Response, String>) -> ExitCode {
    match resp {
        Ok(Response::Status(folders)) if folders.is_empty() => {
            println!("no folders configured");
            ExitCode::SUCCESS
        }
        Ok(Response::Status(folders)) => {
            for f in folders {
                println!("{:<12} {}", f.state, f.folder);
            }
            ExitCode::SUCCESS
        }
        Ok(Response::Ok) => {
            println!("ok");
            ExitCode::SUCCESS
        }
        Ok(Response::Err(e)) | Err(e) => {
            eprintln!("error: {e}");
            ExitCode::FAILURE
        }
    }
}

fn reaches(host: &str) -> bool {
    (host, 443)
        .to_socket_addrs()
        .ok()
        .and_then(|mut a| a.next())
        .is_some_and(|addr| TcpStream::connect_timeout(&addr, Duration::from_secs(5)).is_ok())
}

fn line(ok: bool, label: &str, detail: &str) -> bool {
    println!("[{}] {label}{}", if ok { " ok " } else { "FAIL" }, if detail.is_empty() { String::new() } else { format!(" — {detail}") });
    ok
}

fn doctor() -> ExitCode {
    let mut all_ok = true;
    all_ok &= line(
        platform::fs_driver_installed(),
        platform::fs_driver_name(),
        "required for the Virtual Drive",
    );
    let state = platform::state_path().map(|p| AppState::load(&p)).unwrap_or_default();
    for f in &state.folders {
        let ok = f.path.is_dir()
            && std::fs::metadata(&f.path).is_ok_and(|m| f.read_only || !m.permissions().readonly());
        all_ok &= line(ok, &format!("folder {}", f.path.display()), if ok { "" } else { "missing or no permission" });
    }
    for (name, host) in [
        ("Google Drive", "www.googleapis.com"),
        ("OneDrive", "graph.microsoft.com"),
        ("Dropbox", "api.dropboxapi.com"),
        ("Box", "api.box.com"),
    ] {
        let used = state.accounts.iter().any(|a| a.provider.display_name() == name);
        if used {
            all_ok &= line(reaches(host), &format!("connectivity {name}"), host);
        }
    }
    if all_ok { ExitCode::SUCCESS } else { ExitCode::FAILURE }
}

pub fn run() -> ExitCode {
    match Cli::parse().command {
        Command::Status => report(send(&Request::Status)),
        Command::Pause { folder } => report(send(&Request::Pause { folder })),
        Command::Resume { folder } => report(send(&Request::Resume { folder })),
        Command::Doctor => doctor(),
    }
}
