//! Lógica de sincronização compartilhada entre o app desktop (Tauri) e a CLI.
//!
//! Ver docs/SDD.md — seção 3 (arquitetura de sync) e 6.1 (filtro de exclusão).

pub mod duplicates;
mod filter;
pub mod ipc;
pub mod platform;
mod provider;
pub mod rclone;
pub mod schedule;
pub mod state;
mod sync_mode;
pub mod trash;

pub use filter::FilterSet;
pub use provider::Provider;
pub use sync_mode::{MirroredFolder, SyncMode};
