import { useState } from "react";
import { ProviderSelect } from "../components/ProviderSelect";
import { Button } from "../components/ui/Button";
import { api } from "../lib/api";
import logo from "../assets/logo.png";
import { useT, type MessageKey } from "../i18n";

const HIGHLIGHTS: MessageKey[] = ["login.highlight1", "login.highlight2", "login.highlight3"];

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
    <div className="flex flex-1 items-center justify-center px-lg">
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
        {error && <p className="mt-sm text-[14px] text-ink">{error}</p>}

        <ul className="mt-xl space-y-xs">
          {HIGHLIGHTS.map((highlight) => (
            <li key={highlight} className="text-[14px] leading-[1.43] text-text-muted">
              {t(highlight)}
            </li>
          ))}
        </ul>
      </div>
    </div>
  );
}
