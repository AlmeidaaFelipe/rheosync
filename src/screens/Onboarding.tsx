import { useState } from "react";
import { Check, FileImage, Folder, Monitor } from "lucide-react";
import { Button } from "../components/ui/Button";
import { TagInput } from "../components/ui/TagInput";
import { cn } from "../lib/cn";
import { useT, type MessageKey } from "../i18n";

export const SUGGESTED_FOLDERS = [
  { id: "documents", label: "folder.documents" as MessageKey, icon: Folder },
  { id: "desktop", label: "folder.desktop" as MessageKey, icon: Monitor },
  { id: "pictures", label: "folder.pictures" as MessageKey, icon: FileImage },
];

const DEFAULT_GLOBAL_FILTER = ["node_modules", ".git", ".DS_Store", "Thumbs.db"];

const STEP_TITLES: MessageKey[] = ["onboarding.step.folders", "onboarding.step.filter", "onboarding.step.done"];

interface OnboardingProps {
  onFinish: (result: { folders: string[]; filter: string[] }) => void;
}

// Assistente de 3 passos após login (SDD 7.2). Navegação Voltar / Avançar /
// Pular — "Pular" fica invisível (não removido) no último passo pra não
// deslocar os outros botões.
export function Onboarding({ onFinish }: OnboardingProps) {
  const t = useT();
  const [step, setStep] = useState(0);
  const [folders, setFolders] = useState<string[]>(SUGGESTED_FOLDERS.map((f) => f.id));
  const [filter, setFilter] = useState<string[]>(DEFAULT_GLOBAL_FILTER);

  const isLastStep = step === STEP_TITLES.length - 1;

  const toggleFolder = (id: string) => {
    setFolders((current) =>
      current.includes(id) ? current.filter((f) => f !== id) : [...current, id],
    );
  };

  const goNext = () => {
    if (isLastStep) {
      onFinish({ folders, filter });
      return;
    }
    setStep((s) => s + 1);
  };

  const goBack = () => setStep((s) => Math.max(0, s - 1));
  const skip = () => setStep(STEP_TITLES.length - 1);

  return (
    <div className="flex flex-1 flex-col px-lg pb-xl">
      <div className="flex flex-1 items-center justify-center">
      <div className="w-full max-w-[420px]">
        <h1 className="text-[32px] font-medium leading-[1.13] text-ink">
          {t(STEP_TITLES[step])}.
        </h1>

        <div className="mt-lg">
          {step === 0 && <FoldersStep selected={folders} onToggle={toggleFolder} />}
          {step === 1 && <FilterStep value={filter} onChange={setFilter} />}
          {step === 2 && <SummaryStep folders={folders} filter={filter} />}
        </div>

        <div className="mt-xl flex items-center justify-between">
          <Button variant="outline" onClick={goBack} disabled={step === 0}>
            {t("onboarding.back")}
          </Button>

          <div className="flex items-center gap-sm">
            <button
              type="button"
              onClick={skip}
              className={cn(
                "text-[14px] font-medium text-text-muted hover:text-ink",
                isLastStep && "pointer-events-none opacity-0",
              )}
            >
              {t("onboarding.skip")}
            </button>
            <Button onClick={goNext}>{isLastStep ? t("onboarding.finish") : t("onboarding.next")}</Button>
          </div>
        </div>
      </div>
      </div>

      <StepIndicator total={STEP_TITLES.length} current={step} />
    </div>
  );
}

function StepIndicator({ total, current }: { total: number; current: number }) {
  const t = useT();
  return (
    <div
      className="flex items-center justify-center gap-xxs"
      role="progressbar"
      aria-label={t("onboarding.progress")}
      aria-valuemin={1}
      aria-valuemax={total}
      aria-valuenow={current + 1}
      aria-valuetext={t("onboarding.progress.step", { current: current + 1, total })}
    >
      {Array.from({ length: total }).map((_, i) => (
        <span
          key={i}
          className={cn(
            "h-1 overflow-hidden rounded-full bg-canvas-soft transition-[width] duration-500 ease-out motion-reduce:transition-none",
            i === current ? "w-8" : "w-4",
          )}
        >
          <span
            className={cn(
              "block h-full origin-left rounded-full bg-accent transition-transform duration-500 ease-out motion-reduce:transition-none",
              i <= current ? "scale-x-100" : "scale-x-0",
            )}
          />
        </span>
      ))}
    </div>
  );
}

function FoldersStep({
  selected,
  onToggle,
}: {
  selected: string[];
  onToggle: (id: string) => void;
}) {
  const t = useT();
  return (
    <div>
      <p className="text-[14px] leading-[1.43] text-text-muted">
        {t("onboarding.folders.desc")}
      </p>

      <div className="mt-md space-y-xs">
        {SUGGESTED_FOLDERS.map(({ id, label, icon: Icon }) => {
          const active = selected.includes(id);
          return (
            <button
              key={id}
              type="button"
              aria-pressed={active}
              onClick={() => onToggle(id)}
              className={cn(
                "flex w-full items-center gap-sm rounded-sm px-md py-sm text-left transition-colors",
                active ? "bg-canvas-soft" : "bg-field hover:bg-canvas-soft",
              )}
            >
              <Icon className="size-4 text-text-muted" />
              <span className="flex-1 text-[14px] text-ink">{t(label)}</span>
              <span
                className={cn(
                  "flex size-5 items-center justify-center rounded-full border",
                  active ? "border-accent bg-accent text-on-primary" : "border-hairline",
                )}
              >
                {active && <Check className="size-3" />}
              </span>
            </button>
          );
        })}
      </div>
    </div>
  );
}

function FilterStep({
  value,
  onChange,
}: {
  value: string[];
  onChange: (tags: string[]) => void;
}) {
  const t = useT();
  return (
    <div>
      <p className="text-[14px] leading-[1.43] text-text-muted">
        {t("onboarding.filter.desc")}
      </p>

      <div className="mt-md">
        <TagInput
          stacked
          value={value}
          onChange={onChange}
          placeholder={t("onboarding.filter.placeholder")}
          label={t("onboarding.filter.label")}
          describedBy="onboarding-filter-hint"
        />
        <p id="onboarding-filter-hint" className="mt-xs text-[12px] leading-[1.33] text-text-muted">{t("onboarding.filter.hint")}</p>
      </div>
    </div>
  );
}

function SummaryStep({ folders, filter }: { folders: string[]; filter: string[] }) {
  const t = useT();
  const folderLabels = SUGGESTED_FOLDERS.filter((f) => folders.includes(f.id)).map(
    (f) => t(f.label),
  );

  return (
    <div className="space-y-md">
      <div className="rounded-sm bg-field px-md py-sm">
        <p className="text-[12px] font-medium text-text-muted">{t("onboarding.summary.folders")}</p>
        <p className="mt-xxs text-[14px] text-ink">
          {folderLabels.length > 0 ? folderLabels.join(", ") : t("onboarding.summary.noFolders")}
        </p>
      </div>

      <div className="rounded-sm bg-field px-md py-sm">
        <p className="text-[12px] font-medium text-text-muted">{t("onboarding.summary.filter")}</p>
        <p className="mt-xxs text-[14px] text-ink">
          {filter.length > 0 ? filter.join(", ") : t("onboarding.summary.noFilter")}
        </p>
      </div>

      <p className="text-[14px] leading-[1.43] text-text-muted">
        {t("onboarding.summary.done")}
      </p>
    </div>
  );
}
