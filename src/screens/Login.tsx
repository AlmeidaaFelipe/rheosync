import { useState } from "react";
import { Feather, Filter, HardDrive, type LucideIcon } from "lucide-react";
import { ProviderSelect } from "../components/ProviderSelect";
import { Button } from "../components/ui/Button";
import { api } from "../lib/api";
import logo from "../assets/logo.png";
import { useT, type MessageKey } from "../i18n";

const HIGHLIGHTS: { key: MessageKey; icon: LucideIcon }[] = [
  { key: "login.highlight1", icon: Filter },
  { key: "login.highlight2", icon: HardDrive },
  { key: "login.highlight3", icon: Feather },
];

interface LoginProps {
  onContinue: (provider: string) => void;
  busy?: boolean;
  error?: string;
}

// Tela isolada, primeiro contato (SDD 7.1).
export function Login({ onContinue, busy, error }: LoginProps) {
  const t = useT();
  const [provider, setProvider] = useState<string>();

  return (
    <div className="flex flex-1 flex-col px-lg pb-xl">
      <div className="flex flex-1 items-center justify-center">
        <div className="w-full max-w-[384px]">
          <img src={logo} alt="" className="mb-md size-14" />
          <h1 className="text-[32px] font-medium leading-[1.13] text-ink">
            {t("login.title")}
          </h1>
          <p className="mt-xs text-[14px] font-light leading-[1.38] text-text-muted">
            {t("login.subtitle")}
          </p>

          <div className="mt-lg">
            <ProviderSelect value={provider} onValueChange={setProvider} />
          </div>

          <Button
            className="mt-sm w-full"
            disabled={!provider || busy}
            onClick={() => provider && onContinue(provider)}
          >
            {busy ? t("login.waiting") : t("common.continue")}
          </Button>
          {busy && (
            <Button variant="outline" className="mt-xs w-full" onClick={() => void api.cancelLogin()}>
              {t("common.cancel")}
            </Button>
          )}
          {error && (
            <p role="alert" className="mt-sm text-[14px] text-ink">
              {error}
            </p>
          )}
        </div>
      </div>

      <ul className="mx-auto grid w-full max-w-[720px] grid-cols-1 gap-md sm:grid-cols-3">
        {HIGHLIGHTS.map(({ key, icon: Icon }) => (
          <li key={key} className="flex flex-col items-center gap-xs text-center text-[14px] leading-[1.43] text-text-muted">
            <Icon aria-hidden className="size-5 text-ink" />
            <span>{t(key)}</span>
          </li>
        ))}
      </ul>
    </div>
  );
}
