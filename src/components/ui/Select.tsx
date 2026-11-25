import * as RadixSelect from "@radix-ui/react-select";
import { Check, ChevronDown } from "lucide-react";
import { cn } from "../../lib/cn";

export interface SelectOption {
  value: string;
  label: string;
}

interface SelectProps {
  options: SelectOption[];
  value?: string;
  onValueChange?: (value: string) => void;
  placeholder?: string;
  disabled?: boolean;
}

// Componente único de seleção — reaproveitado na tela de Login (seletor de
// provedor) e no modal "Adicionar conta" (SDD 4.1, 7.4). Todo customizado,
// nunca depende do <select> nativo do SO.
export function Select({
  options,
  value,
  onValueChange,
  placeholder,
  disabled,
}: SelectProps) {
  return (
    <RadixSelect.Root value={value} onValueChange={onValueChange} disabled={disabled}>
      <RadixSelect.Trigger
        className={cn(
          "flex h-8 w-full items-center justify-between rounded-sm border border-hairline bg-field px-sm text-[14px] text-ink outline-none",
          "data-[placeholder]:text-text-faint focus:ring-2 focus:ring-accent disabled:cursor-not-allowed disabled:opacity-40",
        )}
      >
        <RadixSelect.Value placeholder={placeholder} />
        <RadixSelect.Icon>
          <ChevronDown className="size-4 text-text-muted" />
        </RadixSelect.Icon>
      </RadixSelect.Trigger>

      <RadixSelect.Portal>
        <RadixSelect.Content
          position="popper"
          sideOffset={4}
          className="z-50 w-[var(--radix-select-trigger-width)] overflow-hidden rounded-sm border border-hairline bg-flyout shadow-flyout"
        >
          <RadixSelect.Viewport className="p-xxs">
            {options.map((option) => (
              <RadixSelect.Item
                key={option.value}
                value={option.value}
                className={cn(
                  "relative flex h-9 cursor-pointer select-none items-center rounded-sm px-sm pr-xl text-[14px] text-ink outline-none",
                  "data-[highlighted]:bg-hairline",
                )}
              >
                <RadixSelect.ItemText>{option.label}</RadixSelect.ItemText>
                <RadixSelect.ItemIndicator className="absolute right-sm inline-flex items-center">
                  <Check className="size-4" />
                </RadixSelect.ItemIndicator>
              </RadixSelect.Item>
            ))}
          </RadixSelect.Viewport>
        </RadixSelect.Content>
      </RadixSelect.Portal>
    </RadixSelect.Root>
  );
}
