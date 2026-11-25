import { useState } from "react";
import { Activity, Clock, Filter, Folder, Info, SlidersHorizontal, Users, Settings2 } from "lucide-react";
import { cn } from "../../lib/cn";
import { useT, type MessageKey } from "../../i18n";
import { api, type AppState, type IntervalId, type Settings, type SyncStatus } from "../../lib/api";
import type { Theme, TrashRetention } from "./types";
import { GeneralPage } from "./pages/GeneralPage";
import { AccountsPage } from "./pages/AccountsPage";
import { FoldersPage } from "./pages/FoldersPage";
import { SchedulePage } from "./pages/SchedulePage";
import { FiltersPage } from "./pages/FiltersPage";
import { AdvancedPage } from "./pages/AdvancedPage";
import { AboutPage } from "./pages/AboutPage";
import { ActivityPage } from "./pages/ActivityPage";
import { NetworkSettings } from "./pages/NetworkSettings";

type PageId = "general" | "activity" | "accounts" | "folders" | "schedule" | "filters" | "advanced" | "about";

const NAV_ITEMS: { id: PageId; label: MessageKey; icon: typeof Settings2 }[] = [
  { id: "general", label: "nav.general", icon: Settings2 },
  { id: "accounts", label: "nav.accounts", icon: Users },
  { id: "folders", label: "nav.folders", icon: Folder },
  { id: "activity", label: "nav.activity", icon: Activity },
  { id: "schedule", label: "nav.schedule", icon: Clock },
  { id: "filters", label: "nav.filters", icon: Filter },
  { id: "advanced", label: "nav.advanced", icon: SlidersHorizontal },
];

interface SettingsScreenProps {
  state: AppState;
  status: SyncStatus | null;
  /** Persiste um novo estado completo. */
  onChange: (next: AppState) => void;
  /** Recarrega o estado do backend (após adicionar/remover conta). */
  onReload: () => void;
}

const trashFromDays = (days: number | null): TrashRetention =>
  days === 7 ? "7d" : days === null ? "off" : "30d";
const daysFromTrash = (value: TrashRetention): number | null =>
  value === "7d" ? 7 : value === "30d" ? 30 : null;
const kbps = (value: string) => Math.max(0, Math.floor(Number(value) || 0));

// App principal (SDD 7.3) — janela persistente, sidebar por categorias +
// rodapé fixo "Sobre". O estado vive no backend (`state.json`); cada página
// recebe uma fatia e devolve mudanças via `onChange`.
export function SettingsScreen({ state, status, onChange, onReload }: SettingsScreenProps) {
  const t = useT();
  const [page, setPage] = useState<PageId>("general");
  const { settings } = state;

  const patch = (changes: Partial<Settings>) =>
    onChange({ ...state, settings: { ...settings, ...changes } });

  const bandwidth = settings.bandwidth;
  const patchBandwidth = (changes: Partial<NonNullable<Settings["bandwidth"]>>) =>
    patch({ bandwidth: { upload_kbps: 0, download_kbps: 0, ...bandwidth, ...changes } });

  return (
    <div className="flex flex-1 overflow-hidden">
      <aside className="flex w-16 shrink-0 flex-col items-center justify-between overflow-y-auto bg-sidebar py-xs">
        <nav className="flex w-full flex-col items-center">
          {NAV_ITEMS.map((item) => (
            <RailItem
              key={item.id}
              active={page === item.id}
              icon={item.icon}
              label={t(item.label)}
              onClick={() => setPage(item.id)}
            />
          ))}
        </nav>

        <div className="flex w-full flex-col items-center gap-xs border-t border-hairline-soft pt-sm">
          <RailItem active={page === "about"} icon={Info} label={t("nav.about")} onClick={() => setPage("about")} />
        </div>
      </aside>

      <div className="flex-1 overflow-y-auto px-[40px] py-xl">
        <div className="w-full">
          {page === "general" && (
            <GeneralPage
              theme={settings.theme as Theme}
              onThemeChange={(theme) => patch({ theme })}
              language={settings.language}
              onLanguageChange={(language) => patch({ language })}
              autostart={settings.autostart}
              onAutostartChange={(autostart) => {
                patch({ autostart });
                api.setAutostart(autostart).catch(() => patch({ autostart: !autostart }));
              }}
            />
          )}
          {page === "accounts" && (
            <AccountsPage
              accounts={state.accounts}
              onLetterChange={(id, mount_letter) =>
                onChange({
                  ...state,
                  accounts: state.accounts.map((a) => (a.id === id ? { ...a, mount_letter } : a)),
                })
              }
              onReload={onReload}
              onRemove={async (id) => {
                await api.removeAccount(id);
                onReload();
              }}
            />
          )}
          {page === "folders" && (
            <FoldersPage
              folders={state.folders}
              accounts={state.accounts}
              status={status}
              onFoldersChange={(folders) => onChange({ ...state, folders })}
            />
          )}
          {page === "activity" && (
            <ActivityPage
              folders={state.folders}
              status={status}
              onFoldersChange={(folders) => onChange({ ...state, folders })}
            />
          )}
          {page === "schedule" && (
            <SchedulePage
              enabled={settings.schedule !== null}
              onEnabledChange={(on) =>
                patch({ schedule: on ? { interval: "hourly", at: "01:00" } : null })
              }
              interval={settings.schedule?.interval ?? "hourly"}
              onIntervalChange={(interval) =>
                patch({ schedule: { at: "01:00", ...settings.schedule, interval: interval as IntervalId } })
              }
              time={settings.schedule?.at ?? "01:00"}
              onTimeChange={(at) =>
                patch({ schedule: { interval: "daily", ...settings.schedule, at } })
              }
              nextSync={status?.next_sync ?? null}
              syncOnOpen={settings.sync_on_open}
              onSyncOnOpenChange={(sync_on_open) => patch({ sync_on_open })}
            />
          )}
          {page === "filters" && (
            <FiltersPage
              nameFilter={settings.global_filter.names}
              onNameFilterChange={(names) =>
                patch({ global_filter: { ...settings.global_filter, names } })
              }
              extensionFilter={settings.global_filter.extensions}
              onExtensionFilterChange={(extensions) =>
                patch({ global_filter: { ...settings.global_filter, extensions } })
              }
            />
          )}
          {page === "advanced" && (
            <>
            <AdvancedPage
              bandwidthEnabled={bandwidth !== null}
              onBandwidthEnabledChange={(on) =>
                patch({ bandwidth: on ? { upload_kbps: 1024, download_kbps: 1024 } : null })
              }
              uploadLimit={String(bandwidth?.upload_kbps ?? "")}
              onUploadLimitChange={(v) => patchBandwidth({ upload_kbps: kbps(v) })}
              downloadLimit={String(bandwidth?.download_kbps ?? "")}
              onDownloadLimitChange={(v) => patchBandwidth({ download_kbps: kbps(v) })}
              trashRetention={trashFromDays(settings.trash_days)}
              onTrashRetentionChange={(v) => patch({ trash_days: daysFromTrash(v) })}
              warnDuplicates={settings.warn_duplicates}
              onWarnDuplicatesChange={(warn_duplicates) => patch({ warn_duplicates })}
              cache={settings.cache}
              onCacheChange={(changes) => patch({ cache: { ...settings.cache, ...changes } })}
              maxDelete={settings.max_delete_percent}
              onMaxDeleteChange={(max_delete_percent) => patch({ max_delete_percent })}
            />
            <NetworkSettings settings={settings} onPatch={patch} />
            </>
          )}
          {page === "about" && <AboutPage />}
        </div>
      </div>
    </div>
  );
}

// Rail estreita ícone-em-cima/label-embaixo, indicador de accent na borda
// esquerda do item ativo — estilo de docs/image.png, adaptado pro nosso
// design system (1 accent só, sem cor por categoria).
function RailItem({
  active,
  icon: Icon,
  label,
  onClick,
}: {
  active: boolean;
  icon: typeof Settings2;
  label: string;
  onClick: () => void;
}) {
  return (
    <button
      type="button"
      onClick={onClick}
      className={cn(
        "relative flex w-full flex-col items-center gap-xxs px-xxs py-xxs text-center transition-colors",
        active ? "text-ink" : "text-text-muted hover:text-ink",
      )}
    >
      <span
        className={cn(
          "absolute left-0 top-[10px] h-6 w-[3px] rounded-r-full bg-accent transition-opacity",
          active ? "opacity-100" : "opacity-0",
        )}
      />
      <span
        className={cn(
          "flex size-9 items-center justify-center rounded-sm transition-colors",
          active && "bg-canvas-soft",
        )}
      >
        <Icon className="size-4" />
      </span>
      <span className="text-[10px] leading-tight">{label}</span>
    </button>
  );
}
