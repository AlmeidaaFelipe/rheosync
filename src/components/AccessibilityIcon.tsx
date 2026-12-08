// Símbolo de acesso universal (círculo com figura humana), conforme acessibilidade.png.
export function AccessibilityIcon({ className }: { className?: string }) {
  return (
    <svg viewBox="0 0 24 24" fill="none" stroke="currentColor" strokeWidth="1.5" strokeLinecap="round" strokeLinejoin="round" aria-hidden="true" className={className}>
      <circle cx="12" cy="12" r="9.25" />
      <circle cx="12" cy="7" r="1.5" fill="currentColor" stroke="none" />
      <path d="M7.3 9.25 12 10.6l4.7-1.35" />
      <path d="M10.5 9.8h3v3.3h-3z" fill="currentColor" stroke="none" />
      <path d="m11 12.6-1.25 4.8M13 12.6l1.25 4.8" />
    </svg>
  );
}
