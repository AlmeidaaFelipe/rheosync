import { useState } from "react";
import { openUrl } from "@tauri-apps/plugin-opener";
import { Button } from "../../../components/ui/Button";
import logo from "../../../assets/logo.png";
import { api, errorMessage } from "../../../lib/api";
import { useT } from "../../../i18n";
import { cn } from "../../../lib/cn";

const APP_VERSION = "1.0.0";
const REPO_URL = "https://github.com/AlmeidaaFelipe/rheosync";
const CHANGELOG_URL = "https://github.com/AlmeidaaFelipe/rheosync/blob/main/CHANGELOG.md";

// SDD 7.3 / 6.12 — versão, criador, licença, verificar atualização (plugin
// oficial do Tauri) e link pro changelog.
export function AboutPage() {
  const t = useT();
  const [message, setMessage] = useState<{ kind: "success" | "error" | "info"; text: string }>();
  const [available, setAvailable] = useState<string | null>(null);
  const [busy, setBusy] = useState(false);

  const check = async () => {
    setBusy(true);
    try {
      const version = await api.checkUpdate();
      setAvailable(version);
      setMessage(
        version
          ? { kind: "info", text: t("about.available", { version }) }
          : { kind: "success", text: t("about.upToDate") },
      );
    } catch (e) {
      setMessage({ kind: "error", text: t("about.checkFailed", { error: errorMessage(e) }) });
    } finally {
      setBusy(false);
    }
  };

  const install = async () => {
    setBusy(true);
    try {
      await api.installUpdate();
      setMessage({ kind: "success", text: t("about.installed") });
      setAvailable(null);
    } catch (e) {
      setMessage({ kind: "error", text: t("about.installFailed", { error: errorMessage(e) }) });
    } finally {
      setBusy(false);
    }
  };

  return (
    <div>
      <div className="flex items-center gap-md">
        <img src={logo} alt="" className="size-16" />
        <div>
          <h1 className="text-[24px] font-medium leading-[1.25] text-ink">Rheosync</h1>
          <p className="text-[14px] text-text-muted">{t("about.version", { version: APP_VERSION })}</p>
        </div>
      </div>

      <p className="mt-lg text-[14px] leading-[1.38] text-text-muted">
        {t("about.description")}
      </p>

      <dl className="mt-lg grid grid-cols-[auto_1fr] gap-x-md gap-y-xs text-[14px]">
        <dt className="text-text-muted">{t("about.creator")}</dt>
        <dd className="text-ink">Felipe Almeida</dd>
        <dt className="text-text-muted">{t("about.repo")}</dt>
        <dd>
          <button
            type="button"
            onClick={() => openUrl(REPO_URL).catch(() => {})}
            className="text-ink underline hover:text-text-muted"
          >
            github.com/AlmeidaaFelipe/rheosync
          </button>
        </dd>
        <dt className="text-text-muted">{t("about.license")}</dt>
        <dd className="text-ink">MIT</dd>
      </dl>

      <section className="mt-xl border-t border-hairline-soft pt-lg">
        <h2 className="text-[16px] font-medium text-ink">{t("about.updates")}</h2>
        <p className="mt-xxs text-[14px] text-text-muted">{t("about.updates.desc")}</p>
        <div className="mt-sm flex items-center gap-sm">
          <Button variant="outline" disabled={busy} onClick={available ? install : check}>
            {available ? t("about.install") : t("about.check")}
          </Button>
          <button
            type="button"
            onClick={() => openUrl(CHANGELOG_URL).catch(() => {})}
            className="text-[14px] font-medium text-text-muted hover:text-ink"
          >
            {t("about.changelog")}
          </button>
        </div>
        {message && (
          <p
            role={message.kind === "error" ? "alert" : "status"}
            className={cn(
              "mt-sm text-[14px]",
              message.kind === "error" && "text-danger",
              message.kind === "success" && "text-success",
              message.kind === "info" && "text-ink",
            )}
          >
            {message.text}
          </p>
        )}
      </section>
    </div>
  );
}
