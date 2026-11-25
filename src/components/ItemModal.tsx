import { useEffect, useState } from "react";
import { Modal } from "./Modal";
import { Button } from "./ui/Button";
import { TextInput } from "./ui/TextInput";
import { api, errorMessage, type DriveTarget } from "../lib/api";
import { useT } from "../i18n";

interface ItemModalProps {
  target: DriveTarget | null;
  onClose: () => void;
  /** Chamado quando o backend alterou o estado (item offline). */
  onChanged?: () => void;
}

// Ações sobre um item do Drive. Nada acontece sem um clique aqui: o pedido
// pode ter vindo de fora (menu do Explorer).
export function ItemModal({ target, onClose, onChanged }: ItemModalProps) {
  const t = useT();
  const [confirming, setConfirming] = useState(false);
  const [busy, setBusy] = useState(false);
  const [link, setLink] = useState<string>();
  const [copied, setCopied] = useState(false);
  const [offlinePath, setOfflinePath] = useState<string>();
  const [error, setError] = useState<string>();

  useEffect(() => {
    setConfirming(target?.action === "link");
    setBusy(false);
    setLink(undefined);
    setCopied(false);
    setOfflinePath(undefined);
    setError(undefined);
  }, [target]);

  const run = async (work: () => Promise<void>) => {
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

  if (!target) return null;
  const { account_id, path } = target;

  return (
    <Modal open onClose={onClose} title={t("item.title")}>
      <div className="space-y-md">
        <p className="break-all text-[14px] text-ink">{path || "/"}</p>

        {target.encrypted ? (
          <p className="text-[14px] text-text-muted">{t("item.encrypted")}</p>
        ) : (
          <>
            <div>
              <Button
                className="w-full"
                variant={target.action === "open" ? "primary" : "outline"}
                disabled={busy}
                onClick={() => run(() => api.openInDrive(account_id, path))}
              >
                {t("item.open")}
              </Button>
              <p className="mt-xxs text-[12px] text-text-faint">{t("item.openHint")}</p>
            </div>

            {path &&
              (link ? (
                <div className="flex items-center gap-sm">
                  <TextInput readOnly aria-label={t("item.publicLink")} value={link} onFocus={(e) => e.target.select()} />
                  <Button
                    variant="outline"
                    onClick={() =>
                      run(async () => {
                        await navigator.clipboard.writeText(link);
                        setCopied(true);
                      })
                    }
                  >
                    {copied ? t("item.copied") : t("item.copy")}
                  </Button>
                </div>
              ) : confirming ? (
                <div className="rounded-sm bg-field p-md">
                  <p className="text-[14px] text-ink">{t("item.publicWarning")}</p>
                  <div className="mt-sm flex justify-end gap-sm">
                    <Button variant="outline" onClick={() => setConfirming(false)}>
                      {t("common.cancel")}
                    </Button>
                    <Button disabled={busy} onClick={() => run(async () => setLink(await api.shareLink(account_id, path)))}>
                      {busy ? t("common.loading") : t("item.confirmPublic")}
                    </Button>
                  </div>
                </div>
              ) : (
                <Button className="w-full" variant="outline" onClick={() => setConfirming(true)}>
                  {t("item.publicLink")}
                </Button>
              ))}

            {target.from_mount && path && (
              <div>
                <Button
                  className="w-full"
                  variant={target.action === "offline" ? "primary" : "outline"}
                  disabled={busy || offlinePath !== undefined}
                  onClick={() =>
                    run(async () => {
                      const folder = await api.makeOffline(account_id, path, target.is_dir);
                      setOfflinePath(folder.path);
                      onChanged?.();
                    })
                  }
                >
                  {t("item.offline")}
                </Button>
                <p className="mt-xxs break-all text-[12px] text-text-faint">
                  {offlinePath ? t("item.offlineDone", { path: offlinePath }) : t("item.offlineHint")}
                </p>
              </div>
            )}
          </>
        )}

        {error && (
          <p role="alert" className="text-[14px] text-danger">
            {error}
          </p>
        )}
      </div>
    </Modal>
  );
}
