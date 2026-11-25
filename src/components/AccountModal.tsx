import { useState } from "react";
import { Modal } from "./Modal";
import { ProviderSelect } from "./ProviderSelect";
import { Button } from "./ui/Button";
import { api, errorMessage } from "../lib/api";
import { useT } from "../i18n";

interface AccountModalProps {
  open: boolean;
  onClose: () => void;
  onAdded: () => void;
}

// SDD 7.4 — select de provedor + OAuth (abre o navegador via rclone).
export function AccountModal({ open, onClose, onAdded }: AccountModalProps) {
  const t = useT();
  const [provider, setProvider] = useState<string>();
  const [busy, setBusy] = useState(false);
  const [error, setError] = useState<string>();

  const submit = async () => {
    if (!provider) return;
    setBusy(true);
    setError(undefined);
    try {
      await api.addAccount(provider);
      setProvider(undefined);
      onAdded();
      onClose();
    } catch (e) {
      setError(errorMessage(e));
    } finally {
      setBusy(false);
    }
  };

  return (
    <Modal open={open} onClose={busy ? () => {} : onClose} title={t("accountModal.title")}>
      <ProviderSelect value={provider} onValueChange={setProvider} />
      {busy && (
        <p className="mt-sm text-[14px] text-text-muted">
          {t("accountModal.waitingHint")}
        </p>
      )}
      {error && <p className="mt-sm text-[14px] text-ink">{error}</p>}
      <Button className="mt-md w-full" disabled={!provider || busy} onClick={submit}>
        {busy ? t("accountModal.waiting") : t("common.continue")}
      </Button>
      {busy && (
        <Button variant="outline" className="mt-xs w-full" onClick={() => void api.cancelLogin()}>
          {t("common.cancel")}
        </Button>
      )}
    </Modal>
  );
}
