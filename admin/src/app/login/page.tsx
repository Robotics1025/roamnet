"use client";

import { useState } from "react";
import { useRouter } from "next/navigation";
import Link from "next/link";
import { ArrowLeft } from "lucide-react";
import { toast } from "sonner";
import { Button } from "@/components/ui/button";
import { Input } from "@/components/ui/input";

export default function LoginPage() {
  const router = useRouter();
  const [email, setEmail] = useState("");
  const [password, setPassword] = useState("");
  const [error, setError] = useState("");
  const [busy, setBusy] = useState(false);
  async function submit(event: React.FormEvent<HTMLFormElement>) {
    event.preventDefault(); setBusy(true); setError("");
    try {
      const response = await fetch("/backend/auth/login", { method: "POST", headers: { "Content-Type": "application/json" }, body: JSON.stringify({ email, password }) });
      const result = await response.json();
      if (!response.ok) throw new Error(result.error ?? "Sign-in failed");
      sessionStorage.setItem("roamnet_access_token", result.access_token);
      sessionStorage.setItem("roamnet_refresh_token", result.refresh_token);
      toast.success("Signed in", { description: "Opening your RoamNet operations console…" });
      router.replace("/dashboard");
    } catch (cause) { const message = cause instanceof Error ? cause.message : "Sign-in failed"; setError(message); toast.error("Could not sign in", { description: message }); }
    finally { setBusy(false); }
  }
  return <main className="grid min-h-svh lg:grid-cols-2">
    <section className="flex flex-col p-6 md:p-10">
      <div className="flex items-center justify-between"><Link href="/dashboard" className="flex items-center gap-3 text-sm font-semibold"><img src="/light.svg" alt="RoamNet logo" className="h-12 w-auto rounded-lg dark:hidden" /><img src="/dark.svg" alt="RoamNet logo" className="hidden h-12 w-auto rounded-lg dark:block" /><span>roamnet</span></Link><Button nativeButton={false} variant="ghost" size="sm" render={<Link href="/dashboard" />}><ArrowLeft /> Back</Button></div>
      <div className="flex flex-1 items-center justify-center py-10"><form onSubmit={submit} className="w-full max-w-sm space-y-5"><div className="mb-6 text-center"><span className="mx-auto mb-5 grid size-16 place-items-center rounded-2xl bg-primary/10 text-primary"><img src="/light.svg" alt="" className="h-12 w-auto dark:hidden" /><img src="/dark.svg" alt="" className="hidden h-12 w-auto dark:block" /></span><h1 className="text-2xl font-bold tracking-tight">Operator sign in</h1><p className="mt-1 text-sm text-muted-foreground">Use your RoamNet operator account to continue.</p></div><label className="block space-y-1.5 text-sm font-medium">Work email<Input type="email" required autoComplete="username" placeholder="name@company.com" value={email} onChange={(event) => setEmail(event.target.value)} disabled={busy} /></label><label className="block space-y-1.5 text-sm font-medium">Password<Input type="password" required autoComplete="current-password" placeholder="Enter your password" value={password} onChange={(event) => setPassword(event.target.value)} disabled={busy} /></label>{error && <p role="alert" className="rounded-md border border-destructive/30 bg-destructive/5 px-3 py-2 text-sm text-destructive">{error}</p>}<Button type="submit" className="w-full" disabled={busy}>{busy && <span className="mr-2 size-4 animate-spin rounded-full border-2 border-current border-r-transparent" />}{busy ? "Checking your account…" : "Sign in to RoamNet"}</Button></form></div>
    </section>
    <aside className="relative hidden overflow-hidden bg-slate-950 lg:block" aria-label="RoamNet network illustration"><img src="/login-hero.png" alt="RoamNet network connectivity illustration" className="h-full w-full object-cover" /></aside>
  </main>;
}
