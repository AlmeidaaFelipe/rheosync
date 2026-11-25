import { type KeyboardEvent, useState } from "react";
import { X } from "lucide-react";
import { cn } from "../../lib/cn";

interface TagInputProps {
  value: string[];
  onChange: (tags: string[]) => void;
  placeholder?: string;
  className?: string;
}

// Editor de tags reaproveitado no Onboarding (passo 2, SDD 7.2) e em
// Configurações → Filtros (SDD 7.3) — mesmo componente para filtro global
// e por extensão. Sem borda em repouso, mesma chrome do text-input.
export function TagInput({ value, onChange, placeholder, className }: TagInputProps) {
  const [draft, setDraft] = useState("");

  const addTag = (raw: string) => {
    const tag = raw.trim();
    if (!tag || value.includes(tag)) return;
    onChange([...value, tag]);
    setDraft("");
  };

  const removeTag = (tag: string) => {
    onChange(value.filter((t) => t !== tag));
  };

  const handleKeyDown = (event: KeyboardEvent<HTMLInputElement>) => {
    if (event.key === "Enter" || event.key === ",") {
      event.preventDefault();
      addTag(draft);
    } else if (event.key === "Backspace" && draft === "" && value.length > 0) {
      removeTag(value[value.length - 1]);
    }
  };

  return (
    <div
      className={cn(
        "flex min-h-8 w-full flex-wrap items-center gap-xs rounded-sm border border-hairline bg-field px-sm py-xxs focus-within:ring-2 focus-within:ring-accent",
        className,
      )}
    >
      {value.map((tag) => (
        <span
          key={tag}
          className="inline-flex items-center gap-xxs rounded-full bg-canvas-soft px-sm py-xxs text-[14px] text-ink"
        >
          {tag}
          <button
            type="button"
            aria-label={`Remover ${tag}`}
            onClick={() => removeTag(tag)}
            className="text-text-muted hover:text-ink"
          >
            <X className="size-3" />
          </button>
        </span>
      ))}
      <input
        value={draft}
        onChange={(event) => setDraft(event.target.value)}
        onKeyDown={handleKeyDown}
        onBlur={() => addTag(draft)}
        placeholder={value.length === 0 ? placeholder : undefined}
        className="min-w-[120px] flex-1 bg-transparent text-[14px] text-ink placeholder:text-text-faint outline-none"
      />
    </div>
  );
}
