import { type KeyboardEvent, useState } from "react";
import { X } from "lucide-react";
import { cn } from "../../lib/cn";
import { useT } from "../../i18n";

interface TagInputProps {
  value: string[];
  onChange: (tags: string[]) => void;
  placeholder?: string;
  className?: string;
  /** Tags numa lista acima e o campo de digitação separado, abaixo. */
  stacked?: boolean;
  /** Nome acessível do campo (o placeholder não substitui um rótulo). */
  label?: string;
  /** id de texto de ajuda associado ao campo. */
  describedBy?: string;
}

// Editor de tags reaproveitado no Onboarding (passo 2, SDD 7.2) e em
// Configurações → Filtros (SDD 7.3) — mesmo componente para filtro global
// e por extensão. Sem borda em repouso, mesma chrome do text-input.
export function TagInput({ value, onChange, placeholder, className, stacked, label, describedBy }: TagInputProps) {
  const t = useT();
  const [draft, setDraft] = useState("");

  const addTag = (raw: string) => {
    // Vírgula separa itens também ao colar "a, b, c".
    const tags = raw.split(",").map((t) => t.trim()).filter(Boolean);
    const fresh = tags.filter((tag, i) => !value.includes(tag) && tags.indexOf(tag) === i);
    if (fresh.length) onChange([...value, ...fresh]);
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

  const chips = value.map((tag) => (
    <span
      key={tag}
      className="inline-flex max-w-full items-center gap-xxs rounded-full bg-canvas-soft px-sm py-xxs text-[14px] text-ink"
    >
      {tag}
      <button
        type="button"
        aria-label={t("tags.remove", { tag })}
        onClick={() => removeTag(tag)}
        className="text-text-muted hover:text-ink"
      >
        <X className="size-3" />
      </button>
    </span>
  ));

  const input = (
    <input
      value={draft}
      aria-label={label ?? placeholder}
      aria-describedby={describedBy}
      onChange={(event) => setDraft(event.target.value)}
      onKeyDown={handleKeyDown}
      onBlur={() => addTag(draft)}
      placeholder={stacked || value.length === 0 ? placeholder : undefined}
      className="min-w-[120px] flex-1 bg-transparent text-[14px] text-ink placeholder:text-text-faint outline-none"
    />
  );

  if (stacked) {
    return (
      <div className={cn("w-full space-y-sm", className)}>
        {/* Altura fixa: novas tags rolam aqui dentro e não empurram o layout. */}
        <div className="flex h-[88px] flex-wrap content-start gap-xs overflow-y-auto">{chips}</div>
        <div className="flex min-h-8 w-full items-center rounded-sm border border-hairline bg-field px-sm py-xxs focus-within:ring-2 focus-within:ring-accent">
          {input}
        </div>
      </div>
    );
  }

  return (
    <div
      className={cn(
        "flex min-h-8 w-full flex-wrap items-center gap-xs rounded-sm border border-hairline bg-field px-sm py-xxs focus-within:ring-2 focus-within:ring-accent",
        className,
      )}
    >
      {chips}
      {input}
    </div>
  );
}
