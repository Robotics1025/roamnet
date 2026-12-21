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
            <ArrowLeft /> Back
          </Button>
        </div>

        <div className="flex flex-1 items-center justify-center py-10">
          <div className="w-full max-w-sm">
            <div className="mb-6 text-center">
              <h1 className="text-2xl font-bold tracking-tight">Login</h1>
            </div>

            {clerkConfigured ? (
              <SignIn path="/login" routing="path" />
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

      <aside className="hidden bg-muted lg:block" aria-label="Login image placeholder">
        <div className="flex h-full items-center justify-center">
          <span className="text-sm text-muted-foreground">Image placeholder</span>
        </div>
      </aside>
    </main>
  );
}
