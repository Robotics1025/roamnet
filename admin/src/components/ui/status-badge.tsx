import { cn } from "@/lib/utils";

const styles: Record<string, string> = {
  active: "border-emerald-200 bg-emerald-50 text-emerald-700",
  online: "border-emerald-200 bg-emerald-50 text-emerald-700",
  available: "border-blue-200 bg-blue-50 text-blue-700",
  pending: "border-amber-200 bg-amber-50 text-amber-700",
  warning: "border-amber-200 bg-amber-50 text-amber-700",
  suspended: "border-rose-200 bg-rose-50 text-rose-700",
  offline: "border-rose-200 bg-rose-50 text-rose-700",
  expired: "border-slate-200 bg-slate-100 text-slate-600",
  redeemed: "border-slate-200 bg-slate-100 text-slate-600",
  draft: "border-slate-200 bg-slate-100 text-slate-600",
};
export function StatusBadge({ status, dot = false }: { status: string; dot?: boolean }) {
  return <span className={cn("inline-flex items-center gap-1.5 rounded border px-2 py-0.5 text-[10px] font-semibold capitalize tracking-[.01em]", styles[status] ?? styles.expired)}>{dot && <span className={cn("h-1.5 w-1.5 rounded-full", status === "online" || status === "active" ? "bg-emerald-500" : status === "warning" || status === "pending" ? "bg-amber-500" : "bg-rose-500")} />}{status}</span>;
}
