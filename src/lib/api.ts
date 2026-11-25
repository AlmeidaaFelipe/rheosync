import { invoke } from "@tauri-apps/api/core";
import { t } from "../i18n";

// Tipos espelham `rheosync_core::state` (serde, snake_case).
export interface Filters {
  names: string[];
  extensions: string[];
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
};

export function baseName(path: string): string {
  return path.split(/[\\/]/).filter(Boolean).pop() ?? path;
}

export function errorMessage(e: unknown): string {
  return typeof e === "string" ? e : e instanceof Error ? e.message : t("error.unexpected");
}
