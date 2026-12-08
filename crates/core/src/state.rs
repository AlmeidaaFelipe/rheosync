//! Estado persistido do app (contas, pastas, configurações).

use crate::{schedule::Interval, FilterSet, Provider, SyncMode};
use chrono::NaiveTime;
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

/// Quem vence quando um arquivo muda dos dois lados. O perdedor é renomeado
/// (`.conflictN`), nunca apagado.
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum ConflictPolicy {
    #[default]
    KeepBoth,
    Newer,
    Older,
    Larger,
    Smaller,
    Local,
    Remote,
}

impl ConflictPolicy {
    /// Valor de `--conflict-resolve`; no bisync o lado 1 é o local.
    pub fn rclone_value(self) -> Option<&'static str> {
        match self {
            Self::KeepBoth => None,
            Self::Newer => Some("newer"),
            Self::Older => Some("older"),
            Self::Larger => Some("larger"),
            Self::Smaller => Some("smaller"),
            Self::Local => Some("path1"),
            Self::Remote => Some("path2"),
        }
    }
}

#[derive(Debug, Clone, Default, Serialize, Deserialize)]
pub struct Folder {
    pub id: String,
    pub path: PathBuf,
    pub account_id: String,
    pub mode: SyncMode,
    pub read_only: bool,
    pub filters: FilterSet,
    /// Caminho no Drive; `None` = nome da pasta local.
    #[serde(default)]
    pub remote_path: Option<String>,
    /// Subpastas do Drive fora do espelhamento (relativas).
    #[serde(default)]
    pub excluded: Vec<String>,
    /// Se não vazio, só esses arquivos da raiz são sincronizados.
    #[serde(default)]
    pub only_files: Vec<String>,
    /// Criada por "Disponível offline".
    #[serde(default)]
    pub offline: bool,
    #[serde(default)]
    pub conflict: ConflictPolicy,
    /// Conteúdo cifrado no Drive (backend `crypt`); a senha fica no cofre.
    #[serde(default)]
    pub encrypted: bool,
}

/// Pastas de sistema na raiz de um volume Windows: o acesso é negado ou é lixo.
const VOLUME_SYSTEM_DIRS: [&str; 4] = ["$RECYCLE.BIN", "$Recycle.Bin", "System Volume Information", "Config.Msi"];

impl Folder {
    /// Raiz de unidade (`H:\`) ou de compartilhamento: não tem nome de pasta.
    fn is_volume_root(&self) -> bool {
        self.path.has_root() && self.path.parent().is_none()
    }

    /// Nome da pasta local; numa raiz de unidade, a letra (`H:\` → `H`).
    pub fn name(&self) -> String {
        if let Some(n) = self.path.file_name() {
            return n.to_string_lossy().into_owned();
        }
        let text = self.path.to_string_lossy();
        text.split(['\\', '/']).rfind(|s| !s.is_empty()).unwrap_or_default().trim_end_matches(':').to_string()
    }

    /// Subpastas fora da sincronização, incluindo as de sistema do volume.
    pub fn all_excluded(&self) -> Vec<String> {
        let mut all = self.excluded.clone();
        if self.is_volume_root() {
            all.extend(VOLUME_SYSTEM_DIRS.map(String::from));
        }
        all
    }

    /// Caminho relativo à raiz da conta no provedor.
    pub fn remote_subpath(&self) -> String {
        self.remote_path.clone().unwrap_or_else(|| self.name())
    }

    /// `rel` (relativo à pasta local) fica fora da sincronização?
    pub fn ignores(&self, global: &FilterSet, rel: &Path) -> bool {
        let unix = rel.to_string_lossy().replace('\\', "/");
        let mut filters = self.filters.merged(global);
        // Arquivos escolhidos um a um entram mesmo que pareçam sigilosos.
        filters.allow_secrets |= !self.only_files.is_empty();
        filters.excludes(rel)
            || self.all_excluded().iter().any(|e| unix == *e || unix.starts_with(&format!("{e}/")))
            || (!self.only_files.is_empty() && !self.only_files.contains(&unix))
    }
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct Bandwidth {
    pub upload_kbps: u32,
    pub download_kbps: u32,
}

/// Limite que vale só entre `from` e `to` ("HH:MM"); fora disso vale o base.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct BandwidthWindow {
    pub from: String,
    pub to: String,
    pub upload_kbps: u32,
    pub download_kbps: u32,
}

#[derive(Debug, Clone, Copy, Default, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum ProxyMode {
    /// Proxy manual configurado no sistema (ou variáveis de ambiente).
    #[default]
    System,
    None,
    Manual,
}

#[derive(Debug, Clone, Default, PartialEq, Serialize, Deserialize)]
#[serde(default)]
pub struct Proxy {
    pub mode: ProxyMode,
    /// `http(s)://host:porta`, sem credenciais.
    pub url: String,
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

/// Filtro de cor aplicado à janela inteira.
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum ColorFilter {
    #[default]
    None,
    Grayscale,
    Protanopia,
    Deuteranopia,
    Tritanopia,
}

/// Recursos de acessibilidade, todos independentes e desligados por padrão.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[serde(default)]
pub struct Accessibility {
    pub high_contrast: bool,
    /// Nível de tamanho do texto, 0 (padrão) a 3.
    pub text_size: u8,
    pub color_filter: ColorFilter,
    pub reduce_motion: bool,
    /// Destaca links e elementos interativos.
    pub highlight_interactive: bool,
    /// Espaçamento de texto do WCAG 1.4.12.
    pub text_spacing: bool,
    /// Permite selecionar o texto da interface; desligado, a seleção fica bloqueada (campos de entrada não são afetados).
    pub text_selection: bool,
    /// Ligado: segue o alto contraste e o movimento reduzido do sistema. Qualquer ajuste manual desliga.
    pub auto: bool,
}

impl Default for Accessibility {
    fn default() -> Self {
        Self {
            high_contrast: false,
            text_size: 0,
            color_filter: ColorFilter::None,
            reduce_motion: false,
            highlight_interactive: false,
            text_spacing: false,
            text_selection: false,
            auto: true,
        }
    }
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
    pub proxy: Proxy,
    pub bandwidth_schedule: Option<BandwidthWindow>,
    /// Pausa o espelhamento em conexão limitada.
    pub pause_on_metered: bool,
    /// Pausa o espelhamento na bateria abaixo desta %; `None` = desligado.
    pub pause_on_battery_below: Option<u8>,
    /// Itens do Rheosync no menu de clique direito do Explorer.
    pub context_menu: bool,
    /// Fechar a janela esconde na bandeja; desligado, encerra o app.
    pub close_to_tray: bool,
    /// Preferências de acessibilidade (menu da barra superior e Configurações > Geral).
    pub a11y: Accessibility,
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
            proxy: Proxy::default(),
            bandwidth_schedule: None,
            pause_on_metered: false,
            pause_on_battery_below: None,
            context_menu: false,
            close_to_tray: true,
            a11y: Accessibility::default(),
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

    /// Caminho remoto repetido na mesma conta: as duas pastas se misturariam.
    pub fn colliding_folder_name(&self) -> Option<String> {
        let mut seen = std::collections::HashSet::new();
        self.folders.iter().find_map(|f| {
            let name = f.remote_subpath();
            (!seen.insert((f.account_id.as_str(), name.to_lowercase()))).then_some(name)
        })
    }

    /// Mudança que deixaria dados cifrados órfãos ou misturados com texto puro.
    pub fn breaks_encryption(&self, next: &AppState) -> bool {
        self.folders.iter().any(|old| {
            next.folders.iter().find(|n| n.id == old.id).is_some_and(|n| {
                n.encrypted != old.encrypted
                    || (old.encrypted
                        && (n.account_id != old.account_id || n.remote_subpath() != old.remote_subpath()))
            })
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
        if s.proxy.mode == ProxyMode::Manual && !valid_proxy_url(&s.proxy.url) {
            return Err("invalid proxy address (use http://host:port, without credentials)".into());
        }
        if let Some(w) = &s.bandwidth_schedule {
            let time = |t: &str| t.len() == 5 && NaiveTime::parse_from_str(t, "%H:%M").is_ok();
            if !time(&w.from) || !time(&w.to) || w.from == w.to {
                return Err("invalid bandwidth schedule".into());
            }
        }
        if s.pause_on_battery_below.is_some_and(|p| !(1..=95).contains(&p)) {
            return Err("invalid battery limit".into());
        }
        if !valid_filters(&s.global_filter) {
            return Err("invalid filter".into());
        }
        for f in &self.folders {
            // O id vira nome de arquivo (filtros, lixeira) e de remote.
            if f.id.is_empty() || !f.id.chars().all(|c| c.is_ascii_alphanumeric() || c == '-' || c == '_') {
                return Err("invalid folder id".into());
            }
            if !valid_filters(&f.filters) {
                return Err("invalid filter".into());
            }
            let root_ok = f.remote_path.as_deref() == Some("") && !f.only_files.is_empty();
            if !(root_ok || valid_rel_path(&f.remote_subpath())) {
                return Err("invalid remote path".into());
            }
            if !f.excluded.iter().all(|e| valid_rel_path(e)) {
                return Err("invalid excluded subfolder".into());
            }
            if !f.only_files.iter().all(|n| valid_rel_path(n) && !n.contains('/')) {
                return Err("invalid file name".into());
            }
            if f.encrypted && (f.offline || !f.only_files.is_empty()) {
                return Err("encryption is only available for whole folders".into());
            }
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

/// Caminho relativo com `/`, sem `..`, sem barra invertida nem quebra de linha.
pub fn valid_rel_path(p: &str) -> bool {
    !p.is_empty()
        && !p.contains(['\\', '\n', '\r', '\0'])
        && p.split('/').all(|seg| !seg.is_empty() && seg != "." && seg != "..")
}

/// Quebra de linha viraria uma regra extra no arquivo de filtros.
fn valid_filters(f: &FilterSet) -> bool {
    f.names.iter().chain(&f.extensions).chain(&f.allowed).all(|s| !s.contains(['\n', '\r', '\0']))
}

fn valid_proxy_url(url: &str) -> bool {
    let Some(rest) = url.strip_prefix("http://").or_else(|| url.strip_prefix("https://")) else {
        return false;
    };
    let rest = rest.strip_suffix('/').unwrap_or(rest);
    rest.rsplit_once(':').is_some_and(|(host, port)| {
        !host.is_empty()
            && !host.contains(|c: char| c.is_whitespace() || c == '@' || c == '/')
            && port.parse::<u16>().is_ok_and(|p| p > 0)
    })
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a11y_defaults_and_ignores_legacy_flag() {
        let s: AppState = serde_json::from_str(
            r#"{"settings":{"accessibility":true,"a11y":{"text_size":2,"color_filter":"tritanopia"}}}"#,
        )
        .unwrap();
        let a = s.settings.a11y;
        assert_eq!((a.text_size, a.color_filter, a.high_contrast), (2, ColorFilter::Tritanopia, false));
        assert!(a.auto && !a.text_selection);
        let manual: Accessibility = serde_json::from_str(r#"{"auto":false}"#).unwrap();
        assert!(!manual.auto);
    }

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
            ..Folder::default()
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
            ..Folder::default()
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

    fn state_with(folder: Folder) -> AppState {
        let mut s = AppState::default();
        s.accounts.push(Account { id: "a".into(), provider: Provider::GoogleDrive, email: "e".into(), mount_letter: None });
        s.folders.push(folder);
        s
    }

    fn folder() -> Folder {
        Folder {
            id: "1".into(),
            path: PathBuf::from(if cfg!(windows) { "C:/Docs" } else { "/Docs" }),
            account_id: "a".into(),
            ..Folder::default()
        }
    }

    #[test]
    fn old_state_json_still_loads() {
        let json = r#"{"accounts":[],"folders":[{"id":"1","path":"C:/Docs","account_id":"a","mode":"mirror","read_only":false,"filters":{"names":[],"extensions":[]}}],"settings":{"theme":"dark"}}"#;
        let s: AppState = serde_json::from_str(json).unwrap();
        assert_eq!(s.folders.len(), 1);
        assert_eq!(s.folders[0].conflict, ConflictPolicy::KeepBoth);
        assert_eq!(s.folders[0].remote_subpath(), "Docs");
        assert_eq!(s.settings.proxy.mode, ProxyMode::System);
        assert!(!s.settings.context_menu);
    }

    #[cfg(windows)]
    #[test]
    fn drive_root_is_a_valid_folder_named_by_its_letter() {
        let root = Folder { path: r"H:\".into(), ..folder() };
        assert_eq!(root.remote_subpath(), "H");
        assert!(state_with(root.clone()).validate().is_ok());
        let global = FilterSet::default();
        assert!(root.ignores(&global, Path::new(r"System Volume Information\x")));
        assert!(root.ignores(&global, Path::new(r"$RECYCLE.BIN\x")));
        assert!(root.ignores(&global, Path::new(r"Config.Msi\x")));
        assert!(!root.ignores(&global, Path::new("a.txt")));
        let normal = Folder { path: r"C:\Docs".into(), ..folder() };
        assert_eq!(normal.remote_subpath(), "Docs");
        assert!(normal.all_excluded().is_empty());
    }

    #[test]
    fn validate_rejects_path_tricks_in_new_fields() {
        assert!(state_with(folder()).validate().is_ok());
        for bad in ["../x", "a/../b", "/abs", "a\\b", "a\nb", ""] {
            assert!(state_with(Folder { remote_path: Some(bad.into()), ..folder() }).validate().is_err(), "{bad:?}");
        }
        assert!(state_with(Folder { remote_path: Some("".into()), only_files: vec!["f.txt".into()], ..folder() }).validate().is_ok());
        assert!(state_with(Folder { only_files: vec!["a/b".into()], ..folder() }).validate().is_err());
        assert!(state_with(Folder { excluded: vec!["..".into()], ..folder() }).validate().is_err());
        assert!(state_with(Folder { id: "..\\x".into(), ..folder() }).validate().is_err());
        let names = FilterSet::new(vec!["a\n+ **".into()], vec![]);
        assert!(state_with(Folder { filters: names, ..folder() }).validate().is_err());
    }

    #[test]
    fn validate_proxy_window_and_battery() {
        let mut s = state_with(folder());
        s.settings.proxy = Proxy { mode: ProxyMode::Manual, url: "http://proxy:8080".into() };
        assert!(s.validate().is_ok());
        for bad in ["proxy:8080", "http://u:p@proxy:8080", "http://proxy", "http://:80", "ftp://x:1"] {
            s.settings.proxy.url = bad.into();
            assert!(s.validate().is_err(), "{bad}");
        }
        s.settings.proxy.mode = ProxyMode::System;
        s.settings.bandwidth_schedule = Some(BandwidthWindow { from: "08:00".into(), to: "8h".into(), upload_kbps: 1, download_kbps: 1 });
        assert!(s.validate().is_err());
        s.settings.bandwidth_schedule = None;
        s.settings.pause_on_battery_below = Some(0);
        assert!(s.validate().is_err());
    }

    #[test]
    fn encryption_is_immutable() {
        let plain = state_with(folder());
        let enc = state_with(Folder { encrypted: true, ..folder() });
        assert!(plain.breaks_encryption(&enc));
        assert!(enc.breaks_encryption(&plain));
        assert!(enc.breaks_encryption(&state_with(Folder { encrypted: true, remote_path: Some("x".into()), ..folder() })));
        assert!(!enc.breaks_encryption(&enc));
        assert!(!enc.breaks_encryption(&AppState::default()));
    }

    #[test]
    fn ignores_covers_filters_subfolders_and_only_files() {
        let g = FilterSet::new(vec![".git".into()], vec![]);
        let f = Folder { excluded: vec!["Old".into()], ..folder() };
        assert!(f.ignores(&g, Path::new(".git/x")));
        assert!(f.ignores(&g, Path::new("Old/a.txt")));
        assert!(!f.ignores(&g, Path::new("Older/a.txt")));
        let one = Folder { only_files: vec!["a.txt".into()], ..folder() };
        assert!(!one.ignores(&g, Path::new("a.txt")));
        assert!(one.ignores(&g, Path::new("b.txt")));
    }
}
