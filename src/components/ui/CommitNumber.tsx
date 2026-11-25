import { useEffect, useState } from "react";
import { TextInput } from "./TextInput";

// Campo numérico que só confirma ao sair do campo ou no Enter: salvar a cada
// tecla remontaria as unidades (banda e cache valem só ao montar).
export function CommitNumber({
  value,
  min,
  max,
  onCommit,
  className,
  label,
}: {
  value: number | string;
  min: number;
  max?: number;
  onCommit: (value: number) => void;
  className?: string;
  label?: string;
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
      aria-label={label}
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
