"use client";

import Link from "next/link";
import { usePathname } from "next/navigation";
import { Activity, Bell, ChevronDown, Command, CreditCard, Gauge, Globe2, Menu, RadioTower, Search, Settings2, Ticket, Users, Wifi, X } from "lucide-react";
import { useState } from "react";
import { apiMode } from "@/services";
import { cn } from "@/lib/utils";
import { Button } from "@/components/ui/button";

const links = [
  { href: "/dashboard", label: "Overview", icon: Gauge },
  { href: "/users", label: "Users", icon: Users, count: "1,284" },
  { href: "/vouchers", label: "Vouchers", icon: Ticket },
  { href: "/subscriptions", label: "Plans & billing", icon: CreditCard },
  { href: "/routers", label: "Routers", icon: RadioTower, alert: true },
  { href: "/sessions", label: "Live sessions", icon: Activity },
];

function Sidebar({ close }: { close?: () => void }) {
  const pathname = usePathname();
  return <aside className="flex h-full w-[232px] flex-col border-r border-[#e5e5e0] bg-[#fbfaf7]">
    <Link href="/dashboard" onClick={close} className="flex h-[66px] items-center gap-2.5 border-b border-[#e8e7e2] px-5">
      <span className="grid h-8 w-8 place-items-center rounded-lg bg-[#244ab9] text-white"><Wifi className="h-[17px] w-[17px]" /></span>
      <span><span className="block text-[14px] font-bold tracking-[-.03em] text-[#20293b]">roamnet</span><span className="block text-[9px] font-semibold uppercase tracking-[.14em] text-[#9097a5]">Control plane</span></span>
    </Link>
    <div className="px-3 pt-5">
      <p className="px-2 pb-2 text-[9px] font-bold uppercase tracking-[.13em] text-[#989eaa]">Workspace</p>
      <button className="flex w-full items-center gap-2.5 rounded-md border border-[#e7e7e4] bg-white px-2.5 py-2 text-left shadow-sm hover:border-[#d1d6e0]">
        <span className="grid h-7 w-7 place-items-center rounded bg-[#eff2f8] text-[10px] font-bold text-[#3d568f]">RN</span>
        <span className="min-w-0 flex-1"><span className="block truncate text-[11px] font-semibold text-[#2e3647]">RoamNet Operations</span><span className="block text-[10px] text-[#8d94a1]">Admin workspace</span></span><ChevronDown className="h-3.5 w-3.5 text-[#8b93a1]" />
      </button>
    </div>
    <nav className="flex-1 px-3 pt-5" aria-label="Main navigation">
      <p className="px-2 pb-2 text-[9px] font-bold uppercase tracking-[.13em] text-[#989eaa]">Operations</p>
      <div className="space-y-0.5">{links.map(({ href, label, icon: Icon, count, alert }) => {
        const active = pathname === href || (href !== "/dashboard" && pathname.startsWith(`${href}/`));
        return <Link key={href} href={href} onClick={close} className={cn("group flex h-9 items-center gap-2.5 rounded-md px-2.5 text-[11px] font-medium transition-colors", active ? "bg-[#e9eefc] text-[#284da9]" : "text-[#5d6676] hover:bg-[#f1f0ec] hover:text-[#20293b]")}>
          <Icon className={cn("h-[15px] w-[15px]", active ? "text-[#3156c8]" : "text-[#838b99]")} /><span className="flex-1">{label}</span>{count && <span className="text-[9px] text-[#9299a5]">{count}</span>}{alert && <span className="h-1.5 w-1.5 rounded-full bg-amber-500" />}
        </Link>;
      })}</div>
      <p className="px-2 pb-2 pt-6 text-[9px] font-bold uppercase tracking-[.13em] text-[#989eaa]">System</p>
      <Link href="/settings" onClick={close} className={cn("flex h-9 items-center gap-2.5 rounded-md px-2.5 text-[11px] font-medium", pathname === "/settings" ? "bg-[#e9eefc] text-[#284da9]" : "text-[#5d6676] hover:bg-[#f1f0ec]")}><Settings2 className="h-[15px] w-[15px]" />Settings</Link>
    </nav>
    <div className="mx-3 mb-3 rounded-md border border-[#e6e5e0] bg-white p-3">
      <div className="mb-2 flex items-center justify-between"><span className="text-[10px] font-semibold text-[#424b5d]">Lab environment</span><span className="flex items-center gap-1 text-[9px] font-semibold text-emerald-700"><span className="h-1.5 w-1.5 rounded-full bg-emerald-500" />Healthy</span></div>
      <div className="space-y-1.5 font-mono text-[9px] text-[#78808e]"><div className="flex justify-between"><span>CHR gateway</span><span>10.99.0.2</span></div><div className="flex justify-between"><span>API</span><span>10.99.3.12</span></div></div>
      <div className="mt-2 border-t border-[#eeede9] pt-2 text-[9px] text-[#9299a5]">Internal network only</div>
    </div>
    <div className="flex h-[58px] items-center gap-2.5 border-t border-[#e8e7e2] px-4">
      <span className="grid h-7 w-7 place-items-center rounded-full bg-[#dfe8ff] text-[10px] font-bold text-[#3156c8]">JD</span><span className="flex-1"><span className="block text-[10px] font-semibold text-[#333c4d]">Jordan Davis</span><span className="block text-[9px] text-[#969daa]">Super admin</span></span><button aria-label="Account options"><ChevronDown className="h-3.5 w-3.5 text-[#8d94a1]" /></button>
    </div>
  </aside>;
}

export function ConsoleShell({ children }: { children: React.ReactNode }) {
  const pathname = usePathname();
  const [menuOpen, setMenuOpen] = useState(false);
  if (pathname === "/login") return <>{children}</>;
  const title = links.find((link) => pathname === link.href)?.label ?? (pathname === "/settings" ? "Settings" : "Overview");
  return <div className="min-h-screen md:flex">
    <div className="fixed inset-y-0 left-0 z-30 hidden md:block"><Sidebar /></div>
    {menuOpen && <div className="fixed inset-0 z-50 md:hidden"><button className="absolute inset-0 bg-slate-950/30" aria-label="Close navigation" onClick={() => setMenuOpen(false)} /><div className="relative h-full w-[260px]"><button className="absolute right-2 top-4 z-10 rounded p-1 text-slate-500" aria-label="Close navigation" onClick={() => setMenuOpen(false)}><X className="h-4 w-4" /></button><Sidebar close={() => setMenuOpen(false)} /></div></div>}
    <div className="min-w-0 flex-1 md:ml-[232px]">
      <header className="sticky top-0 z-20 flex h-[58px] items-center gap-3 border-b border-[#e5e5e0] bg-[#fbfaf7]/95 px-4 backdrop-blur md:px-7">
        <Button className="h-8 w-8 px-0 md:hidden" aria-label="Open navigation" onClick={() => setMenuOpen(true)}><Menu className="h-4 w-4" /></Button>
        <div className="hidden items-center gap-2 text-[10px] text-[#959ba7] sm:flex"><Globe2 className="h-3.5 w-3.5" /><span>RoamNet Operations</span><span>/</span><span className="font-semibold text-[#475163]">{title}</span></div>
        <div className="relative ml-auto hidden w-[210px] sm:block"><Search className="absolute left-2.5 top-1/2 h-3.5 w-3.5 -translate-y-1/2 text-[#98a0ac]" /><input aria-label="Search" placeholder="Search anything..." className="h-8 w-full rounded-md border border-[#e2e3e5] bg-white pl-8 pr-10 text-[10px] placeholder:text-[#9ca3af] focus:border-[#8097dc] focus:outline-none" /><kbd className="absolute right-2 top-1/2 -translate-y-1/2 rounded border border-[#e5e7eb] px-1 text-[9px] text-[#9299a5]"><Command className="inline h-2.5 w-2.5" /> K</kbd></div>
        <div className="flex items-center gap-2"><span className={cn("rounded border px-1.5 py-1 text-[9px] font-bold uppercase tracking-[.07em]", apiMode === "mock" ? "border-amber-200 bg-amber-50 text-amber-800" : "border-emerald-200 bg-emerald-50 text-emerald-800")}>{apiMode === "mock" ? "Mock data" : "Live API"}</span><button className="relative grid h-8 w-8 place-items-center rounded-md text-[#707989] hover:bg-slate-100" aria-label="Notifications"><Bell className="h-4 w-4" /><span className="absolute right-[7px] top-[6px] h-1.5 w-1.5 rounded-full bg-[#3156c8] ring-2 ring-[#fbfaf7]" /></button></div>
      </header>
      <main className="mx-auto max-w-[1500px] px-4 pb-10 pt-6 md:px-7 md:pt-7">{!(process.env.NEXT_PUBLIC_CLERK_PUBLISHABLE_KEY && process.env.CLERK_SECRET_KEY) && <div className="mb-4 flex items-center gap-2 rounded-md border border-amber-200 bg-amber-50 px-3 py-2 text-[10px] text-amber-900"><span className="h-1.5 w-1.5 rounded-full bg-amber-500" /><strong>Demo mode</strong><span className="text-amber-800/80">— Clerk keys are not configured. Changes use local mock data.</span></div>}{children}</main>
      <footer className="flex flex-wrap items-center justify-between gap-2 border-t border-[#e9e8e3] px-4 py-4 text-[9px] text-[#949ba7] md:px-7"><span>RoamNet Control Plane <span className="px-1">·</span> v1.8.2</span><span>Network status <span className="ml-1 inline-flex items-center gap-1 font-semibold text-emerald-700"><span className="h-1.5 w-1.5 rounded-full bg-emerald-500" />Operational</span></span></footer>
    </div>
  </div>;
}
