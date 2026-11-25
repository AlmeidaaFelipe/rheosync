import type { ReactNode } from "react";

interface SettingRowProps {
  title: string;
  description?: string;
  children: ReactNode;
}

// Linha padrão de configuração — rótulo + descrição à esquerda, controle
// (Switch/SegmentedControl/etc.) à direita. Reaproveitado em todas as
// páginas de Configurações que têm essa forma (Geral, Agendamento, Avançado).
export function SettingRow({ title, description, children }: SettingRowProps) {
  return (
    <div className="flex items-center justify-between gap-lg py-sm">
      <div>
        <p className="text-[14px] text-ink">{title}</p>
        {description && <p className="mt-xxs text-[14px] text-text-muted">{description}</p>}
      </div>
      {children}
    </div>
  );
}
