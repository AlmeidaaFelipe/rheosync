import { useState } from "react";
import { AccessibilityMenu } from "./AccessibilityMenu";
import { TerminalPreview } from "./TerminalPreview";
import { getCurrentWindow } from "@tauri-apps/api/window";
import { Languages, Minus, TerminalSquare, X } from "lucide-react";
import { cn } from "../lib/cn";
import logo from "../assets/logo.png";
import type { A11y } from "../lib/api";
import { resolveLang, useT, type Lang, type LanguagePref } from "../i18n";

interface TitleBarProps {
  language?: LanguagePref;
  onLanguageChange: (language: Lang) => void;
  a11y: A11y;
  onA11yChange: (value: A11y) => void;
}

// Barra superior própria (SDD 7.3) — janela sem chrome do SO. Minimizar vai
// para a barra de tarefas; fechar segue a regra do backend (`close_to_tray`).
export function TitleBar({ language, onLanguageChange, a11y, onA11yChange }: TitleBarProps) {
  const t = useT();
  const [terminalOpen, setTerminalOpen] = useState(false);
  const lang = resolveLang(language);

  return (
    <header className="titlebar-drag flex h-11 shrink-0 items-center justify-between border-b border-hairline-soft bg-sidebar px-sm">
      <span className="flex items-center gap-xs text-[14px] font-medium text-ink">
        <img src={logo} alt="" className="size-5" />
        Rheosync
      </span>

      <div className="titlebar-no-drag flex items-center gap-xxs">
        <AccessibilityMenu value={a11y} onChange={onA11yChange} />
        <button
          type="button"
          aria-label={`${t("titlebar.language")}: ${lang}`}
          onClick={() => onLanguageChange(lang === "en" ? "pt-BR" : "en")}
          className="flex h-8 items-center gap-xxs rounded-sm px-xs text-[12px] font-medium text-text-muted hover:bg-canvas-soft hover:text-ink"
        >
          <Languages className="size-4" />
          {lang === "en" ? "EN" : "PT"}
        </button>
        <TitleBarIcon label={t("titlebar.terminal")} onClick={() => setTerminalOpen(true)}>
          <TerminalSquare className="size-4" />
        </TitleBarIcon>
        <TitleBarIcon label={t("titlebar.minimize")} onClick={() => void getCurrentWindow().minimize()}>
          <Minus className="size-4" />
        </TitleBarIcon>
        <TitleBarIcon label={t("titlebar.close")} onClick={() => void getCurrentWindow().close()}>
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
