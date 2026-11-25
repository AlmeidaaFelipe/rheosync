import type { ReactNode } from "react";

interface PageHeaderProps {
  title: string;
  description?: string;
  action?: ReactNode;
}

export function PageHeader({ title, description, action }: PageHeaderProps) {
  return (
    <div className="mb-lg flex items-start justify-between gap-md">
      <div>
        <h1 className="text-[24px] font-medium leading-[1.25] text-ink">{title}</h1>
        {description && <p className="mt-xxs text-[14px] text-text-muted">{description}</p>}
      </div>
      {action}
    </div>
  );
}
