import { useCallback, useEffect, useState, type ReactNode } from "react";
import { X } from "lucide-react";
import { PageHeader } from "../PageHeader";
import { Button } from "../../../components/ui/Button";
import {
  api,
  baseName,
  errorMessage,
  formatBytes,
  remoteSubpath,
  type Folder,
  type FolderConflicts,
  type HistoryEntry,
  type SyncStatus,
} from "../../../lib/api";
import { useT } from "../../../i18n";

interface ActivityPageProps {
  folders: Folder[];
  status: SyncStatus | null;
  onFoldersChange: (folders: Folder[]) => void;
}

const when = (value: string | number) => new Date(value).toLocaleString(document.documentElement.lang);

function Section({ title, action, children }: { title: string; action?: ReactNode; children: ReactNode }) {
  return (
    <section className="mb-xl">
      <div className="mb-xs flex items-center justify-between gap-sm">
        <h2 className="text-[16px] font-medium text-ink">{title}</h2>
        {action}
      </div>
      {children}
    </section>
  );
}

const Empty = ({ children }: { children: string }) => (
  <p className="rounded-sm bg-field px-md py-sm text-[14px] text-text-muted">{children}</p>
);

export function ActivityPage({ folders, status, onFoldersChange }: ActivityPageProps) {
  const t = useT();
  const [history, setHistory] = useState<HistoryEntry[]>([]);
  const [conflicts, setConflicts] = useState<FolderConflicts[]>([]);
  const [exported, setExported] = useState<string>();
  const [error, setError] = useState<string>();
  const progress = status?.progress;

  const fail = (e: unknown) => setError(errorMessage(e));
  const loadConflicts = useCallback(() => api.listConflicts().then(setConflicts).catch(fail), []);

  // Recarrega ao abrir e sempre que uma sincronização termina.
  const syncing = progress != null;
  useEffect(() => {
    api.syncHistory().then(setHistory).catch(fail);
    loadConflicts();
  }, [syncing, status?.last_sync, loadConflicts]);

  const resolve = (folderId: string, original: string, keep: string | null) =>
    api.resolveConflict(folderId, original, keep).then(loadConflicts).catch(fail);

  const offline = folders.filter((f) => f.offline);
  const percent = progress?.total_bytes ? Math.min(100, (progress.bytes / progress.total_bytes) * 100) : 0;

  return (
    <div>
      <PageHeader title={t("activity.title")} />

      {error && (
        <p role="alert" className="mb-sm text-[14px] text-danger">
          {error}
        </p>
      )}

      <Section title={t("activity.progress")}>
        {status?.auto_pause && (
          <p className="mb-xs text-[14px] text-ink">
            {status.auto_pause === "metered" ? t("activity.pausedMetered") : t("activity.pausedBattery")}
          </p>
        )}
        {progress ? (
          <div className="rounded-sm bg-field px-md py-sm">
            <p className="truncate text-[14px] text-ink" title={progress.folder}>
              {baseName(progress.folder)}
              {progress.file && ` · ${progress.file}`}
            </p>
            <div
              role="progressbar"
              aria-label={t("activity.progress")}
              aria-valuenow={Math.round(percent)}
              aria-valuemin={0}
              aria-valuemax={100}
              className="my-xs h-1 rounded-full bg-track"
            >
              <div className="h-1 rounded-full bg-accent" style={{ width: `${percent}%` }} />
            </div>
            <p className="text-[12px] text-text-muted">
              {t("activity.progressLine", {
                done: formatBytes(progress.bytes),
                total: formatBytes(progress.total_bytes),
                speed: formatBytes(progress.speed),
              })}
              {progress.eta != null && ` · ${t("activity.eta", { seconds: Math.round(progress.eta) })}`}
            </p>
          </div>
        ) : (
          <Empty>{t("activity.idle")}</Empty>
        )}
      </Section>

      <Section
        title={t("activity.conflicts")}
        action={
          <Button variant="outline" onClick={() => void loadConflicts()}>
            {t("activity.refresh")}
          </Button>
        }
      >
        {conflicts.length === 0 ? (
          <Empty>{t("activity.noConflicts")}</Empty>
        ) : (
          <>
            <p className="mb-xs text-[12px] text-text-faint">{t("activity.keepHint")}</p>
            <div className="space-y-xs">
              {conflicts.flatMap((folder) =>
                folder.conflicts.map((group) => (
                  <div key={`${folder.folder_id}/${group.original}`} className="rounded-sm bg-field px-md py-sm">
                    <div className="flex items-center justify-between gap-sm">
                      <p className="min-w-0 truncate text-[14px] text-ink" title={`${folder.path} · ${group.original}`}>
                        {baseName(folder.path)} / {group.original}
                      </p>
                      <Button variant="pill-soft" onClick={() => void resolve(folder.folder_id, group.original, null)}>
                        {t("activity.keepAll")}
                      </Button>
                    </div>
                    {group.versions.map((v) => (
                      <div key={v.path} className="mt-xs flex items-center justify-between gap-sm">
                        <p className="text-[12px] text-text-muted">
                          {t(`activity.kind.${v.kind}`)} · {formatBytes(v.size)} · {when(v.modified * 1000)}
                        </p>
                        <Button
                          variant="outline"
                          aria-label={`${t("activity.keepThis")}: ${v.path}`}
                          onClick={() => void resolve(folder.folder_id, group.original, v.path)}
                        >
                          {t("activity.keepThis")}
                        </Button>
                      </div>
                    ))}
                  </div>
                )),
              )}
            </div>
          </>
        )}
      </Section>

      <Section title={t("activity.offline")}>
        {offline.length === 0 ? (
          <Empty>{t("activity.noOffline")}</Empty>
        ) : (
          <div className="space-y-xs">
            {offline.map((f) => (
              <div key={f.id} className="flex items-center gap-sm rounded-sm bg-field px-md py-sm">
                <div className="min-w-0 flex-1">
                  <p className="truncate text-[14px] text-ink">
                    {remoteSubpath(f) || "/"}
                    {f.only_files?.length ? ` · ${f.only_files.join(", ")}` : ""}
                  </p>
                  <p className="truncate text-[12px] text-text-faint" title={f.path}>
                    {f.path}
                  </p>
                </div>
                <button
                  type="button"
                  aria-label={t("activity.removeOffline", { name: remoteSubpath(f) || "/" })}
                  title={t("activity.removeOffline", { name: remoteSubpath(f) || "/" })}
                  onClick={() => onFoldersChange(folders.filter((other) => other.id !== f.id))}
                  className="flex size-8 items-center justify-center rounded-sm text-text-muted hover:bg-canvas-soft hover:text-ink"
                >
                  <X className="size-4" />
                </button>
              </div>
            ))}
          </div>
        )}
      </Section>

      <Section title={t("activity.history")}>
        {history.length === 0 ? (
          <Empty>{t("activity.noHistory")}</Empty>
        ) : (
          <ul className="max-h-[280px] divide-y divide-hairline-soft overflow-y-auto rounded-sm bg-field px-md">
            {history.map((e, i) => (
              <li key={`${e.time}-${i}`} className="py-xs">
                <p className="text-[14px] text-ink">
                  {baseName(e.folder)} · <span className="text-text-muted">{when(e.time)}</span>
                </p>
                <p className={`text-[12px] ${e.ok ? "text-text-muted" : "text-danger"}`}>
                  {e.ok
                    ? t("activity.historyLine", {
                        transferred: e.transferred,
                        deleted: e.deleted,
                        conflicts: e.conflicts,
                      })
                    : e.message}
                </p>
              </li>
            ))}
          </ul>
        )}
      </Section>

      <Section
        title={t("activity.diagnostics")}
        action={
          <Button
            variant="outline"
            onClick={() =>
              api
                .exportDiagnostics()
                .then((path) => setExported(path ?? undefined))
                .catch(fail)
            }
          >
            {t("activity.diagnostics")}
          </Button>
        }
      >
        <p className="text-[14px] text-text-muted">{t("activity.diagnostics.desc")}</p>
        {exported && <p className="mt-xs break-all text-[14px] text-success">{t("activity.exported", { path: exported })}</p>}
      </Section>
    </div>
  );
}
