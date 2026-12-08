import { PageHeader } from "../PageHeader";
import { SettingRow } from "../SettingRow";
import { Switch } from "../../../components/ui/Switch";
import { SegmentedControl } from "../../../components/ui/SegmentedControl";
import { Select } from "../../../components/ui/Select";
import { AccessibilityControls } from "../../../components/AccessibilityControls";
import type { A11y } from "../../../lib/api";
import type { Theme } from "../types";
import { useT, type LanguagePref, type MessageKey } from "../../../i18n";

interface GeneralPageProps {
  theme: Theme;
  onThemeChange: (theme: Theme) => void;
  language: LanguagePref;
  onLanguageChange: (language: LanguagePref) => void;
  autostart: boolean;
  onAutostartChange: (value: boolean) => void;
  closeToTray: boolean;
  a11y: A11y;
  onA11yChange: (value: A11y) => void;
  onCloseToTrayChange: (value: boolean) => void;
}

const THEME_OPTIONS: { value: Theme; label: MessageKey }[] = [
  { value: "dark", label: "theme.dark" },
  { value: "light", label: "theme.light" },
  { value: "system", label: "theme.system" },
];

const LANGUAGE_OPTIONS: { value: LanguagePref; label: MessageKey }[] = [
  { value: "system", label: "language.system" },
  { value: "en", label: "language.en" },
  { value: "pt-BR", label: "language.pt-BR" },
];

export function GeneralPage({
  theme,
  onThemeChange,
  language,
  onLanguageChange,
  autostart,
  onAutostartChange,
  closeToTray,
  onCloseToTrayChange,
  a11y,
  onA11yChange,
}: GeneralPageProps) {
  const t = useT();
  return (
    <div>
      <PageHeader title={t("general.title")} />

      <div className="divide-y divide-hairline-soft">
        <SettingRow title={t("general.autostart")} description={t("general.autostart.desc")}>
          <Switch checked={autostart} onCheckedChange={onAutostartChange} label={t("general.autostart")} />
        </SettingRow>

        <SettingRow title={t("general.closeToTray")} description={t("general.closeToTray.desc")}>
          <Switch checked={closeToTray} onCheckedChange={onCloseToTrayChange} label={t("general.closeToTray")} />
        </SettingRow>

        <SettingRow title={t("general.theme")} description={t("general.theme.desc")}>
          <SegmentedControl
            options={THEME_OPTIONS.map((o) => ({ value: o.value, label: t(o.label) }))}
            value={theme}
            onChange={(value) => onThemeChange(value as Theme)}
          />
        </SettingRow>

        <SettingRow title={t("general.language")} description={t("general.language.desc")}>
          <div className="w-[200px]">
            <Select
              options={LANGUAGE_OPTIONS.map((o) => ({ value: o.value, label: t(o.label) }))}
              value={language}
              onValueChange={(value) => onLanguageChange(value as LanguagePref)}
            />
          </div>
        </SettingRow>
      </div>

      <h2 className="mt-xl text-[16px] font-medium text-ink">{t("general.accessibility.title")}</h2>
      <div className="mt-xs">
        <AccessibilityControls value={a11y} onChange={onA11yChange} layout="page" />
      </div>
    </div>
  );
}
