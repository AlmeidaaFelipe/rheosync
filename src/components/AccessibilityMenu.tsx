import * as Dialog from "@radix-ui/react-dialog";
import { X } from "lucide-react";
import { useState } from "react";
import { AccessibilityControls } from "./AccessibilityControls";
import { AccessibilityIcon } from "./AccessibilityIcon";
import type { A11y } from "../lib/api";
import { cn } from "../lib/cn";
import { useT } from "../i18n";

interface Props {
  value: A11y;
  onChange: (value: A11y) => void;
}

// Botão do ícone universal de acessibilidade + painel ancorado sob a barra superior.
// Dialog do Radix: foco preso, Esc fecha e devolve o foco ao botão.
export function AccessibilityMenu({ value, onChange }: Props) {
  const t = useT();
  const [open, setOpen] = useState(false);
  return (
    <Dialog.Root open={open} onOpenChange={setOpen}>
      <Dialog.Trigger
        aria-label={t("titlebar.accessibility")}
        className={cn(
          "flex size-8 items-center justify-center rounded-sm hover:bg-canvas-soft hover:text-ink",
          open || !value.auto ? "bg-canvas-soft text-accent" : "text-text-muted",
        )}
      >
        <AccessibilityIcon className="size-5" />
      </Dialog.Trigger>
      <Dialog.Portal>
        <Dialog.Overlay className="fixed inset-0 z-40" />
        <Dialog.Content
          aria-describedby={undefined}
          className="fixed right-sm top-12 z-50 max-h-[calc(100vh-64px)] w-[min(340px,92vw)] overflow-y-auto rounded-md border border-hairline bg-flyout p-md shadow-flyout"
        >
          <div className="flex items-center justify-between">
            <Dialog.Title className="text-[16px] font-medium text-ink">{t("a11y.title")}</Dialog.Title>
            <Dialog.Close
              aria-label={t("common.close")}
              className="flex size-8 items-center justify-center rounded-sm text-text-muted hover:bg-canvas-soft hover:text-ink"
            >
              <X className="size-4" />
            </Dialog.Close>
          </div>
          <AccessibilityControls value={value} onChange={onChange} layout="menu" />
        </Dialog.Content>
      </Dialog.Portal>
    </Dialog.Root>
  );
}
