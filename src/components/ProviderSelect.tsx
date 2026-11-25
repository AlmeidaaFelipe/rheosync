import { Select, type SelectOption } from "./ui/Select";
import { PROVIDERS } from "../lib/providers";
import { useT } from "../i18n";

const PROVIDER_OPTIONS: SelectOption[] = PROVIDERS.map((p) => ({ value: p.id, label: p.label }));

interface ProviderSelectProps {
  value?: string;
  onValueChange: (value: string) => void;
}

// Select de provedor único — usado no Login (SDD 7.1) e no modal
// "Adicionar conta" (SDD 7.4).
export function ProviderSelect({ value, onValueChange }: ProviderSelectProps) {
  const t = useT();
  return (
    <Select
      options={PROVIDER_OPTIONS}
      value={value}
      onValueChange={onValueChange}
      placeholder={t("provider.placeholder")}
    />
  );
}
