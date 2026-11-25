//! Protocolo CLI ↔ app em execução (JSON por linha em named pipe/socket).

use serde::{Deserialize, Serialize};

/// Nome do pipe/socket local.
pub const IPC_NAME: &str = "rheosync";

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[serde(tag = "cmd", rename_all = "snake_case")]
pub enum Request {
    Status,
    Pause { folder: String },
    Resume { folder: String },
}

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct FolderStatus {
    pub folder: String,
    pub state: String,
}

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[serde(tag = "kind", content = "data", rename_all = "snake_case")]
pub enum Response {
    Status(Vec<FolderStatus>),
    Ok,
    Err(String),
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn request_roundtrip() {
        let r = Request::Pause { folder: "C:/x y".into() };
        let s = serde_json::to_string(&r).unwrap();
        assert_eq!(serde_json::from_str::<Request>(&s).unwrap(), r);
    }

    #[test]
    fn response_roundtrip() {
        let r = Response::Status(vec![FolderStatus { folder: "a".into(), state: "synced".into() }]);
        let s = serde_json::to_string(&r).unwrap();
        assert_eq!(serde_json::from_str::<Response>(&s).unwrap(), r);
    }
}
