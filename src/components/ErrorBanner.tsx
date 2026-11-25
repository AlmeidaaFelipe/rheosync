import { X } from "lucide-react";
import { useT } from "../i18n";

export function ErrorBanner({ message, onClose }: { message: string; onClose: () => void }) {
  const t = useT();
  return (
    <div role="alert" className="flex items-center gap-sm bg-field px-md py-xs text-[14px] text-danger">
      <p className="min-w-0 flex-1">{message}</p>
      <button type="button" aria-label={t("common.close")} onClick={onClose} className="text-text-muted hover:text-ink">
        <X className="size-4" />
      </button>
    </div>
  );
}
