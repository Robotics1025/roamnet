"use client";

import { SignIn } from "@clerk/nextjs";
import Link from "next/link";
import { ArrowLeft, Wifi } from "lucide-react";
import { Alert, AlertDescription, AlertTitle } from "@/components/ui/alert";
import { Button } from "@/components/ui/button";

export default function LoginPage() {
  const clerkConfigured = Boolean(process.env.NEXT_PUBLIC_CLERK_PUBLISHABLE_KEY);

  return (
    <main className="grid min-h-svh lg:grid-cols-2">
      <section className="flex flex-col p-6 md:p-10">
        <div className="flex items-center justify-between">
          <Link href="/dashboard" className="flex items-center gap-2 text-sm font-semibold">
            <span className="grid size-8 place-items-center rounded-lg bg-primary text-primary-foreground">
              <Wifi className="size-4" />
            </span>
            <span>roamnet</span>
          </Link>
          <Button variant="ghost" size="sm" render={<Link href="/dashboard" />}>
            <ArrowLeft /> Back to console
          </Button>
        </div>

        <div className="flex flex-1 items-center justify-center py-10">
          <div className="w-full max-w-sm">
            <div className="mb-6 text-center">
              <h1 className="text-2xl font-bold tracking-tight">
                {clerkConfigured ? "Sign in to RoamNet" : "Operator access"}
              </h1>
              <p className="mt-2 text-sm text-muted-foreground">
                {clerkConfigured
                  ? "Access the network operations control plane."
                  : "Configure Clerk to enable protected operator sign-in."}
              </p>
            </div>

            {clerkConfigured ? (
              <div className="flex justify-center [&_[data-localization-key]]:text-sm">
                <SignIn path="/login" routing="path" />
              </div>
            ) : (
              <div className="space-y-4">
                <Alert>
                  <AlertTitle>Authentication configuration required</AlertTitle>
                  <AlertDescription>
                    Set <code>NEXT_PUBLIC_CLERK_PUBLISHABLE_KEY</code> and Clerk development keys to enable sign-in.
                  </AlertDescription>
                </Alert>
                <Button className="w-full" render={<Link href="/dashboard" />}>
                  Continue to console
                </Button>
              </div>
            )}
          </div>
        </div>

        <p className="text-center text-xs text-muted-foreground">
          RoamNet Control Plane · Private network operations
        </p>
      </section>

      <aside className="relative hidden overflow-hidden bg-muted lg:block">
        <div className="absolute inset-0 bg-[radial-gradient(circle_at_20%_20%,var(--accent),transparent_32%),radial-gradient(circle_at_80%_80%,var(--primary),transparent_28%)] opacity-45" />
        <div className="absolute inset-0 flex items-center justify-center p-12">
          <div className="max-w-md rounded-2xl border bg-card/85 p-8 shadow-xl backdrop-blur">
            <p className="text-xs font-medium uppercase tracking-[0.18em] text-muted-foreground">
              Network operations
            </p>
            <h2 className="mt-4 text-3xl font-semibold tracking-tight">
              Billing, access, and routers in one control plane.
            </h2>
            <p className="mt-4 text-sm leading-6 text-muted-foreground">
              Monitor RoamNet sessions, provision network access, manage vouchers,
              and keep MikroTik sites healthy.
            </p>
          </div>
        </div>
      </aside>
    </main>
  );
}
