import { PageHeader } from "../PageHeader";
import { SettingRow } from "../SettingRow";
import { Switch } from "../../../components/ui/Switch";
import { Select } from "../../../components/ui/Select";
import { TextInput } from "../../../components/ui/TextInput";
import { useT } from "../../../i18n";

interface SchedulePageProps {
  enabled: boolean;
  onEnabledChange: (value: boolean) => void;
  interval: string;
  onIntervalChange: (value: string) => void;
  time: string;
  onTimeChange: (value: string) => void;
  nextSync: string | null;
  syncOnOpen: boolean;
  onSyncOnOpenChange: (value: boolean) => void;
}

// SDD 6.8 — desligado por padrão. Ativar aqui desliga o watcher em tempo
// real por completo; só o horário agendado sincroniza.
export function SchedulePage({
  enabled,
  onEnabledChange,
  interval,
  onIntervalChange,
  time,
  onTimeChange,
  nextSync,
  syncOnOpen,
  onSyncOnOpenChange,
}: SchedulePageProps) {
  const t = useT();
  const intervalOptions = (["hourly", "every6_hours", "daily", "weekly"] as const).map((id) => ({
    value: id,
    label: t(`interval.${id}`),
  }));
  return (
    <div>
      <PageHeader
        title={t("schedule.title")}
        description={t("schedule.desc")}
      />

      <div className="divide-y divide-hairline-soft">
        <SettingRow title={t("schedule.enable")}>
          <Switch checked={enabled} onCheckedChange={onEnabledChange} label={t("schedule.enable")} />
        </SettingRow>

        {enabled && (
          <>
            <SettingRow title={t("schedule.interval")}>
              <Select
                options={intervalOptions}
                value={interval}
                onValueChange={onIntervalChange}
              />
            </SettingRow>

            {(interval === "daily" || interval === "weekly") && (
              <SettingRow title={t("schedule.time")}>
                <TextInput
                  type="time"
                  value={time}
                  onChange={(e) => e.target.value && onTimeChange(e.target.value)}
                  className="w-[140px]"
                />
              </SettingRow>
            )}

            <div className="py-sm">
              <p className="text-[14px] text-text-muted">
                {t("schedule.next", { when: nextSync ?? t("schedule.calculating") })}
              </p>
            </div>

            <SettingRow title={t("schedule.syncOnOpen")}>
              <Switch checked={syncOnOpen} onCheckedChange={onSyncOnOpenChange} label={t("schedule.syncOnOpen")} />
            </SettingRow>
          </>
        )}
      </div>
    </div>
  );
}
