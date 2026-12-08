import type { ReactNode } from "react";
import { Button } from "./ui/Button";
import { Select } from "./ui/Select";
import { SegmentedControl } from "./ui/SegmentedControl";
import { Switch } from "./ui/Switch";
import { SettingRow } from "../screens/settings/SettingRow";
import { COLOR_FILTERS, DEFAULT_A11Y, TEXT_SIZE_LABELS } from "../lib/a11y";
import type { A11y, ColorFilter } from "../lib/api";
import { useT } from "../i18n";

interface Props {
  value: A11y;
  onChange: (value: A11y) => void;
  /** `page`: linhas de Configurações; `menu`: lista compacta do menu da barra superior. */
  layout: "page" | "menu";
}

// Controles de acessibilidade compartilhados pelo menu da barra superior e por Configurações > Geral.
function Row({
  layout,
  title,
  desc,
  stack,
  children,
}: {
  layout: Props["layout"];
  title: string;
  desc: string;
  stack?: boolean;
  children: ReactNode;
}) {
  return layout === "page" ? (
    <SettingRow title={title} description={desc}>
      {children}
    </SettingRow>
  ) : (
    <div className={stack ? "flex flex-col gap-xs py-sm" : "flex items-center justify-between gap-md py-sm"}>
      <p className="text-[14px] text-ink">{title}</p>
      {children}
    </div>
  );
}

export function AccessibilityControls({ value, onChange, layout }: Props) {
  const t = useT();
  const set = <K extends keyof A11y>(key: K, next: A11y[K]) => onChange({ ...value, [key]: next, auto: false });

  const wide = layout === "page" ? "w-[200px]" : "w-full";

  return (
    <div>
      {value.auto && <p className="pb-xs text-[14px] text-text-muted">{t("a11y.auto")}</p>}
      <div className="divide-y divide-hairline-soft">
        <Row layout={layout} title={t("a11y.contrast")} desc={t("a11y.contrast.desc")}>
          <Switch checked={value.high_contrast} onCheckedChange={(v) => set("high_contrast", v)} label={t("a11y.contrast")} />
        </Row>
        <Row layout={layout} title={t("a11y.textSize")} desc={t("a11y.textSize.desc")} stack={layout === "menu"}>
          <SegmentedControl
            options={TEXT_SIZE_LABELS.map((label, i) => ({ value: String(i), label }))}
            value={String(value.text_size)}
            onChange={(v) => set("text_size", Number(v))}
          />
        </Row>
        <Row layout={layout} title={t("a11y.colorFilter")} desc={t("a11y.colorFilter.desc")} stack={layout === "menu"}>
          <div className={wide}>
            <Select
              options={COLOR_FILTERS.map((f) => ({ value: f, label: t(`a11y.filter.${f}`) }))}
              value={value.color_filter}
              onValueChange={(v) => set("color_filter", v as ColorFilter)}
            />
          </div>
        </Row>
        <Row layout={layout} title={t("a11y.motion")} desc={t("a11y.motion.desc")}>
          <Switch checked={value.reduce_motion} onCheckedChange={(v) => set("reduce_motion", v)} label={t("a11y.motion")} />
        </Row>
        <Row layout={layout} title={t("a11y.highlight")} desc={t("a11y.highlight.desc")}>
          <Switch
            checked={value.highlight_interactive}
            onCheckedChange={(v) => set("highlight_interactive", v)}
            label={t("a11y.highlight")}
          />
        </Row>
        <Row layout={layout} title={t("a11y.selection")} desc={t("a11y.selection.desc")}>
          <Switch
            checked={value.text_selection}
            onCheckedChange={(v) => set("text_selection", v)}
            label={t("a11y.selection")}
          />
        </Row>
        <Row layout={layout} title={t("a11y.spacing")} desc={t("a11y.spacing.desc")}>
          <Switch checked={value.text_spacing} onCheckedChange={(v) => set("text_spacing", v)} label={t("a11y.spacing")} />
        </Row>
      </div>
      <div className="pt-sm">
        <Button variant="outline" disabled={value.auto} onClick={() => onChange(DEFAULT_A11Y)}>
          {t("a11y.reset")}
        </Button>
      </div>
    </div>
  );
}
