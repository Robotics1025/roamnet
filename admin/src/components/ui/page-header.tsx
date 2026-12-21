import type { ReactNode } from "react";
export function PageHeader({ eyebrow, title, description, actions }: { eyebrow?: string; title: string; description?: string; actions?: ReactNode }) {
  return <div className="mb-6 flex flex-wrap items-end justify-between gap-4"><div><div className="mb-1.5 flex items-center gap-2 text-[9px] font-bold uppercase tracking-[.13em] text-[#9098a6]">{eyebrow ?? "Network operations"}</div><h1 className="text-[22px] font-bold tracking-[-.035em] text-[#20293b]">{title}</h1>{description && <p className="mt-1 text-[11px] text-[#757e8e]">{description}</p>}</div>{actions && <div className="flex items-center gap-2">{actions}</div>}</div>;
}
