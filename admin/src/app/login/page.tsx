"use client";

import { useState } from "react";
import { useRouter } from "next/navigation";
import { Eye, EyeOff, Loader2 } from "lucide-react";
import { notifyError, notifySuccess } from "@/lib/notify";

export default function LoginPage() {
  const router = useRouter();
  const [email, setEmail] = useState("");
  const [password, setPassword] = useState("");
  const [showPassword, setShowPassword] = useState(false);
  const [error, setError] = useState("");
  const [busy, setBusy] = useState(false);

  async function submit(event: React.FormEvent<HTMLFormElement>) {
    event.preventDefault();
    setBusy(true);
    setError("");
    try {
      const response = await fetch("/backend/auth/login", {
        method: "POST",
        headers: { "Content-Type": "application/json" },
        body: JSON.stringify({ email, password }),
      });
      const result = await response.json();
      if (!response.ok) {
        throw new Error(result.error ?? "Sign-in failed");
      }
      sessionStorage.setItem("roamnet_access_token", result.access_token);
      sessionStorage.setItem("roamnet_refresh_token", result.refresh_token);
      notifySuccess("Signed in", "Opening your Roamnet Control Plane…");
      router.replace("/overview");
    } catch (cause) {
      const message =
        cause instanceof Error ? cause.message : "Sign-in failed";
      setError(message);
      notifyError("Could not sign in", message);
    } finally {
      setBusy(false);
    }
  }

  return (
    <main className="relative flex min-h-svh w-full overflow-hidden bg-[#F2ECF1]">
      {/* Full-viewport 3D operator desk illustration in Ubuntu colors */}
      <img
        src="/ubuntu-login-scene.jpg"
        alt="Roamnet operator at desk"
        className="pointer-events-none absolute inset-0 hidden h-full w-full object-cover object-left md:block"
      />

      {/* Right-aligned floating white sign-in card filling the right side cleanly */}
      <div className="relative z-10 flex min-h-svh w-full items-center justify-center p-6 sm:p-10 md:ml-auto md:w-[46%] md:justify-center lg:pr-16">
        <div className="w-full max-w-[440px] rounded-[24px] bg-white px-8 py-12 shadow-xl sm:px-11 sm:py-14">
          {/* Brand mark */}
          <div className="mb-8 flex items-center justify-center gap-3">
            <img
              src="/roamnet-logo.jpg"
              alt="Roamnet logo"
              className="size-10 rounded-lg object-contain"
            />
            <span className="text-xl font-semibold tracking-tight text-[#111111]">
              roamnet
            </span>
          </div>

          <h1 className="mb-8 text-center text-3xl font-medium tracking-tight text-[#111111]">
            Operator
            <br />
            sign in
          </h1>

          <form onSubmit={submit} className="space-y-4">
            <div>
              <input
                type="email"
                required
                autoComplete="username"
                placeholder="Email address"
                aria-label="Email address"
                value={email}
                onChange={(e) => setEmail(e.target.value)}
                disabled={busy}
                className="h-12 w-full rounded-full border border-[#D9D9D9] bg-white px-5 text-sm text-[#111111] placeholder:text-[#8E8A86] focus:border-[#77216F] focus:outline-none focus:ring-2 focus:ring-[#77216F]/20 disabled:opacity-60"
              />
            </div>

            <div className="relative">
              <input
                type={showPassword ? "text" : "password"}
                required
                autoComplete="current-password"
                placeholder="Password"
                aria-label="Password"
                value={password}
                onChange={(e) => setPassword(e.target.value)}
                disabled={busy}
                className="h-12 w-full rounded-full border border-[#D9D9D9] bg-white pl-5 pr-12 text-sm text-[#111111] placeholder:text-[#8E8A86] focus:border-[#77216F] focus:outline-none focus:ring-2 focus:ring-[#77216F]/20 disabled:opacity-60"
              />
              <button
                type="button"
                onClick={() => setShowPassword((prev) => !prev)}
                aria-label={showPassword ? "Hide password" : "Show password"}
                className="absolute right-4 top-1/2 -translate-y-1/2 text-[#757575] hover:text-[#111111]"
              >
                {showPassword ? (
                  <EyeOff className="size-4" />
                ) : (
                  <Eye className="size-4" />
                )}
              </button>
            </div>

            {error && (
              <p
                role="alert"
                className="rounded-xl border border-[#C7162B]/30 bg-[#C7162B]/5 px-4 py-2.5 text-center text-xs font-medium text-[#C7162B]"
              >
                {error}
              </p>
            )}

            <button
              type="submit"
              disabled={busy}
              className="flex h-12 w-full items-center justify-center gap-2 rounded-full bg-[#E95420] px-6 text-sm font-medium text-white transition-colors hover:bg-[#D14718] focus:outline-none focus:ring-2 focus:ring-[#E95420]/40 disabled:opacity-60"
            >
              {busy && <Loader2 className="size-4 animate-spin" />}
              {busy ? "Signing in…" : "Sign in"}
            </button>
          </form>

          <div className="my-7 flex items-center gap-3">
            <div className="h-px flex-1 bg-[#E5E5E5]" />
            <span className="text-xs text-[#757575]">
              Ubuntu NOC Control Plane
            </span>
            <div className="h-px flex-1 bg-[#E5E5E5]" />
          </div>

          <p className="text-center text-xs leading-relaxed text-[#666666]">
            Distributed MikroTik WireGuard exit-node management.
            <br />
            Authorized operators only.
          </p>
        </div>
      </div>
    </main>
  );
}
