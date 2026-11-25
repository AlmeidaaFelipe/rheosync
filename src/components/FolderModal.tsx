import { useEffect, useState } from "react";
import { Modal } from "./Modal";
import { Button } from "./ui/Button";
import { Select } from "./ui/Select";
import { Switch } from "./ui/Switch";
import { TagInput } from "./ui/TagInput";
import { api, errorMessage, type Account, type Folder } from "../lib/api";
import { useT } from "../i18n";

interface FolderModalProps {
  open: boolean;
  onClose: () => void;
  accounts: Account[];
  /** Pasta em edição; ausente = adicionar. */
  folder?: Folder;
  onSave: (folder: Folder) => void;
}

// SDD 7.4 — diálogo nativo de pasta, conta, filtros da pasta, somente leitura
// e sugestões automáticas de exclusão.
export function FolderModal({ open, onClose, accounts, folder, onSave }: FolderModalProps) {
  const t = useT();
  const [path, setPath] = useState("");
  const [accountId, setAccountId] = useState<string>();
  const [names, setNames] = useState<string[]>([]);
  const [extensions, setExtensions] = useState<string[]>([]);
  const [readOnly, setReadOnly] = useState(false);
  const [suggestions, setSuggestions] = useState<string[]>([]);
  const [error, setError] = useState<string>();

  useEffect(() => {
    if (!open) return;
    setPath(folder?.path ?? "");
    setAccountId(folder?.account_id ?? accounts[0]?.id);
    setNames(folder?.filters.names ?? []);
    setExtensions(folder?.filters.extensions ?? []);
    setReadOnly(folder?.read_only ?? false);
    setSuggestions([]);
    setError(undefined);
  }, [open, folder, accounts]);

  const choose = async () => {
    try {
      const picked = await api.pickFolder();
      if (!picked) return;
      setPath(picked);
      setSuggestions(await api.suggestExclusions(picked));
    } catch (e) {
      setError(errorMessage(e));
    }
  };

  const pendingSuggestions = suggestions.filter((s) => !names.includes(s));

  return (
    <Modal open={open} onClose={onClose} title={folder ? t("folderModal.edit") : t("folderModal.add")}>
      <div className="space-y-md">
        <div>
          <p className="mb-xxs text-[14px] text-text-muted">{t("folderModal.localFolder")}</p>
          <div className="flex items-center gap-sm">
            <p className="min-w-0 flex-1 truncate rounded-sm bg-field px-md py-sm text-[14px] text-ink">
              {path || t("folderModal.noneChosen")}
            </p>
            <Button variant="outline" onClick={choose}>
              {t("folderModal.choose")}
            </Button>
          </div>
        </div>

        <div>
          <p className="mb-xxs text-[14px] text-text-muted">{t("folderModal.account")}</p>
          <Select
            options={accounts.map((a) => ({ value: a.id, label: a.email }))}
            value={accountId}
            onValueChange={setAccountId}
            placeholder={t("folderModal.accountPlaceholder")}
          />
        </div>

        <div>
          <p className="mb-xxs text-[14px] text-text-muted">{t("folderModal.excludeNames")}</p>
          <TagInput value={names} onChange={setNames} placeholder="node_modules, .git…" />
          {pendingSuggestions.length > 0 && (
            <div className="mt-xs flex flex-wrap items-center gap-xs">
              <span className="text-[12px] text-text-faint">{t("folderModal.suggestions")}</span>
              {pendingSuggestions.map((s) => (
                <button
                  key={s}
                  type="button"
                  onClick={() => setNames([...names, s])}
                  className="rounded-full bg-canvas-soft px-sm py-xxs text-[12px] text-ink hover:opacity-80"
                >
                  + {s}
                </button>
              ))}
            </div>
          )}
        </div>

        <div>
          <p className="mb-xxs text-[14px] text-text-muted">{t("folderModal.excludeExt")}</p>
          <TagInput value={extensions} onChange={setExtensions} placeholder="log, tmp…" />
        </div>

        <div className="flex items-center justify-between">
          <span className="text-[14px] text-text-muted">{t("common.readOnly")}</span>
          <Switch checked={readOnly} onCheckedChange={setReadOnly} label={t("common.readOnly")} />
        </div>

        {error && <p className="text-[14px] text-ink">{error}</p>}

        <Button
          className="w-full"
          disabled={!path || !accountId}
          onClick={() => {
            if (!path || !accountId) return;
            onSave({
              id: folder?.id ?? crypto.randomUUID(),
              path,
              account_id: accountId,
              mode: "mirror",
              read_only: readOnly,
              filters: { names, extensions },
            });
            onClose();
          }}
        >
          {t("common.save")}
        </Button>
      </div>
    </Modal>
  );
}
