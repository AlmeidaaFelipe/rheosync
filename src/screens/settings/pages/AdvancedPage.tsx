import { useEffect, useState } from "react";
import { PageHeader } from "../PageHeader";
import { SettingRow } from "../SettingRow";
import { Switch } from "../../../components/ui/Switch";
import { SegmentedControl } from "../../../components/ui/SegmentedControl";
import { TextInput } from "../../../components/ui/TextInput";
import type { Settings } from "../../../lib/api";
import type { TrashRetention } from "../types";
import { useT, type MessageKey } from "../../../i18n";

type Cache = Settings["cache"];

interface AdvancedPageProps {
  bandwidthEnabled: boolean;
  onBandwidthEnabledChange: (value: boolean) => void;
  uploadLimit: string;
  onUploadLimitChange: (value: string) => void;
  downloadLimit: string;
  onDownloadLimitChange: (value: string) => void;
  trashRetention: TrashRetention;
  onTrashRetentionChange: (value: TrashRetention) => void;
  warnDuplicates: boolean;
  onWarnDuplicatesChange: (value: boolean) => void;
  cache: Cache;
  onCacheChange: (changes: Partial<Cache>) => void;
  maxDelete: number;
  onMaxDeleteChange: (value: number) => void;
}

const TRASH_OPTIONS: { value: TrashRetention; label: MessageKey }[] = [
  { value: "7d", label: "advanced.trash.7d" },
  { value: "30d", label: "advanced.trash.30d" },
  { value: "off", label: "advanced.trash.off" },
];

// Campo numérico que só confirma ao sair do campo ou no Enter: salvar a cada
// tecla remontaria as unidades (banda e cache valem só ao montar).
function CommitNumber({
  value,
  min,
  max,
  onCommit,
  className,
}: {
  value: number | string;
  min: number;
  max?: number;
  onCommit: (value: number) => void;
  className?: string;
}) {
  const [draft, setDraft] = useState(String(value));
  useEffect(() => setDraft(String(value)), [value]);

  const commit = () => {
    const n = Math.floor(Number(draft));
    if (!Number.isFinite(n)) return setDraft(String(value));
    const clamped = Math.max(min, max === undefined ? n : Math.min(max, n));
    setDraft(String(clamped));
    if (String(clamped) !== String(value)) onCommit(clamped);
  };

  return (
    <TextInput
      className={className}
      type="number"
      min={min}
      max={max}
      value={draft}
      onChange={(e) => setDraft(e.target.value)}
      onBlur={commit}
      onKeyDown={(e) => e.key === "Enter" && e.currentTarget.blur()}
    />
  );
}

export function AdvancedPage({
  bandwidthEnabled,
  onBandwidthEnabledChange,
  uploadLimit,
  onUploadLimitChange,
  downloadLimit,
  onDownloadLimitChange,
  trashRetention,
  onTrashRetentionChange,
  warnDuplicates,
  onWarnDuplicatesChange,
  cache,
  onCacheChange,
  maxDelete,
  onMaxDeleteChange,
}: AdvancedPageProps) {
  const t = useT();

  return (
    <div>
      <PageHeader title={t("advanced.title")} />

      <div className="divide-y divide-hairline-soft">
        <SettingRow title={t("advanced.bandwidth")} description={t("advanced.bandwidth.desc")}>
          <Switch checked={bandwidthEnabled} onCheckedChange={onBandwidthEnabledChange} label={t("advanced.bandwidth")} />
        </SettingRow>

        {bandwidthEnabled && (
          <div className="flex items-center gap-md py-sm">
            <label className="flex-1">
              <span className="text-[14px] text-text-muted">{t("advanced.upload")}</span>
              <CommitNumber
                className="mt-xxs"
                min={0}
                value={uploadLimit}
                onCommit={(n) => onUploadLimitChange(String(n))}
              />
            </label>
            <label className="flex-1">
              <span className="text-[14px] text-text-muted">{t("advanced.download")}</span>
              <CommitNumber
                className="mt-xxs"
                min={0}
                value={downloadLimit}
                onCommit={(n) => onDownloadLimitChange(String(n))}
              />
            </label>
          </div>
        )}

        <SettingRow
          title={t("advanced.trash")}
          description={t("advanced.trash.desc")}
        >
          <SegmentedControl
            options={TRASH_OPTIONS.map((o) => ({ value: o.value, label: t(o.label) }))}
            value={trashRetention}
            onChange={(value) => onTrashRetentionChange(value as TrashRetention)}
          />
        </SettingRow>

        <SettingRow
          title={t("advanced.duplicates")}
          description={t("advanced.duplicates.desc")}
        >
          <Switch checked={warnDuplicates} onCheckedChange={onWarnDuplicatesChange} label={t("advanced.duplicates")} />
        </SettingRow>

        <SettingRow title={t("advanced.maxDelete")} description={t("advanced.maxDelete.desc")}>
          <div className="flex w-[110px] items-center gap-xs">
            <CommitNumber min={1} max={100} value={maxDelete} onCommit={onMaxDeleteChange} />
            <span className="text-[14px] text-text-muted">%</span>
          </div>
        </SettingRow>

        <SettingRow title={t("advanced.cache.age")} description={t("advanced.cache.age.desc")}>
          <div className="flex w-[130px] items-center gap-xs">
            <CommitNumber
              min={1}
              max={8760}
              value={cache.max_age_hours}
              onCommit={(max_age_hours) => onCacheChange({ max_age_hours })}
            />
            <span className="text-[14px] text-text-muted">{t("advanced.cache.hours")}</span>
          </div>
        </SettingRow>

        <SettingRow title={t("advanced.cache.size")} description={t("advanced.cache.size.desc")}>
          <Switch
            checked={cache.max_size_gb !== null}
            onCheckedChange={(on) => onCacheChange({ max_size_gb: on ? 10 : null })}
            label={t("advanced.cache.size")}
          />
        </SettingRow>
        {cache.max_size_gb !== null && (
          <div className="flex items-center gap-xs py-sm">
            <CommitNumber
              className="w-[110px]"
              min={1}
              value={cache.max_size_gb}
              onCommit={(max_size_gb) => onCacheChange({ max_size_gb })}
            />
            <span className="text-[14px] text-text-muted">GB</span>
          </div>
        )}
      </div>
    </div>
  );
}
