"use client";

import Link from "next/link";
import { UserButton } from "@clerk/nextjs";
import { usePathname, useRouter } from "next/navigation";
import { useEffect, useState } from "react";
import { Activity, Bell, ChevronDown, Command, CreditCard, Gauge, Globe2, Menu, RadioTower, Search, Settings2, Ticket, Users, Wifi } from "lucide-react";
import { apiMode } from "@/services";
import { cn } from "@/lib/utils";
import { Alert, AlertDescription } from "@/components/ui/alert";
import { Avatar, AvatarFallback } from "@/components/ui/avatar";
import { Badge } from "@/components/ui/badge";
import { Button } from "@/components/ui/button";
import { Card, CardContent } from "@/components/ui/card";
import { DropdownMenu, DropdownMenuContent, DropdownMenuItem, DropdownMenuLabel, DropdownMenuSeparator, DropdownMenuTrigger } from "@/components/ui/dropdown-menu";
import { Input } from "@/components/ui/input";
import { Separator } from "@/components/ui/separator";
import { Sheet, SheetContent, SheetDescription, SheetHeader, SheetTitle, SheetTrigger } from "@/components/ui/sheet";
import { Tooltip, TooltipContent, TooltipTrigger } from "@/components/ui/tooltip";

const links = [
  { href: "/dashboard", label: "Overview", icon: Gauge },
  { href: "/users", label: "Users", icon: Users, count: "1,284" },
  { href: "/vouchers", label: "Vouchers", icon: Ticket },
  { href: "/subscriptions", label: "Plans & billing", icon: CreditCard },
  { href: "/routers", label: "Routers", icon: RadioTower, alert: true },
  { href: "/sessions", label: "Live sessions", icon: Activity },
];

function Brand() {
  return (
    <Link href="/dashboard" className="flex h-16 items-center gap-3 px-5">
      <span className="grid size-9 place-items-center rounded-xl bg-primary text-primary-foreground"><Wifi className="size-[18px]" /></span>
      <span><span className="block text-sm font-bold tracking-tight">roamnet</span><span className="block text-[10px] font-medium uppercase tracking-[.15em] text-muted-foreground">Control plane</span></span>
    </Link>
  );
}

function Sidebar({ close }: { close?: () => void }) {
  const pathname = usePathname();
  return (
    <aside className="flex h-full flex-col border-r bg-sidebar text-sidebar-foreground">
      <Brand />
      <Separator />
      <div className="px-3 pt-5">
        <p className="mb-2 px-2 text-[10px] font-semibold uppercase tracking-[.12em] text-muted-foreground">Workspace</p>
        <Button variant="outline" className="h-auto w-full justify-start gap-2.5 py-2 text-left">
          <span className="grid size-7 place-items-center rounded-md bg-muted text-[10px] font-bold">RN</span>
          <span className="min-w-0 flex-1"><span className="block truncate text-xs">RoamNet Operations</span><span className="block text-[10px] font-normal text-muted-foreground">Admin workspace</span></span>
          <ChevronDown className="size-4 text-muted-foreground" />
        </Button>
      </div>
      <nav className="flex-1 px-3 pt-5" aria-label="Main navigation">
        <p className="mb-2 px-2 text-[10px] font-semibold uppercase tracking-[.12em] text-muted-foreground">Operations</p>
        <div className="space-y-1">{links.map(({ href, label, icon: Icon, count, alert }) => {
          const active = pathname === href || (href !== "/dashboard" && pathname.startsWith(`${href}/`));
          return <Link key={href} href={href} onClick={close} aria-current={active ? "page" : undefined} className={cn("flex h-9 items-center gap-2.5 rounded-lg px-2.5 text-sm font-medium transition-colors", active ? "bg-sidebar-accent text-sidebar-accent-foreground" : "text-muted-foreground hover:bg-sidebar-accent hover:text-sidebar-accent-foreground")}>
            <Icon className="size-4" /><span className="flex-1">{label}</span>{count && <span className="text-[10px] text-muted-foreground">{count}</span>}{alert && <span className="size-1.5 rounded-full bg-amber-500" />}
          </Link>;
        })}</div>
        <p className="mb-2 mt-7 px-2 text-[10px] font-semibold uppercase tracking-[.12em] text-muted-foreground">System</p>
        <Link href="/settings" onClick={close} aria-current={pathname === "/settings" ? "page" : undefined} className={cn("flex h-9 items-center gap-2.5 rounded-lg px-2.5 text-sm font-medium", pathname === "/settings" ? "bg-sidebar-accent text-sidebar-accent-foreground" : "text-muted-foreground hover:bg-sidebar-accent hover:text-sidebar-accent-foreground")}><Settings2 className="size-4" />Settings</Link>
      </nav>
      <Card size="sm" className="mx-3 mb-3 bg-background">
        <CardContent className="space-y-2.5 pt-3">
          <div className="flex items-center justify-between text-xs font-medium"><span>Lab environment</span><Badge variant="secondary" className="h-5 gap-1 text-[10px]"><span className="size-1.5 rounded-full bg-emerald-500" />Healthy</Badge></div>
          <div className="space-y-1 font-mono text-[10px] text-muted-foreground"><div className="flex justify-between"><span>CHR gateway</span><span>10.99.0.2</span></div><div className="flex justify-between"><span>API</span><span>10.99.3.12</span></div></div>
          <Separator /><p className="text-[10px] text-muted-foreground">Internal network only</p>
        </CardContent>
      </Card>
      <Separator />
      {process.env.NEXT_PUBLIC_CLERK_PUBLISHABLE_KEY ? (
        <div className="flex h-[62px] items-center gap-2.5 px-4"><UserButton /><span className="flex-1 text-left"><span className="block text-xs font-semibold">Operator account</span><span className="block text-[10px] text-muted-foreground">Signed in</span></span></div>
      ) : (
        <DropdownMenu>
          <DropdownMenuTrigger render={<Button variant="ghost" className="h-[62px] justify-start gap-2.5 rounded-none px-4" />}>
            <Avatar size="sm"><AvatarFallback className="bg-accent text-accent-foreground">OP</AvatarFallback></Avatar>
            <span className="flex-1 text-left"><span className="block text-xs font-semibold">Operator account</span><span className="block text-[10px] text-muted-foreground">Local access</span></span><ChevronDown className="size-4 text-muted-foreground" />
          </DropdownMenuTrigger>
          <DropdownMenuContent align="end" className="w-52">
            <DropdownMenuLabel>Operator access</DropdownMenuLabel><DropdownMenuSeparator />
            <DropdownMenuItem render={<Link href="/settings" />}>Account settings</DropdownMenuItem>
            <DropdownMenuItem render={<Link href="/login" />}>Sign-in options</DropdownMenuItem>
          </DropdownMenuContent>
        </DropdownMenu>
      )}
    </aside>
  );
}

export function ConsoleShell({ children }: { children: React.ReactNode }) {
  const pathname = usePathname();
  const router = useRouter();
  const [authenticated, setAuthenticated] = useState(false);
  useEffect(() => {
    const token = sessionStorage.getItem("roamnet_access_token");
    if (token) setAuthenticated(true);
    else if (pathname !== "/login") router.replace("/login");
  }, [pathname, router]);
  if (pathname === "/login") return <>{children}</>;
  if (!authenticated) return <main className="grid min-h-screen place-items-center text-sm text-muted-foreground">Checking operator session…</main>;
  const title = links.find((link) => pathname === link.href)?.label ?? (pathname === "/settings" ? "Settings" : "Overview");

  return (
    <div className="min-h-screen md:flex">
      <div className="fixed inset-y-0 left-0 z-30 hidden w-[248px] md:block"><Sidebar /></div>
      <div className="min-w-0 flex-1 md:ml-[248px]">
        <header className="sticky top-0 z-20 flex h-14 items-center gap-3 border-b bg-background/95 px-4 backdrop-blur md:px-7">
          <Sheet>
            <SheetTrigger render={<Button variant="outline" size="icon" className="md:hidden" aria-label="Open navigation" />}><Menu /></SheetTrigger>
            <SheetContent side="left" showCloseButton={false} className="w-[min(85vw,248px)] gap-0 border-r p-0">
              <SheetHeader className="sr-only"><SheetTitle>Navigation</SheetTitle><SheetDescription>Move between operations areas.</SheetDescription></SheetHeader>
              <Sidebar />
            </SheetContent>
          </Sheet>
          <div className="hidden items-center gap-2 text-xs text-muted-foreground sm:flex"><Globe2 className="size-3.5" /><span>RoamNet Operations</span><span>/</span><span className="font-medium text-foreground">{title}</span></div>
          <div className="relative ml-auto hidden w-[240px] sm:block"><Search className="absolute left-2.5 top-1/2 size-4 -translate-y-1/2 text-muted-foreground" /><Input aria-label="Search" placeholder="Search anything..." className="h-8 pl-8 pr-10 text-xs" /><kbd className="absolute right-2 top-1/2 -translate-y-1/2 rounded border bg-muted px-1 text-[10px] text-muted-foreground"><Command className="inline size-2.5" /> K</kbd></div>
          <div className="flex items-center gap-2">
            <Badge variant={apiMode === "local" ? "outline" : "secondary"} className="gap-1.5 text-[10px]">{apiMode === "local" ? "Local fallback" : "REST API"}</Badge>
            <Button size="sm" variant="outline" onClick={() => { sessionStorage.removeItem("roamnet_access_token"); sessionStorage.removeItem("roamnet_refresh_token"); setAuthenticated(false); router.replace("/login"); }}>Sign out</Button>
            <Tooltip><TooltipTrigger render={<Button variant="ghost" size="icon" className="relative" aria-label="Notifications" />}><Bell /><span className="absolute right-2 top-2 size-1.5 rounded-full bg-primary ring-2 ring-background" /></TooltipTrigger><TooltipContent>Notifications</TooltipContent></Tooltip>
          </div>
        </header>
        <main className="mx-auto min-h-[calc(100vh-7rem)] max-w-[1500px] px-4 pb-10 pt-6 md:px-7 md:pt-7">
          {children}
        </main>
        <footer className="flex flex-wrap items-center justify-between gap-2 border-t px-4 py-4 text-[10px] text-muted-foreground md:px-7"><span>RoamNet Control Plane <span className="px-1">·</span> v1.8.2</span><span>Network status <Badge variant="secondary" className="ml-1 gap-1.5 text-[10px]"><span className="size-1.5 rounded-full bg-emerald-500" />Operational</Badge></span></footer>
      </div>
    </div>
  );
}
