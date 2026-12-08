import type { ReactNode } from "react";
import * as Dialog from "@radix-ui/react-dialog";
import { X } from "lucide-react";
import { useT } from "../i18n";

interface ModalProps {
  open: boolean;
  onClose: () => void;
  title: string;
  children: ReactNode;
  /** `lg`: duas colunas, para formulários longos. */
  size?: "md" | "lg";
}

// Modal próprio (SDD 4.1 — nunca alert/confirm/prompt nativos).
export function Modal({ open, onClose, title, children, size = "md" }: ModalProps) {
  const t = useT();
  return (
    <Dialog.Root open={open} onOpenChange={(next) => !next && onClose()}>
      <Dialog.Portal>
        <Dialog.Overlay className="fixed inset-0 z-40 bg-backdrop" />
        <Dialog.Content
          aria-describedby={undefined}
          className={`fixed left-1/2 top-1/2 z-50 max-h-[94vh] ${size === "lg" ? "w-[min(880px,94vw)]" : "w-[min(480px,92vw)]"} -translate-x-1/2 -translate-y-1/2 overflow-y-auto rounded-md border border-hairline bg-dialog p-lg shadow-flyout`}
        >
          <div className="mb-md flex items-center justify-between">
            <Dialog.Title className="text-[20px] font-medium text-ink">{title}</Dialog.Title>
            <Dialog.Close
              aria-label={t("common.close")}
              className="flex size-8 items-center justify-center rounded-sm text-text-muted hover:bg-canvas-soft hover:text-ink"
            >
              <X className="size-4" />
            </Dialog.Close>
          </div>
          {children}
        </Dialog.Content>
      </Dialog.Portal>
    </Dialog.Root>
  );
}
