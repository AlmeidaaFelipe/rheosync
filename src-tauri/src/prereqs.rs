//! Verificação de pré-requisitos (usado por `check_prerequisites`).

use crate::rclone_runner::rclone_path;
use rheosync_core::platform;
use serde::Serialize;

#[derive(Debug, Serialize)]
pub struct Prereqs {
    pub rclone: bool,
    /// WinFsp (Windows) ou macFUSE (Mac).
    pub fs_driver: bool,
    pub fs_driver_name: &'static str,
}

pub fn fs_driver_name() -> &'static str {
    platform::fs_driver_name()
}

pub fn check() -> Prereqs {
    Prereqs {
        rclone: rclone_path().is_some(),
        fs_driver: platform::fs_driver_installed(),
        fs_driver_name: platform::fs_driver_name(),
    }
}
