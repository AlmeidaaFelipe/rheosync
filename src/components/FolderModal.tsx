import { useEffect, useState } from "react";
import { Modal } from "./Modal";
import { Button } from "./ui/Button";
import { Select } from "./ui/Select";
import { Switch } from "./ui/Switch";
import { TagInput } from "./ui/TagInput";
import { TextInput } from "./ui/TextInput";
import {
  api,
  errorMessage,
  remoteSubpath,
  type Account,
  type ConflictPolicy,
  type Folder,
  type Preview,
} from "../lib/api";
import { useT } from "../i18n";

interface FolderModalProps {
  open: boolean;
  onClose: () => void;
  accounts: Account[];
  /** Pasta em edição; ausente = adicionar. */
  folder?: Folder;
  onSave: (folder: Folder) => void;
}

const POLICIES: ConflictPolicy[] = ["keep_both", "newer", "older", "larger", "smaller", "local", "remote"];

// SDD 7.4 — diálogo nativo de pasta, conta, filtros da pasta, somente leitura,
// sugestões de exclusão, conflitos, subpastas, criptografia e pré-visualização.
export function FolderModal({ open, onClose, accounts, folder, onSave }: FolderModalProps) {
  const t = useT();
  const [id, setId] = useState("");
  const [path, setPath] = useState("");
  const [accountId, setAccountId] = useState<string>();
  const [names, setNames] = useState<string[]>([]);
  const [extensions, setExtensions] = useState<string[]>([]);
  const [readOnly, setReadOnly] = useState(false);
  const [conflict, setConflict] = useState<ConflictPolicy>("keep_both");
  const [excluded, setExcluded] = useState<string[]>([]);
  const [subfolders, setSubfolders] = useState<string[]>();
  const [encrypt, setEncrypt] = useState(false);
  const [password, setPassword] = useState("");
  const [repeat, setRepeat] = useState("");
  const [preview, setPreview] = useState<Preview>();
  const [busy, setBusy] = useState(false);
  const [suggestions, setSuggestions] = useState<string[]>([]);
  const [error, setError] = useState<string>();

  useEffect(() => {
    if (!open) return;
    setId(folder?.id ?? crypto.randomUUID());
    setPath(folder?.path ?? "");
    setAccountId(folder?.account_id ?? accounts[0]?.id);
    setNames(folder?.filters.names ?? []);
    setExtensions(folder?.filters.extensions ?? []);
    setReadOnly(folder?.read_only ?? false);
    setConflict(folder?.conflict ?? "keep_both");
    setExcluded(folder?.excluded ?? []);
    setSubfolders(undefined);
    setEncrypt(folder?.encrypted ?? false);
    setPassword("");
    setRepeat("");
    setPreview(undefined);
    setBusy(false);
    setSuggestions([]);
    setError(undefined);
    // `accounts` fora de propósito: recarregar o estado não apaga o formulário.
    // eslint-disable-next-line react-hooks/exhaustive-deps
  }, [open, folder]);

  const encryptedFixed = Boolean(folder?.encrypted);
  const draft = (): Folder => ({
    // Mantém os campos que este formulário não edita (offline, caminho no Drive…).
    ...folder,
    id,
    path,
    account_id: accountId!,
    mode: "mirror",
    read_only: readOnly,
    filters: { names, extensions },
    conflict,
    excluded,
    encrypted: encrypt,
  });

  // Mudou o destino: subpastas e prévia deixam de valer.
  const retarget = () => {
    setSubfolders(undefined);
    setPreview(undefined);
  };

  const attempt = async (work: () => Promise<void>) => {
    setBusy(true);
    setError(undefined);
    try {
      await work();
    } catch (e) {
      setError(errorMessage(e));
    } finally {
      setBusy(false);
    }
  };

  const choose = () =>
    attempt(async () => {
      const picked = await api.pickFolder();
      if (!picked) return;
      setPath(picked);
      retarget();
      setSuggestions(await api.suggestExclusions(picked));
    });

  const save = () =>
    attempt(async () => {
      if (encrypt && !encryptedFixed) {
        if (password !== repeat) throw t("folderModal.passwordMismatch");
        await api.setFolderPassword(draft(), password);
      }
      onSave(draft());
      onClose();
    });

  const pendingSuggestions = suggestions.filter((s) => !names.includes(s));
  const ready = Boolean(path && accountId);
  const label = "mb-xxs text-[14px] text-text-muted";

  return (
    <Modal open={open} onClose={onClose} size="lg" title={folder ? t("folderModal.edit") : t("folderModal.add")}>
      <div className="grid gap-x-lg gap-y-md sm:grid-cols-2">
        <div className="space-y-md">
          <div>
            <p className={label}>{t("folderModal.localFolder")}</p>
            <div className="flex items-center gap-sm">
              <p className="min-w-0 flex-1 truncate rounded-sm bg-field px-md py-sm text-[14px] text-ink">
                {path || t("folderModal.noneChosen")}
              </p>
              <Button variant="outline" onClick={choose} disabled={encryptedFixed || folder?.offline}>
                {t("folderModal.choose")}
              </Button>
            </div>
        </div>

        <div>
          <p className={label}>{t("folderModal.account")}</p>
          <Select
            options={accounts.map((a) => ({ value: a.id, label: a.email }))}
            value={accountId}
            onValueChange={(v) => {
              setAccountId(v);
              retarget();
            }}
            disabled={encryptedFixed || folder?.offline}
            placeholder={t("folderModal.accountPlaceholder")}
          />
        </div>

        <div>
          <p className={label}>{t("folderModal.excludeNames")}</p>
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
          <p className={label}>{t("folderModal.excludeExt")}</p>
          <TagInput value={extensions} onChange={setExtensions} placeholder="log, tmp…" />
        </div>

        </div>

        <div className="space-y-md">
          {!encrypt && !folder?.only_files?.length && (
            <div>
              <p className={label}>{t("folderModal.subfolders")}</p>
              {subfolders === undefined ? (
                <Button
                  variant="outline"
                  disabled={!ready || busy}
                  onClick={() =>
                    attempt(async () => setSubfolders(await api.remoteDirs(accountId!, remoteSubpath(draft()))))
                  }
                >
                  {t("folderModal.loadSubfolders")}
                </Button>
              ) : subfolders.length === 0 ? (
                <p className="text-[12px] text-text-faint">{t("folderModal.noSubfolders")}</p>
              ) : (
                <div className="max-h-[140px] space-y-xxs overflow-y-auto rounded-sm bg-field px-md py-xs">
                  {subfolders.map((name) => (
                    <label key={name} className="flex items-center gap-xs text-[14px] text-ink">
                      <input
                        type="checkbox"
                        className="accent-accent"
                        checked={!excluded.includes(name)}
                        onChange={(e) => {
                          setPreview(undefined);
                          setExcluded(e.target.checked ? excluded.filter((x) => x !== name) : [...excluded, name]);
                        }}
                      />
                      {name}
                    </label>
                  ))}
                </div>
              )}
            </div>
          )}

          <div className="flex items-center justify-between">
            <span className="text-[14px] text-text-muted">{t("common.readOnly")}</span>
            <Switch checked={readOnly} onCheckedChange={setReadOnly} label={t("common.readOnly")} />
        </div>

        {!readOnly && (
          <div>
            <p className={label}>{t("folderModal.conflict")}</p>
            <Select
              options={POLICIES.map((p) => ({ value: p, label: t(`conflict.${p}`) }))}
              value={conflict}
              onValueChange={(v) => setConflict(v as ConflictPolicy)}
            />
            <p className="mt-xxs text-[12px] text-text-faint">{t("folderModal.conflictHint")}</p>
          </div>
        )}

        {!folder && (
          <div className="flex items-center justify-between">
            <span className="text-[14px] text-text-muted">{t("folderModal.encrypt")}</span>
            <Switch
              checked={encrypt}
              onCheckedChange={(on) => {
                setEncrypt(on);
                setExcluded([]);
                retarget();
              }}
              label={t("folderModal.encrypt")}
            />
          </div>
        )}
        {!folder && encrypt && (
          <div className="space-y-xs">
            <p className="rounded-sm bg-field p-md text-[14px] text-ink">{t("folderModal.encryptWarning")}</p>
            <TextInput
              type="password"
              autoComplete="new-password"
              aria-label={t("folderModal.password")}
              placeholder={t("folderModal.password")}
              value={password}
              onChange={(e) => setPassword(e.target.value)}
            />
            <TextInput
              type="password"
              autoComplete="new-password"
              aria-label={t("folderModal.passwordRepeat")}
              placeholder={t("folderModal.passwordRepeat")}
              value={repeat}
              onChange={(e) => setRepeat(e.target.value)}
            />
          </div>
        )}

        {!folder && !encrypt && (
          <div>
            <Button
              variant="outline"
              disabled={!ready || busy}
              onClick={() => attempt(async () => setPreview(await api.previewSync(draft())))}
            >
              {t("folderModal.preview")}
            </Button>
            {preview && (
              <p role="status" className="mt-xs text-[14px] text-ink">
                {t("folderModal.previewResult", { ...preview })}
              </p>
            )}
          </div>
        )}

        </div>

        {error && (
          <p role="alert" className="text-[14px] text-danger sm:col-span-2">
            {error}
          </p>
        )}

        <Button className="w-full sm:col-span-2" disabled={!ready || busy || (encrypt && !encryptedFixed && password.length < 8)} onClick={save}>
          {busy ? t("common.loading") : t("common.save")}
        </Button>
      </div>
    </Modal>
  );
}
