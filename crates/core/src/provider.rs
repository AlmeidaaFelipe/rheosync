use serde::{Deserialize, Serialize};

/// Provedores de nuvem suportados (SDD 5) — escopo deliberadamente menor
/// que os 70+ do rclone.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum Provider {
    GoogleDrive,
    OneDrive,
    Dropbox,
    Box,
}

impl Provider {
    /// Nome do backend `rclone` correspondente.
    pub fn rclone_backend(self) -> &'static str {
        match self {
            Provider::GoogleDrive => "drive",
            Provider::OneDrive => "onedrive",
            Provider::Dropbox => "dropbox",
            Provider::Box => "box",
        }
    }

    pub fn display_name(self) -> &'static str {
        match self {
            Provider::GoogleDrive => "Google Drive",
            Provider::OneDrive => "OneDrive",
            Provider::Dropbox => "Dropbox",
            Provider::Box => "Box",
        }
    }
}
