import { useState } from "react";
import { TerminalPreview } from "./TerminalPreview";
import { getCurrentWindow } from "@tauri-apps/api/window";
import { Minus, TerminalSquare, X } from "lucide-react";
import { cn } from "../lib/cn";
import logo from "../assets/logo.png";
import { useT } from "../i18n";

// Barra superior própria (SDD 7.3) — janela sem chrome do SO. Minimizar e
// fechar têm o mesmo comportamento: escondem a janela, o app continua
// rodando na bandeja. Só "Sair" no menu da bandeja encerra o processo.
export function TitleBar() {
  const t = useT();
  const [terminalOpen, setTerminalOpen] = useState(false);
  const hideWindow = async () => {
    await getCurrentWindow().hide();
  };

  return (
    <header className="titlebar-drag flex h-11 shrink-0 items-center justify-between border-b border-hairline-soft bg-sidebar px-sm">
      <span className="flex items-center gap-xs text-[14px] font-medium text-ink">
        <img src={logo} alt="" className="size-5" />
        Rheosync
      </span>

      <div className="titlebar-no-drag flex items-center gap-xxs">
        <TitleBarIcon label={t("titlebar.terminal")} onClick={() => setTerminalOpen(true)}>
          <TerminalSquare className="size-4" />
        </TitleBarIcon>
        <TitleBarIcon label={t("titlebar.minimize")} onClick={hideWindow}>
          <Minus className="size-4" />
        </TitleBarIcon>
        <TitleBarIcon label={t("titlebar.close")} onClick={hideWindow}>
          <X className="size-4" />
        </TitleBarIcon>
      </div>
      <TerminalPreview open={terminalOpen} onClose={() => setTerminalOpen(false)} />
    </header>
  );
}

function TitleBarIcon({
  label,
  onClick,
  children,
}: {
  label: string;
  onClick: () => void;
  children: React.ReactNode;
}) {
  return (
    <button
      type="button"
      aria-label={label}
      onClick={onClick}
      className={cn(
        "flex size-8 items-center justify-center rounded-sm text-text-muted hover:bg-canvas-soft hover:text-ink",
      )}
    >
      {children}
    </button>
  );
}
