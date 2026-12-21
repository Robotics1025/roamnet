"use client";

import { useMemo, useState } from "react";
import { Controller, useForm } from "react-hook-form";
import { z } from "zod";
import { zodResolver } from "@hookform/resolvers/zod";
import { AlertCircle, Copy, Inbox, Plus, Search, Ticket } from "lucide-react";
import { toast } from "sonner";
import { useCreateVouchers, useVouchers } from "@/hooks/use-api";
import { Button } from "@/components/ui/button";
import { Badge } from "@/components/ui/badge";
import { Card, CardContent, CardHeader, CardTitle } from "@/components/ui/card";
import { Dialog, DialogContent, DialogDescription, DialogFooter, DialogHeader, DialogTitle } from "@/components/ui/dialog";
import { Input } from "@/components/ui/input";
import { Select, SelectContent, SelectItem, SelectTrigger, SelectValue } from "@/components/ui/select";
import { Table, TableBody, TableCell, TableHead, TableHeader, TableRow } from "@/components/ui/table";
import { Alert, AlertDescription, AlertTitle } from "@/components/ui/alert";
import { Skeleton } from "@/components/ui/skeleton";

const voucherSchema = z.object({ plan: z.string().min(1, "Choose a plan"), quantity: z.coerce.number().int().min(1).max(100) });
type VoucherForm = z.infer<typeof voucherSchema>;
const statusVariant = (status: string) => status === "available" ? "secondary" : status === "redeemed" ? "outline" : "destructive";

export default function VouchersPage() {
  const query = useVouchers();
  const create = useCreateVouchers();
  const [dialog, setDialog] = useState(false);
  const [search, setSearch] = useState("");
  const form = useForm<VoucherForm>({ resolver: zodResolver(voucherSchema), defaultValues: { plan: "plan_day", quantity: 10 } });
  const records = useMemo(() => (query.data ?? []).filter((voucher) => voucher.code.toLowerCase().includes(search.toLowerCase()) || voucher.plan.toLowerCase().includes(search.toLowerCase())), [query.data, search]);
  async function onSubmit(values: VoucherForm) {
    try { const result = await create.mutateAsync(values); toast.success(`${result.length} voucher${result.length === 1 ? "" : "s"} created`, { description: `Ready to redeem for ${result[0]?.plan}.` }); setDialog(false); form.reset({ plan: "plan_day", quantity: 10 }); }
    catch { toast.error("Voucher creation failed", { description: "Check the API connection and try again." }); }
  }

  return <div className="animate-in">
    <div className="mb-6 flex flex-wrap items-end justify-between gap-4"><div><h1 className="text-2xl font-semibold tracking-tight">Vouchers</h1><p className="mt-1 text-sm text-muted-foreground">Create and track prepaid access codes across your network.</p></div><Button onClick={() => setDialog(true)}><Plus />Create vouchers</Button></div>
    <section className="mb-4 grid grid-cols-1 gap-3 sm:grid-cols-3" aria-label="Voucher summary">{[{ label: "Total issued", value: "2,408", note: "all time" }, { label: "Available", value: "186", note: "ready to redeem" }, { label: "Redeemed this month", value: "432", note: "+14% from November" }].map((item) => <Card key={item.label} size="sm"><CardHeader><CardTitle className="text-xs text-muted-foreground">{item.label}</CardTitle></CardHeader><CardContent className="flex items-baseline gap-2"><span className="text-2xl font-semibold tracking-tight">{item.value}</span><span className="text-xs text-muted-foreground">{item.note}</span></CardContent></Card>)}</section>
    <div className="mb-3 flex items-center justify-between gap-3"><div className="relative w-full max-w-sm"><Search className="absolute left-2.5 top-1/2 size-4 -translate-y-1/2 text-muted-foreground" /><Input value={search} onChange={(event) => setSearch(event.target.value)} placeholder="Search voucher code or plan..." className="h-9 pl-8" /></div><span className="whitespace-nowrap text-xs text-muted-foreground">{records.length} codes</span></div>
    <Card>{query.isLoading ? <CardContent className="space-y-3 py-4">{Array.from({ length: 5 }, (_, i) => <Skeleton key={i} className="h-12 w-full" />)}</CardContent> : query.isError ? <CardContent><Alert variant="destructive"><AlertCircle /><AlertTitle>Couldn’t load vouchers</AlertTitle><AlertDescription className="mt-1 flex items-center justify-between gap-3">Check the API connection and try again.<Button variant="outline" size="sm" onClick={() => void query.refetch()}>Try again</Button></AlertDescription></Alert></CardContent> : records.length === 0 ? <CardContent className="flex min-h-52 flex-col items-center justify-center gap-2 text-center"><Inbox className="size-6 text-muted-foreground" /><h2 className="font-medium">No vouchers found</h2><p className="text-sm text-muted-foreground">Create a batch of vouchers or adjust your search.</p></CardContent> : <CardContent className="p-0"><Table className="min-w-[690px]"><TableHeader><TableRow className="bg-muted/50 hover:bg-muted/50"><TableHead className="pl-4">Voucher code</TableHead><TableHead>Plan</TableHead><TableHead>Value</TableHead><TableHead>Status</TableHead><TableHead>Redeemed by</TableHead><TableHead>Created</TableHead></TableRow></TableHeader><TableBody>{records.map((item) => <TableRow key={item.id}><TableCell className="pl-4"><Button variant="ghost" size="sm" className="h-7 px-1 font-mono" onClick={() => { void navigator.clipboard?.writeText(item.code); toast.success("Code copied", { description: item.code }); }}>{item.code}<Copy /></Button></TableCell><TableCell>{item.plan}</TableCell><TableCell className="font-medium">{item.value}</TableCell><TableCell><Badge variant={statusVariant(item.status)} className="capitalize">{item.status}</Badge></TableCell><TableCell className="text-muted-foreground">{item.redeemedBy ?? "—"}</TableCell><TableCell className="text-muted-foreground">{item.createdAt}</TableCell></TableRow>)}</TableBody></Table></CardContent>}</Card>
    <Dialog open={dialog} onOpenChange={setDialog}><DialogContent className="sm:max-w-[430px]"><DialogHeader><div className="mb-1 grid size-9 place-items-center rounded-lg bg-accent text-accent-foreground"><Ticket className="size-4" /></div><DialogTitle>Create vouchers</DialogTitle><DialogDescription>Generate redeemable access codes for a plan.</DialogDescription></DialogHeader>
      <form onSubmit={form.handleSubmit(onSubmit)} className="space-y-4">
        <label className="block space-y-1.5"><span className="text-sm font-medium">Access plan</span><Controller control={form.control} name="plan" render={({ field }) => <Select value={field.value} onValueChange={(value) => field.onChange(value ?? "")}><SelectTrigger className="w-full"><SelectValue /></SelectTrigger><SelectContent><SelectItem value="plan_day">Day Pass · $4 / 24 hours</SelectItem><SelectItem value="plan_roam20">Roam 20 GB · $18 / 30 days</SelectItem><SelectItem value="plan_roam50">Roam 50 GB · $35 / 30 days</SelectItem></SelectContent></Select>} />{form.formState.errors.plan && <span className="block text-xs text-destructive">{form.formState.errors.plan.message}</span>}</label>
        <label className="block space-y-1.5"><span className="text-sm font-medium">Quantity</span><Input type="number" min="1" max="100" {...form.register("quantity")} /><span className="block text-xs text-muted-foreground">Generate between 1 and 100 unique codes.</span>{form.formState.errors.quantity && <span className="block text-xs text-destructive">{form.formState.errors.quantity.message}</span>}</label>
        <DialogFooter><Button type="button" variant="outline" onClick={() => setDialog(false)}>Cancel</Button><Button type="submit" disabled={create.isPending}>{create.isPending ? "Generating…" : "Generate codes"}</Button></DialogFooter>
      </form>
    </DialogContent></Dialog>
  </div>;
}
