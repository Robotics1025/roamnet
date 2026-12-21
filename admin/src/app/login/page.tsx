"use client";

import { ClerkLoaded, ClerkLoading, SignIn } from "@clerk/nextjs";
import Link from "next/link";
import { ArrowLeft } from "lucide-react";
import { Alert, AlertDescription, AlertTitle } from "@/components/ui/alert";
import { Button } from "@/components/ui/button";
import { Skeleton } from "@/components/ui/skeleton";

export default function LoginPage() {
  const clerkConfigured = Boolean(process.env.NEXT_PUBLIC_CLERK_PUBLISHABLE_KEY);

  return (
    <main className="grid min-h-svh lg:grid-cols-2">
      <section className="flex flex-col p-6 md:p-10">
        <div className="flex items-center justify-between">
          <Link href="/dashboard" className="flex items-center gap-2 text-sm font-semibold">
            <img src="/logo.svg" alt="RoamNet logo" className="size-8 rounded-lg" />
            <span>roamnet</span>
          </Link>
          <Button variant="ghost" size="sm" render={<Link href="/dashboard" />}>
            <ArrowLeft /> Back
          </Button>
        </div>

        <div className="flex flex-1 items-center justify-center py-10">
          <div className="w-full max-w-sm">
            <div className="mb-6 text-center">
              <h1 className="text-2xl font-bold tracking-tight">Login</h1>
            </div>

            {clerkConfigured ? (
              <>
                <ClerkLoading>
                  <div className="space-y-4 rounded-lg border border-[#dfe3e8] bg-card p-6 shadow-sm">
                    <div className="space-y-2 text-center">
                      <Skeleton className="mx-auto h-5 w-36" />
                      <Skeleton className="mx-auto h-4 w-52" />
                    </div>
                    <Skeleton className="h-10 w-full rounded-md" />
                    <Skeleton className="mx-auto h-3 w-8" />
                    <div className="space-y-2">
                      <Skeleton className="h-4 w-32" />
                      <Skeleton className="h-10 w-full rounded-md" />
                    </div>
                    <Skeleton className="h-10 w-full rounded-md" />
                  </div>
                </ClerkLoading>
                <ClerkLoaded>
                  <SignIn path="/login" routing="path" />
                </ClerkLoaded>
              </>
            ) : (
              <div className="space-y-4">
                <Alert>
                  <AlertTitle>Clerk is not configured</AlertTitle>
                  <AlertDescription>
                    Add the Clerk environment variables to enable sign-in.
                  </AlertDescription>
                </Alert>
                <Button className="w-full" render={<Link href="/dashboard" />}>
                  Continue
                </Button>
              </div>
            )}
          </div>
        </div>
      </section>

      <aside className="relative hidden overflow-hidden bg-slate-950 lg:block" aria-label="RoamNet network illustration">
        <img
          src="/login-hero.svg"
          alt="RoamNet network connectivity illustration"
          className="h-full w-full object-cover"
        />
      </aside>
    </main>
  );
}
