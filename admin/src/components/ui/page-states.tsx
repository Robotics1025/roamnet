import { AlertCircle, Inbox, LoaderCircle } from "lucide-react";
import { Button } from "@/components/ui/button";

export function LoadingState({ rows = 5 }: { rows?: number }) {
  return <div className="space-y-3 p-5" aria-label="Loading"><div className="flex gap-4">{Array.from({ length: 4 }, (_, i) => <div key={i} className="h-7 flex-1 animate-pulse rounded bg-slate-100" />)}</div>{Array.from({ length: rows }, (_, i) => <div key={i} className="h-12 animate-pulse rounded bg-slate-50" />)}<span className="sr-only"><LoaderCircle className="animate-spin" />Loading records</span></div>;
}
export function ErrorState({ onRetry }: { onRetry?: () => void }) {
  return <div className="flex min-h-56 flex-col items-center justify-center gap-2 p-6 text-center"><AlertCircle className="h-8 w-8 text-rose-500" /><h3 className="font-semibold text-slate-800">Couldn’t load this data</h3><p className="max-w-sm text-xs text-slate-500">Check the API connection and try again. Your console is still available in demo mode when configured.</p>{onRetry && <Button onClick={onRetry}>Try again</Button>}</div>;
}
export function EmptyState({ title = "Nothing here yet", description = "Records will appear here when available." }: { title?: string; description?: string }) {
  return <div className="flex min-h-52 flex-col items-center justify-center gap-2 p-6 text-center"><div className="rounded-full bg-slate-100 p-3"><Inbox className="h-5 w-5 text-slate-500" /></div><h3 className="font-semibold text-slate-800">{title}</h3><p className="text-xs text-slate-500">{description}</p></div>;
}
