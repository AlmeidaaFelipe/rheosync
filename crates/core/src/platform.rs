//! Detecção de pré-requisitos de plataforma (compartilhado app + CLI).

use std::path::Path;

/// WinFsp (Windows) ou macFUSE (Mac) — necessário pro Drive Virtual.
pub fn fs_driver_name() -> &'static str {
    if cfg!(target_os = "macos") {
        "macFUSE"
    } else if cfg!(windows) {
        "WinFsp"
    } else {
        "FUSE"
    }
}

pub fn fs_driver_installed() -> bool {
    if cfg!(windows) {
        Path::new(r"C:\Program Files (x86)\WinFsp\bin\winfsp-x64.dll").exists()
            || Path::new(r"C:\Program Files\WinFsp\bin\winfsp-x64.dll").exists()
    } else if cfg!(target_os = "macos") {
        Path::new("/Library/Filesystems/macfuse.fs").exists()
    } else {
        Path::new("/usr/bin/fusermount3").exists() || Path::new("/usr/bin/fusermount").exists()
    }
}

/// Caminho do `state.json` do app (mesmo que `app_data_dir` do Tauri).
pub fn state_path() -> Option<std::path::PathBuf> {
    let base = if cfg!(windows) {
        std::env::var_os("APPDATA").map(std::path::PathBuf::from)?
    } else if cfg!(target_os = "macos") {
        Path::new(&std::env::var_os("HOME")?).join("Library/Application Support")
    } else {
        Path::new(&std::env::var_os("HOME")?).join(".local/share")
    };
    Some(base.join("com.rheosync.app").join("state.json"))
}
