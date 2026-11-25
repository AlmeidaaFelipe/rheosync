import { useEffect, useState } from "react";
import { SettingRow } from "../SettingRow";
import { Switch } from "../../../components/ui/Switch";
import { SegmentedControl } from "../../../components/ui/SegmentedControl";
import { TextInput } from "../../../components/ui/TextInput";
import { CommitNumber } from "../../../components/ui/CommitNumber";
import type { BandwidthWindow, ProxyMode, Settings } from "../../../lib/api";
import { useT } from "../../../i18n";

const IS_WINDOWS = navigator.userAgent.includes("Windows");
// Mesma regra do backend: http(s)://host:porta, sem credenciais.
const PROXY_URL = /^https?:\/\/[^\s@/]+:\d{1,5}\/?$/;

// Salvar remonta as unidades: só ao sair do campo ou no Enter.
function CommitTime({ value, other, onCommit }: { value: string; other: string; onCommit: (v: string) => void }) {
  const [draft, setDraft] = useState(value);
  useEffect(() => setDraft(value), [value]);
  const commit = () => {
    if (!draft || draft === other) return setDraft(value);
    if (draft !== value) onCommit(draft);
  };
  return (
    <TextInput
      type="time"
      className="mt-xxs"
      value={draft}
      onChange={(e) => setDraft(e.target.value)}
      onBlur={commit}
      onKeyDown={(e) => e.key === "Enter" && e.currentTarget.blur()}
    />
  );
}

interface Props {
  settings: Settings;
  onPatch: (changes: Partial<Settings>) => void;
}

// Banda por horário, regras de rede/energia, proxy e menu do Explorer.
export function NetworkSettings({ settings, onPatch }: Props) {
  const t = useT();
  const window_ = settings.bandwidth_schedule;
  const patchWindow = (changes: Partial<BandwidthWindow>) =>
    window_ && onPatch({ bandwidth_schedule: { ...window_, ...changes } });

  // "Manual" só é salvo quando há um endereço válido.
  const [mode, setMode] = useState<ProxyMode>(settings.proxy.mode);
  const [url, setUrl] = useState(settings.proxy.url);
  const [invalid, setInvalid] = useState(false);
  useEffect(() => {
    setMode(settings.proxy.mode);
    setUrl(settings.proxy.url);
  }, [settings.proxy.mode, settings.proxy.url]);

  const chooseMode = (next: ProxyMode) => {
    setMode(next);
    setInvalid(false);
    if (next !== "manual" || PROXY_URL.test(url)) onPatch({ proxy: { mode: next, url } });
  };
  const commitUrl = () => {
    const value = url.trim();
    if (!PROXY_URL.test(value)) return setInvalid(value !== "");
    setInvalid(false);
    if (value !== settings.proxy.url || settings.proxy.mode !== "manual") {
      onPatch({ proxy: { mode: "manual", url: value } });
    }
  };

  return (
    <div className="divide-y divide-hairline-soft border-t border-hairline-soft">
      <SettingRow title={t("advanced.window")} description={t("advanced.window.desc")}>
        <Switch
          label={t("advanced.window")}
          checked={window_ !== null}
          onCheckedChange={(on) =>
            onPatch({
              bandwidth_schedule: on ? { from: "08:00", to: "18:00", upload_kbps: 1024, download_kbps: 1024 } : null,
            })
          }
        />
      </SettingRow>
      {window_ && (
        <div className="grid grid-cols-2 gap-md py-sm">
          {(["from", "to"] as const).map((key) => (
            <label key={key}>
              <span className="text-[14px] text-text-muted">{t(`advanced.window.${key}`)}</span>
              <CommitTime
                value={window_[key]}
                other={window_[key === "from" ? "to" : "from"]}
                onCommit={(time) => patchWindow({ [key]: time })}
              />
            </label>
          ))}
          {(["upload", "download"] as const).map((key) => (
            <label key={key}>
              <span className="text-[14px] text-text-muted">{t(`advanced.${key}`)}</span>
              <CommitNumber
                className="mt-xxs"
                min={0}
                value={window_[`${key}_kbps`]}
                onCommit={(n) => patchWindow({ [`${key}_kbps`]: n })}
              />
            </label>
          ))}
        </div>
      )}

      <SettingRow title={t("advanced.metered")} description={t("advanced.metered.desc")}>
        <Switch
          label={t("advanced.metered")}
          checked={settings.pause_on_metered}
          onCheckedChange={(pause_on_metered) => onPatch({ pause_on_metered })}
        />
      </SettingRow>

      <SettingRow title={t("advanced.battery")} description={t("advanced.battery.desc")}>
        <div className="flex items-center gap-sm">
          {settings.pause_on_battery_below !== null && (
            <CommitNumber
              label={t("advanced.battery.level")}
              className="w-[70px]"
              min={1}
              max={95}
              value={settings.pause_on_battery_below}
              onCommit={(pause_on_battery_below) => onPatch({ pause_on_battery_below })}
            />
          )}
          <Switch
            label={t("advanced.battery")}
            checked={settings.pause_on_battery_below !== null}
            onCheckedChange={(on) => onPatch({ pause_on_battery_below: on ? 20 : null })}
          />
        </div>
      </SettingRow>

      <SettingRow title={t("advanced.proxy")} description={t("advanced.proxy.desc")}>
        <SegmentedControl
          options={(["system", "none", "manual"] as const).map((v) => ({ value: v, label: t(`advanced.proxy.${v}`) }))}
          value={mode}
          onChange={(v) => chooseMode(v as ProxyMode)}
        />
      </SettingRow>
      {mode === "manual" && (
        <div className="py-sm">
          <TextInput
            aria-label={t("advanced.proxy.url")}
            aria-invalid={invalid}
            placeholder="http://proxy:8080"
            value={url}
            onChange={(e) => setUrl(e.target.value)}
            onBlur={commitUrl}
            onKeyDown={(e) => e.key === "Enter" && e.currentTarget.blur()}
          />
          {invalid && <p className="mt-xxs text-[12px] text-danger">{t("advanced.proxy.invalid")}</p>}
        </div>
      )}

      {IS_WINDOWS && (
        <SettingRow title={t("advanced.contextMenu")} description={t("advanced.contextMenu.desc")}>
          <Switch
            label={t("advanced.contextMenu")}
            checked={settings.context_menu}
            onCheckedChange={(context_menu) => onPatch({ context_menu })}
          />
        </SettingRow>
      )}
    </div>
  );
}
