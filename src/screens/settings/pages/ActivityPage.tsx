import { useCallback, useEffect, useState, type ReactNode } from "react";
import { X } from "lucide-react";
import { PageHeader } from "../PageHeader";
import { Button } from "../../../components/ui/Button";
import { Modal } from "../../../components/Modal";
import {
  api,
  baseName,
  errorMessage,
  formatBytes,
  formatDuration,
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
// O backend manda o horário como texto: formata se for uma data válida.
const whenOr = (value: string) => (Number.isNaN(Date.parse(value)) ? value : when(value));

function Section({
  title,
  action,
  className = "mb-xl",
  children,
}: {
  title: string;
  action?: ReactNode;
  className?: string;
  children: ReactNode;
}) {
  return (
    <section className={className}>
      <div className="mb-xs flex items-center justify-between gap-sm">
        <h2 className="text-[16px] font-medium text-ink">{title}</h2>
        {action}
      </div>
      {children}
    </section>
  );
}

// Listas dos popups: o cabeçalho fica fixo e só a lista rola.
const SCROLL = "max-h-[min(60vh,420px)] overflow-y-auto";

function SummaryCard({
  title,
  badge,
  highlight,
  text,
  textTitle,
  action,
  onAction,
}: {
  title: string;
  badge?: number;
  highlight?: boolean;
  text: string;
  textTitle?: string;
  action: string;
  onAction: () => void;
}) {
  return (
    <div className="flex min-w-0 flex-col justify-between gap-xs rounded-md border border-hairline-soft p-sm">
      <div className="min-w-0">
        <div className="flex items-start justify-between gap-xs">
          <h2 className="text-[14px] font-medium text-ink">{title}</h2>
          {badge ? (
            <span className={`rounded-full px-xs text-[12px] ${highlight ? "bg-accent text-on-primary" : "bg-field text-ink"}`}>
              {badge}
            </span>
          ) : null}
        </div>
        <p className="mt-xxs line-clamp-2 break-words text-[12px] text-text-muted" title={textTitle ?? text}>
          {text}
        </p>
      </div>
      <Button variant="outline" onClick={onAction}>
        {action}
      </Button>
    </div>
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
  const [open, setOpen] = useState<"conflicts" | "offline" | "history" | null>(null);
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
  const conflictCount = conflicts.reduce((n, f) => n + f.conflicts.length, 0);
  // Sem bytes pendentes (nenhum ainda, ou todos enviados): o rclone está listando e comparando.
  const checking = progress != null && (!progress.total_bytes || progress.bytes >= progress.total_bytes);
  const count = (n: number) => n.toLocaleString(document.documentElement.lang);
  const percent = progress?.total_bytes ? Math.min(100, (progress.bytes / progress.total_bytes) * 100) : 0;

  return (
    <div>
      <PageHeader title={t("activity.title")} />

      {error && (
        <p role="alert" className="mb-sm text-[14px] text-danger">
          {error}
        </p>
      )}

      {status && (
        <dl className="mb-lg grid grid-cols-3 gap-xs">
          {[
            [t("home.status"), status.paused || status.auto_pause ? t("folders.state.paused") : t("home.active")],
            [t("home.lastSync"), status.last_sync ? whenOr(status.last_sync) : "—"],
            [t("home.nextSync"), status.next_sync ? whenOr(status.next_sync) : t("home.realtime")],
          ].map(([label, value]) => (
            <div key={label} className="rounded-sm bg-field px-md py-sm">
              <dt className="text-[12px] text-text-muted">{label}</dt>
              <dd className="text-[14px] text-ink">{value}</dd>
            </div>
          ))}
        </dl>
      )}

      <Section title={t("activity.progress")} className="mb-lg">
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
              aria-valuenow={checking ? undefined : Math.round(percent)}
              aria-valuemin={0}
              aria-valuemax={100}
              className="my-xs h-1 rounded-full bg-track"
            >
              <div
                className={`h-1 rounded-full bg-accent ${checking ? "animate-pulse motion-reduce:animate-none" : ""}`}
                style={{ width: checking ? "100%" : `${percent}%` }}
              />
            </div>
            <p className="text-[12px] text-text-muted">
              {progress.waiting ? (
                t("activity.waiting")
              ) : (
                <>
                  {t("activity.checking", { listed: count(progress.listed), checks: count(progress.checks) })}
                  {progress.total_bytes > 0 && (
                    <span className="block">
                      {t("activity.progressLine", {
                        done: formatBytes(progress.bytes),
                        total: formatBytes(progress.total_bytes),
                        speed: formatBytes(progress.speed),
                      })}
                      {!checking && progress.eta != null && ` · ${t("activity.eta", { time: formatDuration(progress.eta) })}`}
                    </span>
                  )}
                </>
              )}
            </p>
          </div>
        ) : (
          <Empty>{t("activity.idle")}</Empty>
        )}
      </Section>

      <div className="grid grid-cols-[repeat(auto-fit,minmax(128px,1fr))] gap-sm">
        <SummaryCard
          title={t("activity.conflicts")}
          badge={conflictCount}
          highlight
          text={conflictCount === 0 ? t("activity.noConflicts") : t("activity.conflictsPending")}
          action={t("activity.open")}
          onAction={() => setOpen("conflicts")}
        />
        <SummaryCard
          title={t("activity.offline")}
          badge={offline.length}
          text={offline.length === 0 ? t("activity.noOffline") : offline.map((f) => remoteSubpath(f) || "/").join(", ")}
          action={t("activity.open")}
          onAction={() => setOpen("offline")}
        />
        <SummaryCard
          title={t("activity.history")}
          badge={history.length}
          text={history[0] ? `${baseName(history[0].folder)} · ${when(history[0].time)}` : t("activity.noHistory")}
          action={t("activity.open")}
          onAction={() => setOpen("history")}
        />
        <SummaryCard
          title={t("activity.diagnostics")}
          text={exported ? t("activity.exported", { path: exported }) : t("activity.diagnostics.short")}
          textTitle={t("activity.diagnostics.desc")}
          action={t("activity.diagnostics.button")}
          onAction={() =>
            api
              .exportDiagnostics()
              .then((path) => setExported(path ?? undefined))
              .catch(fail)
          }
        />
      </div>

      <Modal open={open === "conflicts"} onClose={() => setOpen(null)} size="lg" title={t("activity.conflicts")}>
        <div className="mb-xs flex items-center justify-between gap-sm">
          <p className="text-[12px] text-text-faint">{t("activity.keepHint")}</p>
          <Button variant="outline" onClick={() => void loadConflicts()}>
            {t("activity.refresh")}
          </Button>
        </div>
        {conflictCount === 0 ? (
          <Empty>{t("activity.noConflicts")}</Empty>
        ) : (
          <div className={SCROLL}>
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
                      <div key={`${v.kind}:${v.path}`} className="mt-xs flex items-center justify-between gap-sm">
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
          </div>
        )}
      </Modal>

      <Modal open={open === "offline"} onClose={() => setOpen(null)} title={t("activity.offline")}>
        {offline.length === 0 ? (
          <Empty>{t("activity.noOffline")}</Empty>
        ) : (
          <div className={`${SCROLL} space-y-xs`}>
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
      </Modal>

      <Modal open={open === "history"} onClose={() => setOpen(null)} size="lg" title={t("activity.history")}>
        {history.length === 0 ? (
          <Empty>{t("activity.noHistory")}</Empty>
        ) : (
          <ul className={`${SCROLL} divide-y divide-hairline-soft rounded-sm bg-field px-md`}>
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
                {e.ok && e.message && <p className="break-all text-[12px] text-text-muted">{e.message}</p>}
              </li>
            ))}
          </ul>
        )}
      </Modal>
    </div>
  );
}
