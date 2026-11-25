//! Servidor IPC local para a CLI (`rs status` / `rs pause`).

use crate::{runtime::Runtime, status};
use interprocess::local_socket::{prelude::*, GenericNamespaced, ListenerOptions};
use rheosync_core::ipc::{Request, Response, IPC_NAME};
use std::{
    io::{BufRead, BufReader, Read, Write},
    sync::Arc,
    thread,
};

fn find_folder_id(rt: &Runtime, key: &str) -> Option<String> {
    let s = rt.state.lock().unwrap();
    s.folders
        .iter()
        .find(|f| f.id == key || f.path.to_string_lossy() == key)
        .map(|f| f.id.clone())
}

fn handle(rt: &Runtime, req: Request) -> Response {
    match req {
        Request::Status => Response::Status(status::folder_statuses(rt)),
        Request::Pause { folder } => match find_folder_id(rt, &folder) {
            Some(id) => {
                rt.paused_folders.lock().unwrap().insert(id.clone());
                rt.set_status(&id, "paused");
                Response::Ok
            }
            None => Response::Err(format!("folder not found: {folder}")),
        },
        Request::Resume { folder } => match find_folder_id(rt, &folder) {
            Some(id) => {
                rt.paused_folders.lock().unwrap().remove(&id);
                let _ = rt.jobs.send(id);
                Response::Ok
            }
            None => Response::Err(format!("folder not found: {folder}")),
        },
    }
}

/// Limite da linha de requisição: pedidos legítimos têm poucas centenas de bytes.
const MAX_REQUEST_BYTES: u64 = 4096;

fn serve(rt: &Runtime, conn: interprocess::local_socket::Stream) {
    let mut reader = BufReader::new(conn.take(MAX_REQUEST_BYTES));
    let mut line = String::new();
    if reader.read_line(&mut line).is_err() {
        return;
    }
    let resp = match serde_json::from_str::<Request>(line.trim()) {
        Ok(req) => handle(rt, req),
        Err(e) => Response::Err(format!("invalid request: {e}")),
    };
    let mut out = serde_json::to_string(&resp).unwrap_or_default();
    out.push('\n');
    let _ = reader.into_inner().into_inner().write_all(out.as_bytes());
}

pub fn spawn(rt: Arc<Runtime>) {
    thread::spawn(move || {
        let Ok(name) = IPC_NAME.to_ns_name::<GenericNamespaced>() else { return };
        let Ok(listener) = ListenerOptions::new().name(name).create_sync() else { return };
        // Uma thread por conexão: cliente parado não trava a CLI dos outros.
        for conn in listener.incoming().filter_map(Result::ok) {
            let rt = rt.clone();
            thread::spawn(move || serve(&rt, conn));
        }
    });
}
