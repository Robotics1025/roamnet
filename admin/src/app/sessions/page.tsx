"use client";

import { useMemo, useState } from "react";
import { Activity, AlertCircle, CircleStop, Inbox, Search, Signal } from "lucide-react";
import { toast } from "sonner";
import { useDisconnectSession, useSessions } from "@/hooks/use-api";
import { Button } from "@/components/ui/button";
import { Badge } from "@/components/ui/badge";
import { Avatar, AvatarFallback } from "@/components/ui/avatar";
import { Card, CardContent } from "@/components/ui/card";
import { Dialog, DialogContent, DialogDescription, DialogFooter, DialogHeader, DialogTitle } from "@/components/ui/dialog";
import { Input } from "@/components/ui/input";
import { Table, TableBody, TableCell, TableHead, TableHeader, TableRow } from "@/components/ui/table";
import { Alert, AlertDescription, AlertTitle } from "@/components/ui/alert";
import { Skeleton } from "@/components/ui/skeleton";

export default function SessionsPage() {
  const query = useSessions();
  const disconnect = useDisconnectSession();
  const [search, setSearch] = useState("");
  const [selected, setSelected] = useState<{ id: string; user: string } | null>(null);
  const sessions = useMemo(() => (query.data ?? []).filter((item) => `${item.user} ${item.location} ${item.ip}`.toLowerCase().includes(search.toLowerCase())), [query.data, search]);
  async function endSession() {
    if (!selected) return;
    try { await disconnect.mutateAsync(selected.id); toast.success("Session disconnected", { description: `${selected.user} has been removed from the hotspot.` }); setSelected(null); }
    catch { toast.error("Could not disconnect session", { description: "The router may be unreachable. Try again shortly." }); }
  }

  return <div className="animate-in">
    <div className="mb-6 flex flex-wrap items-end justify-between gap-4"><div><h1 className="text-2xl font-semibold tracking-tight">Live sessions</h1><p className="mt-1 text-sm text-muted-foreground">Monitor current hotspot access and disconnect sessions when needed.</p></div><Badge variant="secondary" className="gap-1.5"><span className="size-1.5 animate-pulse rounded-full bg-emerald-500" />Live updates</Badge></div>
    <section className="mb-4 grid grid-cols-1 gap-3 sm:grid-cols-3">{[{ icon: Activity, label: "Active now", value: query.data?.length.toString() ?? "—", detail: "sessions" }, { icon: Signal, label: "Data in use", value: "18.6 GB", detail: "across active sessions" }, { icon: CircleStop, label: "Avg. duration", value: "1h 42m", detail: "current sessions" }].map(({ icon: Icon, label, value, detail }) => <Card key={label} size="sm"><CardContent className="flex items-center gap-3 pt-3"><span className="grid size-9 place-items-center rounded-lg bg-muted text-muted-foreground"><Icon className="size-4" /></span><span className="flex-1"><span className="block text-xs text-muted-foreground">{label}</span><span className="mt-0.5 flex items-baseline gap-1.5"><b className="text-xl font-semibold tracking-tight">{value}</b><small className="text-xs text-muted-foreground">{detail}</small></span></span></CardContent></Card>)}</section>
    <div className="mb-3 flex items-center justify-between gap-3"><div className="relative w-full max-w-sm"><Search className="absolute left-2.5 top-1/2 size-4 -translate-y-1/2 text-muted-foreground" /><Input value={search} onChange={(event) => setSearch(event.target.value)} placeholder="Search user, location or IP..." className="h-9 pl-8" /></div><span className="text-xs text-muted-foreground">{sessions.length} connected</span></div>
    <Card>{query.isLoading ? <CardContent className="space-y-3 py-4">{Array.from({ length: 5 }, (_, i) => <Skeleton key={i} className="h-12 w-full" />)}</CardContent> : query.isError ? <CardContent><Alert variant="destructive"><AlertCircle /><AlertTitle>Couldn’t load sessions</AlertTitle><AlertDescription className="mt-1 flex items-center justify-between gap-3">Check the API connection and try again.<Button variant="outline" size="sm" onClick={() => void query.refetch()}>Try again</Button></AlertDescription></Alert></CardContent> : sessions.length === 0 ? <CardContent className="flex min-h-52 flex-col items-center justify-center gap-2 text-center"><Inbox className="size-6 text-muted-foreground" /><h2 className="font-medium">No active sessions</h2><p className="text-sm text-muted-foreground">Active hotspot connections will show here.</p></CardContent> : <CardContent className="p-0"><Table className="min-w-[900px]"><TableHeader><TableRow className="bg-muted/50 hover:bg-muted/50"><TableHead className="pl-4">Connected user</TableHead><TableHead>Location / router</TableHead><TableHead>Client IP</TableHead><TableHead>Started</TableHead><TableHead>Duration</TableHead><TableHead>Usage</TableHead><TableHead /></TableRow></TableHeader><TableBody>{sessions.map((item) => <TableRow key={item.id}><TableCell className="pl-4"><div className="flex items-center gap-2.5"><Avatar><AvatarFallback className="bg-accent text-accent-foreground">{item.initials}</AvatarFallback></Avatar><span><span className="block font-medium">{item.user}</span><span className="block text-xs text-emerald-700">Connected</span></span></div></TableCell><TableCell><span className="block">{item.location}</span><span className="block text-xs text-muted-foreground">{item.router}</span></TableCell><TableCell className="font-mono text-xs">{item.ip}</TableCell><TableCell>{item.startedAt}</TableCell><TableCell>{item.duration}</TableCell><TableCell className="font-medium">{item.usage}</TableCell><TableCell className="text-right"><Button variant="ghost" size="sm" className="text-destructive hover:text-destructive" disabled={disconnect.isPending} onClick={() => setSelected({ id: item.id, user: item.user })}><CircleStop />Disconnect</Button></TableCell></TableRow>)}</TableBody></Table></CardContent>}</Card>
    <p className="mt-3 text-xs text-muted-foreground">Session termination is sent to the connected MikroTik hotspot and RADIUS accounting service.</p>
    <Dialog open={Boolean(selected)} onOpenChange={(open) => { if (!open) setSelected(null); }}><DialogContent><DialogHeader><DialogTitle>Disconnect this session?</DialogTitle><DialogDescription>{selected?.user} will lose hotspot access immediately. This action cannot be undone.</DialogDescription></DialogHeader><DialogFooter><Button variant="outline" onClick={() => setSelected(null)}>Cancel</Button><Button variant="destructive" disabled={disconnect.isPending} onClick={() => void endSession()}>{disconnect.isPending ? "Disconnecting…" : "Disconnect session"}</Button></DialogFooter></DialogContent></Dialog>
  </div>;
}
