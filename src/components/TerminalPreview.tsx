import { useEffect, useState } from "react";
import { Modal } from "./Modal";
import { api, type SyncStatus } from "../lib/api";
import { useT } from "../i18n";

interface TerminalPreviewProps {
  open: boolean;
  onClose: () => void;
}

// SDD 7.3 — preview do estado, no mesmo formato do `rs status`.
export function TerminalPreview({ open, onClose }: TerminalPreviewProps) {
  const t = useT();
  const [status, setStatus] = useState<SyncStatus>();
  const [error, setError] = useState<string>();

  useEffect(() => {
    if (!open) return;
    api.syncStatus().then(setStatus).catch(() => setError(t("terminal.unavailable")));
  }, [open]);

  return (
    <Modal open={open} onClose={onClose} title="rs status">
      <pre className="overflow-x-auto rounded-sm bg-field p-md font-mono text-[12px] leading-[1.5] text-ink">
        {error ??
          (status
            ? [
                ...status.folders.map((f) => `${f.state.padEnd(12)} ${f.folder}`),
                ...status.mounts.map((m) => `${t("terminal.mounted").padEnd(12)} ${m}`),
                status.folders.length + status.mounts.length === 0 ? t("terminal.empty") : "",
              ]
                .filter(Boolean)
                .join("\n")
            : t("terminal.loading"))}
      </pre>
    </Modal>
  );
}
