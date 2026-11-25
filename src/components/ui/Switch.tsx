import * as RadixSwitch from "@radix-ui/react-switch";
import { cn } from "../../lib/cn";

interface SwitchProps {
  checked: boolean;
  onCheckedChange: (checked: boolean) => void;
  disabled?: boolean;
  label?: string;
}

// Toggle do dock: trilho neutro, accent quando ligado, sem sombra. Usado em Configurações (autostart,
// somente leitura, agendamento, limite de banda, etc.).
export function Switch({ checked, onCheckedChange, disabled, label }: SwitchProps) {
  return (
    <RadixSwitch.Root
      checked={checked}
      onCheckedChange={onCheckedChange}
      disabled={disabled}
      aria-label={label}
      className={cn(
        "relative h-5 w-9 shrink-0 rounded-full bg-track outline-none transition-colors focus-visible:ring-2 focus-visible:ring-accent",
        "data-[state=checked]:bg-accent disabled:cursor-not-allowed disabled:opacity-40",
      )}
    >
      <RadixSwitch.Thumb
        className={cn(
          "block size-4 translate-x-0.5 rounded-full bg-ink transition-transform",
          "data-[state=checked]:translate-x-[18px] data-[state=checked]:bg-on-primary",
        )}
      />
    </RadixSwitch.Root>
  );
}
