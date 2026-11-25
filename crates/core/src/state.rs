//! Estado persistido do app (contas, pastas, configurações).

use crate::{schedule::Interval, FilterSet, Provider, SyncMode};
use serde::{Deserialize, Serialize};
use std::{
    fs, io,
    path::{Path, PathBuf},
};

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct Account {
    pub id: String,
    pub provider: Provider,
    pub email: String,
    /// Letra da unidade do Drive Virtual (Windows); `None` = automática.
    #[serde(default)]
    pub mount_letter: Option<char>,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct Folder {
    pub id: String,
    pub path: PathBuf,
    pub account_id: String,
    pub mode: SyncMode,
    pub read_only: bool,
    pub filters: FilterSet,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct Bandwidth {
    pub upload_kbps: u32,
    pub download_kbps: u32,
}

/// Cache do Drive Virtual (`rclone mount --vfs-cache-*`).
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[serde(default)]
pub struct MountCache {
    /// Por quanto tempo (horas) um arquivo fica no cache após o último acesso.
    pub max_age_hours: u32,
    /// Tamanho máximo em GB; `None` = sem limite.
    pub max_size_gb: Option<u32>,
}

impl Default for MountCache {
    fn default() -> Self {
        Self { max_age_hours: 24, max_size_gb: Some(10) }
    }
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct Schedule {
    pub interval: Interval,
    /// Horário "HH:MM" (usado em Daily/Weekly).
    pub at: String,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(default)]
pub struct Settings {
    pub theme: String,
    /// `system` | `en` | `pt-BR`.
    pub language: String,
    pub autostart: bool,
    /// `None` = agendamento desligado (watcher em tempo real ativo).
    pub schedule: Option<Schedule>,
    pub sync_on_open: bool,
    pub bandwidth: Option<Bandwidth>,
    /// Dias de retenção da lixeira; `None` = desligada.
    pub trash_days: Option<u32>,
    pub warn_duplicates: bool,
    pub cache: MountCache,
    /// `bisync` aborta se apagaria mais que esta % de arquivos (1–100).
    pub max_delete_percent: u8,
    pub global_filter: FilterSet,
    /// Onboarding já concluído.
    pub onboarded: bool,
}

impl Default for Settings {
    fn default() -> Self {
        Self {
            theme: "dark".into(),
            language: "system".into(),
            autostart: false,
            schedule: None,
            sync_on_open: true,
            bandwidth: None,
            trash_days: Some(30),
            warn_duplicates: true,
            cache: MountCache::default(),
            max_delete_percent: 50,
            global_filter: FilterSet::new(FilterSet::default_global_suggestions(), vec![]),
            onboarded: false,
        }
    }
}

#[derive(Debug, Clone, Default, Serialize, Deserialize)]
#[serde(default)]
pub struct AppState {
    pub accounts: Vec<Account>,
    pub folders: Vec<Folder>,
    pub settings: Settings,
}

impl AppState {
    /// Lê o estado; arquivo ausente ou corrompido vira o padrão.
    pub fn load(path: &Path) -> Self {
        fs::read_to_string(path)
            .ok()
            .and_then(|s| serde_json::from_str(&s).ok())
            .unwrap_or_default()
    }

    /// Nome-base repetido em duas pastas da mesma conta: no remoto elas
    /// cairiam no mesmo caminho (`conta:nome`) e se misturariam.
    pub fn colliding_folder_name(&self) -> Option<String> {
        let mut seen = std::collections::HashSet::new();
        self.folders.iter().find_map(|f| {
            let name = f.path.file_name()?.to_string_lossy().into_owned();
            (!seen.insert((f.account_id.as_str(), name.to_lowercase()))).then_some(name)
        })
    }

    /// Rejeita estado vindo do frontend que viraria argumento ou caminho
    /// perigoso pro rclone: pasta relativa, começando com `-`, ou ligada a
    /// uma conta inexistente.
    pub fn validate(&self) -> Result<(), String> {
        if !["system", "en", "pt-BR"].contains(&self.settings.language.as_str()) {
            return Err(format!("invalid language: {}", self.settings.language));
        }
        let s = &self.settings;
        if !(1..=100).contains(&s.max_delete_percent) {
            return Err(format!("invalid deletion limit: {}", s.max_delete_percent));
        }
        if !(1..=8760).contains(&s.cache.max_age_hours) || s.cache.max_size_gb == Some(0) {
            return Err("invalid cache settings".into());
        }
        if self.accounts.iter().any(|a| a.mount_letter.is_some_and(|c| !c.is_ascii_alphabetic())) {
            return Err("invalid drive letter".into());
        }
        for f in &self.folders {
            if !f.path.is_absolute() || f.path.to_string_lossy().starts_with('-') {
                return Err(format!("invalid folder path: {}", f.path.display()));
            }
            if !self.accounts.iter().any(|a| a.id == f.account_id) {
                return Err("folder linked to a nonexistent account".into());
            }
        }
        Ok(())
    }

    /// Escrita atômica (tmp + rename).
    pub fn save(&self, path: &Path) -> io::Result<()> {
        if let Some(dir) = path.parent() {
            fs::create_dir_all(dir)?;
        }
        let tmp = path.with_extension("json.tmp");
        fs::write(&tmp, serde_json::to_vec_pretty(self).map_err(io::Error::other)?)?;
        fs::rename(tmp, path)
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn roundtrip() {
        let dir = tempfile::tempdir().unwrap();
        let p = dir.path().join("sub/state.json");
        let mut s = AppState::default();
        s.accounts.push(Account {
            id: "a1".into(),
            provider: Provider::Dropbox,
            email: "x@y.z".into(),
            mount_letter: None,
        });
        s.save(&p).unwrap();
        assert_eq!(AppState::load(&p).accounts, s.accounts);
    }

    #[test]
    fn detects_same_basename_on_same_account() {
        let folder = |id: &str, path: &str, account: &str| Folder {
            id: id.into(),
            path: PathBuf::from(path),
            account_id: account.into(),
            mode: SyncMode::Mirror,
            read_only: false,
            filters: FilterSet::default(),
        };
        let mut s = AppState::default();
        s.folders.push(folder("1", "C:/a/Docs", "acc1"));
        s.folders.push(folder("2", "C:/b/Docs", "acc2"));
        assert_eq!(s.colliding_folder_name(), None);
        s.folders.push(folder("3", "D:/x/docs", "acc1"));
        assert_eq!(s.colliding_folder_name().as_deref(), Some("docs"));
    }

    #[test]
    fn validate_rejects_bad_folders() {
        let mut s = AppState::default();
        s.accounts.push(Account { id: "a".into(), provider: Provider::GoogleDrive, email: "e".into(), mount_letter: None });
        let folder = |path: &str, account: &str| Folder {
            id: "1".into(),
            path: PathBuf::from(path),
            account_id: account.into(),
            mode: SyncMode::Mirror,
            read_only: false,
            filters: FilterSet::default(),
        };
        let abs = if cfg!(windows) { "C:/docs" } else { "/docs" };
        s.folders = vec![folder(abs, "a")];
        assert!(s.validate().is_ok());
        s.folders = vec![folder("relativa", "a")];
        assert!(s.validate().is_err());
        s.folders = vec![folder("--delete-after", "a")];
        assert!(s.validate().is_err());
        s.folders = vec![folder(abs, "fantasma")];
        assert!(s.validate().is_err());
    }

    #[test]
    fn corrupt_or_missing_gives_default() {
        let dir = tempfile::tempdir().unwrap();
        let p = dir.path().join("state.json");
        assert!(AppState::load(&p).accounts.is_empty());
        fs::write(&p, "{not json").unwrap();
        assert!(AppState::load(&p).accounts.is_empty());
    }

    #[test]
    fn validate_rejects_bad_mount_and_safety_settings() {
        let mut s = AppState::default();
        assert!(s.validate().is_ok());
        s.settings.max_delete_percent = 0;
        assert!(s.validate().is_err());
        s.settings.max_delete_percent = 50;
        s.settings.cache.max_age_hours = 0;
        assert!(s.validate().is_err());
        s.settings.cache.max_age_hours = 24;
        s.accounts.push(Account { id: "a".into(), provider: Provider::GoogleDrive, email: "e".into(), mount_letter: Some('1') });
        assert!(s.validate().is_err());
    }
}
