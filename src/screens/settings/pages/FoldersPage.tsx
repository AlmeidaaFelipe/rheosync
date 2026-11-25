import { useState } from "react";
import { Folder as FolderIcon, Pencil, Share2, X } from "lucide-react";
import { ItemModal } from "../../../components/ItemModal";
import { PageHeader } from "../PageHeader";
import { Button } from "../../../components/ui/Button";
import { Switch } from "../../../components/ui/Switch";
import { FolderModal } from "../../../components/FolderModal";
import { baseName, remoteSubpath, type Account, type DriveTarget, type Folder, type SyncStatus } from "../../../lib/api";
import { useT, type TFn } from "../../../i18n";

interface FoldersPageProps {
  folders: Folder[];
  accounts: Account[];
  status: SyncStatus | null;
  onFoldersChange: (folders: Folder[]) => void;
}

const KNOWN_STATES = ["idle", "syncing", "synced", "paused"];

function stateLabel(t: TFn, state: string | undefined): string {
  if (!state) return t("folders.state.idle");
  if (state.startsWith("error")) return t("folders.state.error");
  return KNOWN_STATES.includes(state)
    ? t(`folders.state.${state}` as "folders.state.idle")
    : state;
}

// SDD 7.3 — lista de pastas espelhadas; adicionar/editar via modal (SDD 7.4).
export function FoldersPage({ folders, accounts, status, onFoldersChange }: FoldersPageProps) {
  const t = useT();
  const [modalOpen, setModalOpen] = useState(false);
  const [editing, setEditing] = useState<Folder>();
  const [sharing, setSharing] = useState<DriveTarget | null>(null);

  const upsert = (folder: Folder) =>
    onFoldersChange(
      folders.some((f) => f.id === folder.id)
        ? folders.map((f) => (f.id === folder.id ? folder : f))
        : [...folders, folder],
    );

  const toggleReadOnly = (id: string) =>
    onFoldersChange(folders.map((f) => (f.id === id ? { ...f, read_only: !f.read_only } : f)));

  const accountLabel = (id: string) =>
    accounts.find((a) => a.id === id)?.email ?? t("folders.noAccount");

  const stateOf = (folder: Folder) => status?.folders.find((s) => s.folder === folder.path)?.state;

  return (
    <div>
      <PageHeader
        title={t("folders.title")}
        description={t("folders.desc")}
        action={
          <Button
            variant="outline"
            disabled={accounts.length === 0}
            onClick={() => {
              setEditing(undefined);
              setModalOpen(true);
            }}
          >
            {t("folders.add")}
          </Button>
        }
      />

      {folders.length === 0 ? (
        <p className="rounded-sm bg-field px-md py-lg text-center text-[14px] text-text-muted">
          {t("folders.empty")}
        </p>
      ) : (
        <div className="space-y-xs">
          {folders.map((folder) => (
            <div key={folder.id} className="rounded-sm bg-field px-md py-sm">
              <div className="flex items-center gap-sm">
                <span className="flex size-9 items-center justify-center rounded-[30%] bg-canvas-soft">
                  <FolderIcon className="size-4 text-text-muted" />
                </span>
                <div className="min-w-0 flex-1">
                  <p className="text-[14px] text-ink">{baseName(folder.path)}</p>
                  <p className="truncate text-[12px] text-text-faint" title={folder.path}>
                    {accountLabel(folder.account_id)} · {folder.path}
                  </p>
                </div>
                {folder.encrypted && <Badge>{t("folders.encrypted")}</Badge>}
                {folder.offline && <Badge>{t("folders.offline")}</Badge>}
                <span
                  title={stateOf(folder)?.startsWith("error") ? stateOf(folder) : undefined}
                  className="rounded-full bg-canvas-soft px-sm py-xxs text-[12px] text-text-muted"
                >
                  {stateLabel(t, stateOf(folder))}
                </span>
                {!folder.encrypted && (
                  <button
                    type="button"
                    aria-label={t("folders.share", { name: baseName(folder.path) })}
                    title={t("folders.share", { name: baseName(folder.path) })}
                    onClick={() =>
                      setSharing({
                        action: "open",
                        account_id: folder.account_id,
                        path: remoteSubpath(folder),
                        is_dir: true,
                        from_mount: false,
                        encrypted: false,
                      })
                    }
                    className="flex size-8 items-center justify-center rounded-sm text-text-muted hover:bg-canvas-soft hover:text-ink"
                  >
                    <Share2 className="size-4" />
                  </button>
                )}
                <button
                  type="button"
                  aria-label={t("common.edit", { name: baseName(folder.path) })}
                  onClick={() => {
                    setEditing(folder);
                    setModalOpen(true);
                  }}
                  className="flex size-8 items-center justify-center rounded-sm text-text-muted hover:bg-canvas-soft hover:text-ink"
                >
                  <Pencil className="size-4" />
                </button>
                <button
                  type="button"
                  aria-label={t("common.remove", { name: baseName(folder.path) })}
                  onClick={() => onFoldersChange(folders.filter((f) => f.id !== folder.id))}
                  className="flex size-8 items-center justify-center rounded-sm text-text-muted hover:bg-canvas-soft hover:text-ink"
                >
                  <X className="size-4" />
                </button>
              </div>

              <div className="mt-sm flex items-center justify-between border-t border-hairline-soft pt-sm">
                <span className="text-[14px] text-text-muted">{t("common.readOnly")}</span>
                <Switch
                  checked={folder.read_only}
                  onCheckedChange={() => toggleReadOnly(folder.id)}
                  label={`${t("common.readOnly")} — ${baseName(folder.path)}`}
                />
              </div>
            </div>
          ))}
        </div>
      )}

      <FolderModal
        open={modalOpen}
        onClose={() => setModalOpen(false)}
        accounts={accounts}
        folder={editing}
        onSave={upsert}
      />
      <ItemModal target={sharing} onClose={() => setSharing(null)} />
    </div>
  );
}

function Badge({ children }: { children: string }) {
  return <span className="rounded-full border border-hairline px-sm py-xxs text-[12px] text-text-muted">{children}</span>;
}
