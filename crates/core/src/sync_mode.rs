use crate::{FilterSet, Provider};
use serde::{Deserialize, Serialize};
use std::path::PathBuf;

/// Os dois mecanismos de sincronização coexistem e são independentes
/// (SDD 3.3) — nunca são estados alternáveis da mesma pasta.
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum SyncMode {
    /// Unidade virtual automática por conta (`rclone mount` + VFS cache).
    VirtualDrive,
    /// Espelhamento opt-in por pasta, com cópia física local.
    #[default]
    Mirror,
}

/// Uma pasta em modo Espelhamento (SDD 3.2, 6.1, 6.2).
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct MirroredFolder {
    pub local_path: PathBuf,
    pub account_id: String,
    pub provider: Provider,
    /// Filtro específico desta pasta — combinado com o filtro global.
    pub filter: FilterSet,
    /// Quando ativado, a pasta nunca aceita escrita vinda da sincronização.
    pub read_only: bool,
}
