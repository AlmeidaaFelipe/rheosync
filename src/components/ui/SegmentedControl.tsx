import { cn } from "../../lib/cn";

export interface SegmentedOption {
  value: string;
  label: string;
}

interface SegmentedControlProps {
  options: SegmentedOption[];
  value: string;
  onChange: (value: string) => void;
  className?: string;
}

// Design do dock: trilho em pílula; segmento ativo no accent.
// Usado no toggle de tema (Geral) e na lixeira de sincronização (Avançado).
export function SegmentedControl({ options, value, onChange, className }: SegmentedControlProps) {
  return (
    <div className={cn("inline-flex items-center gap-xxs rounded-full bg-field p-xxs", className)}>
      {options.map((option) => (
        <button
          key={option.value}
          type="button"
          aria-pressed={option.value === value}
          onClick={() => onChange(option.value)}
          className={cn(
            "rounded-full px-md py-xxs text-[14px] font-medium transition-colors",
            option.value === value ? "bg-accent text-on-primary" : "text-text-muted hover:text-ink",
          )}
        >
          {option.label}
        </button>
      ))}
    </div>
  );
}
