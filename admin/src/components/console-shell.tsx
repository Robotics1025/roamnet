"use client";

import Link from "next/link";
import { usePathname, useRouter } from "next/navigation";
import { createContext, useContext, useEffect, useMemo, useState } from "react";
import { useTheme } from "next-themes";
import { Icon } from "@iconify/react";
import { Activity, AlertTriangle, Check, CheckCircle2, Command, PanelLeftClose, PanelLeftOpen, Search, WifiOff, X } from "lucide-react";
import { Dialog as D } from "@base-ui/react/dialog";
import { Tooltip, TooltipContent, TooltipTrigger } from "@/components/ui/tooltip";
import { usePlans, useRouters, useSessions, useUsers } from "@/hooks/use-api";
import { notifyError, notifySuccess, sendSystemPush } from "@/lib/notify";
import { apiMode } from "@/services";

const NAV = [
  { href: "/overview", label: "Overview", icon: "solar:home-smile-angle-bold-duotone" },
  { href: "/routers", label: "Exit Nodes", icon: "solar:server-square-bold-duotone" },
  { href: "/sessions", label: "Active Tunnels", icon: "solar:shield-network-bold-duotone" },
  { href: "/bundles", label: "Plans", icon: "solar:box-minimalistic-bold-duotone" },
  { href: "/customers", label: "Customers", icon: "solar:users-group-rounded-bold-duotone" },
  { href: "/income", label: "Income", icon: "solar:wallet-money-bold-duotone" },
];

const SearchContext = createContext("");
/** Current global search query (lower-cased) from the top bar. */
export const useSearch = () => useContext(SearchContext);

function decodeAccessClaims(): { sub?: string; role?: string; exp?: number } | null {
  if (typeof window === "undefined") return null;
  const token = window.sessionStorage.getItem("roamnet_access_token");
  if (!token) return null;
  try {
    const payload = token.split(".")[1];
    if (!payload) return null;
    const base64 = payload.replace(/-/g, "+").replace(/_/g, "/");
    return JSON.parse(atob(base64)) as { sub?: string; role?: string; exp?: number };
  } catch {
    return null;
  }
}

function RailLink({ href, label, active, children }: { href: string; label: string; active: boolean; children: React.ReactNode }) {
  return (
    <Tooltip>
      <TooltipTrigger render={<Link href={href} aria-label={label} className={`round ${active ? "on" : ""}`} />}>{children}</TooltipTrigger>
      <TooltipContent side="right">{label}</TooltipContent>
    </Tooltip>
  );
}

export function ConsoleShell({ children }: { children: React.ReactNode }) {
  const pathname = usePathname();
  const router = useRouter();
  const [query, setQuery] = useState("");
  const [paletteOpen, setPaletteOpen] = useState(false);
  const [paletteQuery, setPaletteQuery] = useState("");
  const [selectedIdx, setSelectedIdx] = useState(0);
  const [settingsOpen, setSettingsOpen] = useState(false);
  const [sidebarExpanded, setSidebarExpanded] = useState(false);
  const [avatarUrl, setAvatarUrl] = useState("/avatar.svg");
  const [notifTab, setNotifTab] = useState<"all" | "unread">("all");
  const { resolvedTheme, setTheme } = useTheme();
  const [mounted, setMounted] = useState(false);
  const [menu, setMenu] = useState<"notifications" | "profile" | null>(null);
  const [readIds, setReadIds] = useState<string[]>([]);
  const [pushState, setPushState] = useState<"unsupported" | NotificationPermission>("default");
  const pushedIdsRef = useRefSet();

  const isAuthPage = pathname.startsWith("/login") || pathname.startsWith("/sign-");
  const routers = useRouters();
  const sessions = useSessions();
  const users = useUsers();
  const plans = usePlans();

  useEffect(() => {
    setMounted(true);
    if (typeof window !== "undefined") {
      if ("Notification" in window) {
        setPushState(Notification.permission);
      } else {
        setPushState("unsupported");
      }
      setSidebarExpanded(window.localStorage.getItem("roamnet_sidebar_expanded") === "1");
      const savedAvatar = window.localStorage.getItem("roamnet_operator_avatar");
      if (savedAvatar) setAvatarUrl(savedAvatar);
      const syncSidebar = () => setSidebarExpanded(window.localStorage.getItem("roamnet_sidebar_expanded") === "1");
      const syncAvatar = () => setAvatarUrl(window.localStorage.getItem("roamnet_operator_avatar") || "/avatar.svg");
      window.addEventListener("roamnet:sidebar-toggle", syncSidebar);
      window.addEventListener("roamnet:avatar-updated", syncAvatar);
      return () => {
        window.removeEventListener("roamnet:sidebar-toggle", syncSidebar);
        window.removeEventListener("roamnet:avatar-updated", syncAvatar);
      };
    }
  }, []);

  useEffect(() => {
    if (isAuthPage) return;
    const onKeyDown = (e: KeyboardEvent) => {
      if ((e.ctrlKey || e.metaKey) && e.key.toLowerCase() === "k") {
        e.preventDefault();
        setMenu(null);
        setPaletteQuery("");
        setSelectedIdx(0);
        setPaletteOpen((open) => !open);
      }
    };
    window.addEventListener("keydown", onKeyDown);
    return () => window.removeEventListener("keydown", onKeyDown);
  }, [isAuthPage]);

  const claims = useMemo(() => (mounted ? decodeAccessClaims() : null), [mounted, pathname]);
  const operator = useMemo(() => {
    const list = users.data ?? [];
    return (claims?.sub && list.find((u) => u.id === claims.sub)) || list[0] || null;
  }, [claims, users.data]);

  const notifications = useMemo(() => {
    const items: { id: string; title: string; detail: string; href: string; kind: "bad" | "warn" | "ok" }[] = [];
    for (const r of routers.data ?? []) {
      if (r.status === "offline") {
        items.push({ id: `r-${r.id}`, title: `${r.name} is offline`, detail: `${r.site} · ${r.heartbeat}`, href: "/routers", kind: "bad" });
      } else if (r.status === "warning") {
        items.push({ id: `r-${r.id}`, title: `${r.name} needs attention`, detail: `${r.site} · ${r.heartbeat}`, href: "/routers", kind: "warn" });
      }
    }
    const activeCount = (sessions.data ?? []).length;
    if (activeCount > 0) {
      items.push({ id: `ses-${activeCount}`, title: `${activeCount} active tunnel${activeCount === 1 ? "" : "s"}`, detail: "Carrying live WireGuard traffic", href: "/sessions", kind: "ok" });
    }
    return items;
  }, [routers.data, sessions.data]);

  const unreadList = useMemo(() => notifications.filter((n) => !readIds.includes(n.id)), [notifications, readIds]);
  const visibleNotifs = notifTab === "unread" ? unreadList : notifications;

  useEffect(() => {
    if (isAuthPage || pushState !== "granted") return;
    for (const n of notifications) {
      if (!pushedIdsRef.has(n.id)) {
        pushedIdsRef.add(n.id);
        sendSystemPush(n.title, n.detail);
      }
    }
  }, [isAuthPage, notifications, pushState, pushedIdsRef]);

  const searchResults = useMemo(() => {
    const q = paletteQuery.trim().toLowerCase();
    if (!q) return [];
    const entries: { id: string; label: string; group: string; sub: string; run: () => void }[] = [
      ...NAV.map((n) => ({
        id: `nav-${n.href}`,
        label: n.label,
        group: "Pages",
        sub: n.href,
        run: () => router.push(n.href),
      })),
      ...(routers.data ?? []).map((r) => ({
        id: `rtr-${r.id}`,
        label: r.name,
        group: "Exit Nodes",
        sub: `${r.site} · ${r.address} · ${r.status}`,
        run: () => { setQuery(r.name); router.push("/routers"); },
      })),
      ...(plans.data ?? []).map((p) => ({
        id: `pln-${p.id}`,
        label: p.name,
        group: "Data Bundles",
        sub: `${p.price} · ${p.allowance} · ${p.period}`,
        run: () => router.push("/bundles"),
      })),
      ...(users.data ?? []).map((u) => ({
        id: `usr-${u.id}`,
        label: u.name,
        group: "Customers",
        sub: u.email,
        run: () => { setQuery(u.email); router.push("/customers"); },
      })),
      ...(sessions.data ?? []).map((s) => ({
        id: `ses-${s.id}`,
        label: s.user,
        group: "Active Tunnels",
        sub: `${s.router} · ${s.ip}`,
        run: () => { setQuery(s.user); router.push("/sessions"); },
      })),
    ];
    return entries.filter((e) => `${e.label} ${e.group} ${e.sub}`.toLowerCase().includes(q)).slice(0, 10);
  }, [paletteQuery, plans.data, router, routers.data, sessions.data, users.data]);

  async function enablePushNotifications() {
    if (typeof window === "undefined" || !("Notification" in window)) {
      notifyError("Not supported", "This browser does not support system push notifications.");
      return;
    }
    const perm = await Notification.requestPermission();
    setPushState(perm);
    if (perm === "granted") {
      notifySuccess("Push notifications enabled", "You will receive system alerts for router and tunnel events.");
      sendSystemPush("Roamnet alerts enabled", "System push notifications are active.");
    } else {
      notifyError("Push notifications blocked", "Allow notifications in your browser site settings to receive system alerts.");
    }
  }

  if (isAuthPage) return <>{children}</>;

  const isDark = !mounted || resolvedTheme !== "light";
  const title =
    pathname === "/routers/new"
      ? "Add Exit Router"
      : pathname.endsWith("/script") && pathname.startsWith("/routers/")
        ? "Onboarding Script"
        : pathname.startsWith("/routers/")
          ? "Router Details"
          : pathname.startsWith("/customers/")
            ? "Customer Details"
            : NAV.find((n) => pathname.startsWith(n.href))?.label ??
              (pathname.startsWith("/profile") ? "Profile" : pathname.startsWith("/settings") ? "Console Settings" : pathname.startsWith("/help") ? "Help" : "Roamnet");

  function signOut() {
    setMenu(null);
    sessionStorage.removeItem("roamnet_access_token");
    sessionStorage.removeItem("roamnet_refresh_token");
    router.replace("/login");
  }

  function toggleSidebar() {
    const next = !sidebarExpanded;
    setSidebarExpanded(next);
    window.localStorage.setItem("roamnet_sidebar_expanded", next ? "1" : "0");
  }

  return (
    <div className="console-frame">
      <div className={`console-app ${sidebarExpanded ? "expanded" : ""}`}>
        <nav className="rail" aria-label="Main">
          <div className="rail-head">
            <img src="/roamnet-logo.jpg" alt="Roamnet" className="rail-logo" />
            {sidebarExpanded && <span className="rail-brand">Roamnet</span>}
          </div>
          {NAV.map(({ href, label, icon }) => (
            <RailLink key={href} href={href} label={label} active={pathname.startsWith(href)}>
              <Icon icon={icon} width={22} height={22} />
              {sidebarExpanded && <span>{label}</span>}
            </RailLink>
          ))}
          <button
            type="button"
            onClick={toggleSidebar}
            aria-label={sidebarExpanded ? "Show icons only" : "Show icons and labels"}
            title={sidebarExpanded ? "Icons only" : "Icons & labels"}
            className="round bottom"
          >
            {sidebarExpanded ? <PanelLeftClose size={20} strokeWidth={1.7} /> : <PanelLeftOpen size={20} strokeWidth={1.7} />}
            {sidebarExpanded && <span>Collapse</span>}
          </button>
          <button type="button" onClick={signOut} aria-label="Sign out" title="Sign out" className="round">
            <Icon icon="solar:logout-3-bold-duotone" width={22} height={22} />
            {sidebarExpanded && <span>Sign out</span>}
          </button>
        </nav>
        <main className="grid12">
          <header className="panel s12 topbar">
            <h1 className="title">{title}</h1>
            <button
              type="button"
              id="global-search"
              className="search-trigger"
              aria-label="Open command search (Ctrl+K)"
              onClick={() => {
                setPaletteQuery("");
                setSelectedIdx(0);
                setPaletteOpen(true);
              }}
            >
              <Icon icon="solar:magnifer-bold-duotone" width={18} height={18} />
              <span>{query ? `Filtered: ${query}` : "Quick search…"}</span>
              <kbd className="kbd">Ctrl K</kbd>
            </button>
            {query && (
              <button type="button" className="btn" style={{ padding: "6px 12px", fontSize: 12 }} onClick={() => setQuery("")}>
                Clear filter
              </button>
            )}
            <button
              type="button"
              id="theme-toggle"
              className="round"
              style={{ marginLeft: "auto" }}
              onClick={() => setTheme(isDark ? "light" : "dark")}
              aria-label={isDark ? "Switch to light mode" : "Switch to dark mode"}
              title={isDark ? "Light mode" : "Dark mode"}
            >
              <Icon icon={isDark ? "solar:sun-2-bold-duotone" : "solar:moon-stars-bold-duotone"} width={21} height={21} />
            </button>

            <button
              type="button"
              className="round"
              style={{ position: "relative" }}
              aria-label="Notifications"
              aria-expanded={menu === "notifications"}
              onClick={() => setMenu("notifications")}
            >
              <Icon icon="solar:bell-bing-bold-duotone" width={21} height={21} />
              {unreadList.length > 0 && (
                <span className="notif-count" aria-label={`${unreadList.length} unread notifications`}>
                  {unreadList.length > 9 ? "9+" : unreadList.length}
                </span>
              )}
            </button>

            <button
              type="button"
              className="round"
              style={{ padding: 0, overflow: "hidden" }}
              aria-label="Operator profile"
              aria-expanded={menu === "profile"}
              onClick={() => setMenu("profile")}
            >
              <img src={avatarUrl} alt={operator?.name ?? "Operator avatar"} className="av-img" />
            </button>
          </header>
          <SearchContext.Provider value={query.trim().toLowerCase()}>{children}</SearchContext.Provider>
        </main>
      </div>

      {/* Minimal-style Slide-Over Notifications Drawer */}
      <D.Root open={menu === "notifications"} onOpenChange={(o) => !o && setMenu(null)}>
        <D.Portal>
          <D.Backdrop className="drawer-backdrop" />
          <D.Popup className="drawer" aria-label="Notifications">
            <div className="drawer-head">
              <D.Title className="h2" style={{ fontSize: 18 }}>Notifications</D.Title>
              <div style={{ display: "flex", gap: 6, alignItems: "center" }}>
                {unreadList.length > 0 && (
                  <button type="button" className="btn" style={{ padding: "5px 10px", fontSize: 12 }} onClick={() => setReadIds(notifications.map((n) => n.id))}>
                    <Check size={12} style={{ display: "inline", marginRight: 4 }} />Mark all read
                  </button>
                )}
                <D.Close className="dlg-close" aria-label="Close">
                  <X size={16} strokeWidth={1.8} />
                </D.Close>
              </div>
            </div>
            <div className="drawer-tabs">
              <button type="button" className={`drawer-tab ${notifTab === "all" ? "on" : ""}`} onClick={() => setNotifTab("all")}>
                All <span className="tag n">{notifications.length}</span>
              </button>
              <button type="button" className={`drawer-tab ${notifTab === "unread" ? "on" : ""}`} onClick={() => setNotifTab("unread")}>
                Unread <span className="tag y">{unreadList.length}</span>
              </button>
            </div>
            <div className="drawer-body">
              {visibleNotifs.length === 0 ? (
                <div style={{ padding: "40px 16px", textAlign: "center", display: "flex", flexDirection: "column", alignItems: "center", gap: 10 }}>
                  <div className="round" style={{ width: 44, height: 44, color: "var(--ok)" }}>
                    <CheckCircle2 size={20} strokeWidth={1.8} />
                  </div>
                  <div style={{ fontWeight: 600, fontSize: 15 }}>All caught up</div>
                  <div className="dim" style={{ fontSize: 13 }}>No {notifTab === "unread" ? "unread" : "active"} alerts right now.</div>
                </div>
              ) : (
                visibleNotifs.map((n) => {
                  const isUnread = !readIds.includes(n.id);
                  return (
                    <button
                      key={n.id}
                      type="button"
                      className="pop-item"
                      onClick={() => {
                        setReadIds((prev) => (prev.includes(n.id) ? prev : [...prev, n.id]));
                        setMenu(null);
                        router.push(n.href);
                      }}
                    >
                      <div
                        className="round"
                        style={{
                          width: 36,
                          height: 36,
                          color: n.kind === "bad" ? "var(--bad)" : n.kind === "warn" ? "var(--warn)" : "var(--ok)",
                        }}
                      >
                        {n.kind === "bad" ? <WifiOff size={17} strokeWidth={1.8} /> : n.kind === "warn" ? <AlertTriangle size={17} strokeWidth={1.8} /> : <Activity size={17} strokeWidth={1.8} />}
                      </div>
                      <div style={{ minWidth: 0, flex: 1 }}>
                        <div style={{ fontWeight: 500, fontSize: 14, display: "flex", alignItems: "center", justifyContent: "space-between", gap: 8 }}>
                          <span>{n.title}</span>
                          {isUnread && <span style={{ width: 8, height: 8, borderRadius: "50%", background: "var(--orange)", flex: "none" }} />}
                        </div>
                        <div className="dim" style={{ fontSize: 12, marginTop: 2 }}>{n.detail}</div>
                      </div>
                    </button>
                  );
                })
              )}
            </div>
            <div className="drawer-foot">
              <button
                type="button"
                className="btn"
                style={{ width: "100%" }}
                onClick={() => {
                  setNotifTab("all");
                  if (notifications[0]) {
                    setMenu(null);
                    router.push(notifications[0].href);
                  }
                }}
              >
                See all notifications
              </button>
            </div>
          </D.Popup>
        </D.Portal>
      </D.Root>

      {/* Minimal-style Slide-Over Account Drawer */}
      <D.Root open={menu === "profile"} onOpenChange={(o) => !o && setMenu(null)}>
        <D.Portal>
          <D.Backdrop className="drawer-backdrop" />
          <D.Popup className="drawer" aria-label="Operator profile">
            <div className="drawer-head">
              <D.Title className="h2" style={{ fontSize: 18 }}>Account</D.Title>
              <D.Close className="dlg-close" aria-label="Close">
                <X size={16} strokeWidth={1.8} />
              </D.Close>
            </div>
            <div className="drawer-body" style={{ padding: 20 }}>
              <div style={{ textAlign: "center", paddingBottom: 18, borderBottom: "1px solid var(--line)", marginBottom: 10 }}>
                <div className="av-ring">
                  <img src={avatarUrl} alt="Operator avatar" className="av-img" />
                </div>
                <div style={{ fontWeight: 600, fontSize: 17 }}>{operator?.name ?? "RoamNet Operator"}</div>
                <div className="dim" style={{ fontSize: 13, marginTop: 2 }}>{operator?.email ?? "Signed in"}</div>
              </div>
              <button type="button" className="pop-item" style={{ alignItems: "center" }} onClick={() => { setMenu(null); router.push("/overview"); }}>
                <Icon icon="solar:home-smile-angle-bold-duotone" width={19} height={19} />
                <span>Home</span>
              </button>
              <button type="button" className="pop-item" style={{ alignItems: "center" }} onClick={() => { setMenu(null); router.push("/profile"); }}>
                <Icon icon="solar:user-circle-bold-duotone" width={19} height={19} />
                <span>Profile · {claims?.role ?? "admin"}</span>
              </button>
              <button type="button" className="pop-item" style={{ alignItems: "center" }} onClick={() => { setMenu(null); router.push("/settings"); }}>
                <Icon icon="solar:settings-bold-duotone" width={19} height={19} />
                <span>Console settings</span>
              </button>
              <button type="button" className="pop-item" style={{ alignItems: "center" }} onClick={() => { setMenu(null); router.push("/help"); }}>
                <Icon icon="solar:question-circle-bold-duotone" width={19} height={19} />
                <span>Onboarding help</span>
              </button>
            </div>
            <div className="drawer-foot">
              <button type="button" className="btn fill" style={{ width: "100%" }} onClick={signOut}>
                Logout
              </button>
            </div>
          </D.Popup>
        </D.Portal>
      </D.Root>

      {/* Tailwind-style Ctrl+K Command Palette */}
      <D.Root open={paletteOpen} onOpenChange={setPaletteOpen}>
        <D.Portal>
          <D.Backdrop className="dlg-backdrop" />
          <D.Popup className="dlg" style={{ width: "min(600px, 92vw)", padding: 0, overflow: "hidden" }}>
            <div className="cmdk-bar">
              <Search size={18} className="dim" />
              <input
                autoFocus
                className="cmdk-input"
                placeholder="Search Roamnet…"
                aria-label="Command search"
                value={paletteQuery}
                onChange={(e) => {
                  setPaletteQuery(e.target.value);
                  setSelectedIdx(0);
                }}
                onKeyDown={(e) => {
                  if (e.key === "ArrowDown") {
                    e.preventDefault();
                    setSelectedIdx((i) => Math.min(searchResults.length - 1, i + 1));
                  } else if (e.key === "ArrowUp") {
                    e.preventDefault();
                    setSelectedIdx((i) => Math.max(0, i - 1));
                  } else if (e.key === "Enter" && searchResults[selectedIdx]) {
                    e.preventDefault();
                    searchResults[selectedIdx].run();
                    setPaletteOpen(false);
                  }
                }}
              />
              <D.Close className="dlg-close" aria-label="Close">
                <X size={16} strokeWidth={1.8} />
              </D.Close>
            </div>
            {paletteQuery.trim() === "" ? (
              <div className="cmdk-empty">
                <div className="cmdk-logo">
                  <Command size={24} strokeWidth={1.8} />
                </div>
                <div style={{ fontWeight: 600, fontSize: 16 }}>Search Roamnet</div>
                <div className="dim" style={{ fontSize: 13, maxWidth: 320 }}>
                  Start typing to jump to exit nodes, data bundles, customers, or active tunnels.
                </div>
              </div>
            ) : searchResults.length === 0 ? (
              <div className="cmdk-empty">
                <div className="dim" style={{ fontSize: 14 }}>No results for &ldquo;{paletteQuery}&rdquo;</div>
              </div>
            ) : (
              <div className="pop-body" style={{ padding: 10 }}>
                {searchResults.map((item, idx) => (
                  <button
                    key={item.id}
                    type="button"
                    className={`pop-item ${idx === selectedIdx ? "active" : ""}`}
                    onClick={() => {
                      item.run();
                      setPaletteOpen(false);
                    }}
                  >
                    <div style={{ minWidth: 0, flex: 1 }}>
                      <div style={{ display: "flex", justifyContent: "space-between", alignItems: "center", gap: 8 }}>
                        <span style={{ fontWeight: 500, fontSize: 14 }}>{item.label}</span>
                        <span className="tag n">{item.group}</span>
                      </div>
                      <div className="dim" style={{ fontSize: 12, marginTop: 2 }}>{item.sub}</div>
                    </div>
                  </button>
                ))}
              </div>
            )}
            <div className="cmdk-foot">
              <span>↵ Select</span>
              <span>↑↓ Navigate</span>
              <span style={{ marginLeft: "auto" }}>Esc Close</span>
            </div>
          </D.Popup>
        </D.Portal>
      </D.Root>

      {/* Console Settings Modal */}
      <D.Root open={settingsOpen} onOpenChange={setSettingsOpen}>
        <D.Portal>
          <D.Backdrop className="dlg-backdrop" />
          <D.Popup className="dlg">
            <div className="dlg-head">
              <D.Title className="h2" style={{ fontSize: 20 }}>Console settings</D.Title>
              <D.Close className="dlg-close" aria-label="Close">
                <X size={18} strokeWidth={1.8} />
              </D.Close>
            </div>
            <div className="line">
              <span>Appearance</span>
              <button type="button" className="btn" onClick={() => setTheme(isDark ? "light" : "dark")}>
                {isDark ? "Switch to light" : "Switch to dark"}
              </button>
            </div>
            <div className="line">
              <span>System push alerts</span>
              {pushState === "granted" ? (
                <span className="dim">Enabled</span>
              ) : (
                <button type="button" className="btn fill" onClick={enablePushNotifications}>Enable push</button>
              )}
            </div>
            <div className="line" style={{ borderBottom: 0 }}>
              <span>Backend connection</span>
              <span className="dim">{apiMode === "live" ? "Connected (/backend)" : "Local preview"}</span>
            </div>
          </D.Popup>
        </D.Portal>
      </D.Root>
    </div>
  );
}

function useRefSet() {
  const [set] = useState(() => new Set<string>());
  return set;
}
