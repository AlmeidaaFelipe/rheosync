import { invoke } from "@tauri-apps/api/core";
import { t } from "../i18n";

// Tipos espelham `rheosync_core::state` (serde, snake_case).
export interface Filters {
  names: string[];
  extensions: string[];
  /** Desliga a proteção de arquivos sigilosos (só no filtro global). */
  allow_secrets?: boolean;
  /** Sigilosos liberados: nome ou caminho relativo. */
  allowed?: string[];
}

export type ColorFilter = "none" | "grayscale" | "protanopia" | "deuteranopia" | "tritanopia";

export interface A11y {
  high_contrast: boolean;
  /** 0 (padrão) a 3. */
  text_size: number;
  color_filter: ColorFilter;
  reduce_motion: boolean;
  highlight_interactive: boolean;
  text_spacing: boolean;
  /** Permite selecionar o texto da interface (campos de entrada sempre permitem). */
  text_selection: boolean;
  /** Segue o alto contraste e o movimento reduzido do sistema até o usuário ajustar algo. */
  auto: boolean;
}

export interface Account {
  id: string;
  provider: string;
  email: string;
  /** Letra da unidade do Drive Virtual (Windows); ausente = automática. */
  mount_letter?: string | null;
}

export interface Folder {
  id: string;
  path: string;
  account_id: string;
  mode: "virtual_drive" | "mirror";
  read_only: boolean;
  filters: Filters;
  /** Caminho no Drive; ausente = nome da pasta local. */
  remote_path?: string | null;
  excluded?: string[];
  only_files?: string[];
  offline?: boolean;
  conflict?: ConflictPolicy;
  encrypted?: boolean;
}

export type ConflictPolicy = "keep_both" | "newer" | "older" | "larger" | "smaller" | "local" | "remote";

export type ProxyMode = "system" | "none" | "manual";

export interface BandwidthWindow {
  from: string;
  to: string;
  upload_kbps: number;
  download_kbps: number;
}

export type IntervalId = "hourly" | "every6_hours" | "daily" | "weekly";

export interface Settings {
  theme: "dark" | "light" | "system";
  language: "system" | "en" | "pt-BR";
  autostart: boolean;
  schedule: { interval: IntervalId; at: string } | null;
  sync_on_open: boolean;
  bandwidth: { upload_kbps: number; download_kbps: number } | null;
  trash_days: number | null;
  warn_duplicates: boolean;
  cache: { max_age_hours: number; max_size_gb: number | null };
  max_delete_percent: number;
  global_filter: Filters;
  proxy: { mode: ProxyMode; url: string };
  bandwidth_schedule: BandwidthWindow | null;
  pause_on_metered: boolean;
  pause_on_battery_below: number | null;
  context_menu: boolean;
  close_to_tray: boolean;
  a11y: A11y;
  onboarded: boolean;
}

export interface AppState {
  accounts: Account[];
  folders: Folder[];
  settings: Settings;
}

export interface FolderStatus {
  folder: string;
  state: string;
}

export interface SyncStatus {
  paused: boolean;
  last_sync: string | null;
  next_sync: string | null;
  folders: FolderStatus[];
  mounts: string[];
  progress: Progress | null;
  auto_pause: "metered" | "battery" | null;
}

export interface Progress {
  folder: string;
  file: string;
  bytes: number;
  total_bytes: number;
  speed: number;
  eta: number | null;
  listed: number;
  checks: number;
  waiting: boolean;
}

export interface Preview {
  upload: number;
  download: number;
  delete: number;
}

export interface HistoryEntry {
  time: string;
  folder: string;
  ok: boolean;
  transferred: number;
  deleted: number;
  errors: number;
  conflicts: number;
  bytes: number;
  seconds: number;
  message: string;
}

export interface ConflictVersion {
  path: string;
  kind: "current" | "local" | "remote" | "copy";
  size: number;
  modified: number;
}

export interface FolderConflicts {
  folder_id: string;
  path: string;
  conflicts: { original: string; versions: ConflictVersion[] }[];
}

/** Item do Drive sobre o qual agir (menu de clique direito ou lista de pastas). */
export interface DriveTarget {
  action: "open" | "link" | "offline";
  account_id: string;
  path: string;
  is_dir: boolean;
  from_mount: boolean;
  encrypted: boolean;
}

export interface Prereqs {
  rclone: boolean;
  fs_driver: boolean;
  fs_driver_name: string;
}

export const api = {
  getState: () => invoke<AppState>("get_state"),
  saveState: (state: AppState) => invoke<void>("save_state", { state }),
  pickFolder: () => invoke<string | null>("pick_folder"),
  suggestExclusions: (path: string) => invoke<string[]>("suggest_exclusions", { path }),
  addAccount: (provider: string) => invoke<Account>("add_account", { provider }),
  removeAccount: (id: string) => invoke<void>("remove_account", { id }),
  cancelLogin: () => invoke<void>("cancel_login"),
  setPaused: (paused: boolean) => invoke<void>("set_paused", { paused }),
  syncNow: () => invoke<void>("sync_now"),
  syncStatus: () => invoke<SyncStatus>("sync_status"),
  checkPrerequisites: () => invoke<Prereqs>("check_prerequisites"),
  setAutostart: (enabled: boolean) => invoke<void>("set_autostart", { enabled }),
  checkUpdate: () => invoke<string | null>("check_update"),
  installUpdate: () => invoke<void>("install_update"),
  openInDrive: (accountId: string, path: string) => invoke<void>("open_in_drive", { accountId, path }),
  shareLink: (accountId: string, path: string) => invoke<string>("share_link", { accountId, path }),
  remoteDirs: (accountId: string, path: string) => invoke<string[]>("remote_dirs", { accountId, path }),
  makeOffline: (accountId: string, path: string, isDir: boolean) =>
    invoke<Folder>("make_offline", { accountId, path, isDir }),
  setFolderPassword: (folder: Folder, password: string) =>
    invoke<void>("set_folder_password", { folder, password }),
  previewSync: (folder: Folder) => invoke<Preview>("preview_sync", { folder }),
  syncHistory: () => invoke<HistoryEntry[]>("sync_history"),
  listConflicts: () => invoke<FolderConflicts[]>("list_conflicts"),
  resolveConflict: (folderId: string, original: string, keep: string | null) =>
    invoke<void>("resolve_conflict", { folderId, original, keep }),
  exportDiagnostics: () => invoke<string | null>("export_diagnostics"),
  takeShellAction: () => invoke<DriveTarget | null>("take_shell_action"),
};

/** Caminho no Drive de uma pasta espelhada. */
export function remoteSubpath(folder: Folder): string {
  // Raiz de unidade ("H:\") vira "H", igual ao backend.
  return folder.remote_path ?? baseName(folder.path).replace(/:$/, "");
}

/** Horas levam os minutos ("1h 30m"); abaixo disso, só "1m" ou "1s". */
export function formatDuration(seconds: number): string {
  const s = Math.max(0, Math.round(seconds));
  if (s < 60) return `${s}s`;
  const m = Math.floor(s / 60);
  if (m < 60) return `${m}m`;
  const h = Math.floor(m / 60);
  return m % 60 ? `${h}h ${m % 60}m` : `${h}h`;
}

export function formatBytes(bytes: number): string {
  const units = ["B", "KB", "MB", "GB", "TB"];
  const i = Math.min(units.length - 1, Math.floor(Math.log(Math.max(bytes, 1)) / Math.log(1024)));
  return `${(bytes / 1024 ** i).toLocaleString(document.documentElement.lang, { maximumFractionDigits: 1 })} ${units[i]}`;
}

export function baseName(path: string): string {
  return path.split(/[\\/]/).filter(Boolean).pop() ?? path;
}

export function errorMessage(e: unknown): string {
  // Fora do Tauri (ex.: navegador) `window.__TAURI_INTERNALS__` não existe.
  if (e instanceof TypeError && e.message.includes("'invoke'")) return t("error.noBackend");
  return typeof e === "string" ? e : e instanceof Error ? e.message : t("error.unexpected");
}
