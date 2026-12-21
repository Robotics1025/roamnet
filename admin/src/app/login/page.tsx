"use client";

import { SignIn } from "@clerk/nextjs";
import Link from "next/link";
import { ArrowLeft, Wifi } from "lucide-react";
import { Alert, AlertDescription, AlertTitle } from "@/components/ui/alert";
import { Button } from "@/components/ui/button";
import { Card, CardContent, CardDescription, CardHeader, CardTitle } from "@/components/ui/card";
import { Separator } from "@/components/ui/separator";

export default function LoginPage() {
  const clerkConfigured = Boolean(process.env.NEXT_PUBLIC_CLERK_PUBLISHABLE_KEY && process.env.CLERK_SECRET_KEY);
  return <main className="flex min-h-screen items-center justify-center bg-muted/40 px-4 py-10"><div className="w-full max-w-[410px]">
    <Button variant="ghost" size="sm" className="mb-5" render={<Link href="/dashboard" />}><ArrowLeft />Back to console</Button>
    <Card>
      <CardHeader><div className="mb-2 flex items-center gap-2.5"><span className="grid size-9 place-items-center rounded-xl bg-primary text-primary-foreground"><Wifi className="size-4" /></span><span><b className="block text-sm font-bold tracking-tight">roamnet</b><small className="block text-[10px] font-medium uppercase tracking-[.15em] text-muted-foreground">Control plane</small></span></div><CardTitle>{clerkConfigured ? "Operator sign in" : "Local demo access"}</CardTitle><CardDescription>{clerkConfigured ? "Continue to your RoamNet workspace." : "Clerk is not configured in this environment. The console is available in demo mode with realistic mock data."}</CardDescription></CardHeader>
      <Separator />
      <CardContent className="pt-5">{clerkConfigured ? <SignIn routing="hash" /> : <><Alert className="border-amber-300/70 bg-amber-50/70"><AlertTitle>Authentication disabled</AlertTitle><AlertDescription className="mt-1 text-xs leading-relaxed">Configure <code className="font-mono">NEXT_PUBLIC_CLERK_PUBLISHABLE_KEY</code> and <code className="font-mono">CLERK_SECRET_KEY</code> to enable protected operator sign-in.</AlertDescription></Alert><Button className="mt-5 w-full" render={<Link href="/dashboard" />}>Continue to demo console</Button></>}</CardContent>
    </Card>
    <p className="mt-4 text-center text-xs text-muted-foreground">RoamNet Control Plane · Private network operations</p>
  </div></main>;
}
