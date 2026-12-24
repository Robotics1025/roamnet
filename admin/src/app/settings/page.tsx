"use client";

import Link from "next/link";
import { useEffect, useMemo, useState } from "react";
import { useRouter } from "next/navigation";
import { useTheme } from "next-themes";
import { Bell, Camera, ChevronRight, KeyRound, LogOut, Moon, PanelLeft, Server, ShieldCheck, Sun, User as UserIcon } from "lucide-react";
import { useUsers } from "@/hooks/use-api";
import { notifyError, notifySuccess, sendSystemPush } from "@/lib/notify";
import { apiMode } from "@/services";
import { Line, Panel, Tag } from "@/components/console/ui";

function decodeClaims(): { sub?: string; role?: string; exp?: number; iat?: number } | null {
  if (typeof window === "undefined") return null;
  const token = window.sessionStorage.getItem("roamnet_access_token");
  if (!token) return null;
  try {
    const payload = token.split(".")[1];
    if (!payload) return null;
    return JSON.parse(atob(payload.replace(/-/g, "+").replace(/_/g, "/"))) as {
      sub?: string;
      role?: string;
      exp?: number;
      iat?: number;
    };
  } catch {
    return null;
  }
}

export default function SettingsPage() {
  const nav = useRouter();
  const users = useUsers();
  const { resolvedTheme, setTheme } = useTheme();
  const [mounted, setMounted] = useState(false);
  const [tab, setTab] = useState<"general" | "security" | "console">("general");
  const [pushState, setPushState] = useState<"unsupported" | NotificationPermission>("default");
  const [sidebarExpanded, setSidebarExpanded] = useState(false);
  const [displayName, setDisplayName] = useState("RoamNet Administrator");
  const [email, setEmail] = useState("admin@roamnet.local");
  const [avatarUrl, setAvatarUrl] = useState("/avatar.svg");

  useEffect(() => {
    setMounted(true);
    if (typeof window !== "undefined") {
      if ("Notification" in window) setPushState(Notification.permission);
      else setPushState("unsupported");
      setSidebarExpanded(window.localStorage.getItem("roamnet_sidebar_expanded") === "1");
      const savedName = window.localStorage.getItem("roamnet_operator_name");
      const savedEmail = window.localStorage.getItem("roamnet_operator_email");
      const savedAvatar = window.localStorage.getItem("roamnet_operator_avatar");
      if (savedName) setDisplayName(savedName);
      if (savedEmail) setEmail(savedEmail);
      if (savedAvatar) setAvatarUrl(savedAvatar);
    }
  }, []);

  const claims = useMemo(() => (mounted ? decodeClaims() : null), [mounted]);
  const isDark = !mounted || resolvedTheme !== "light";
  const expiresAt = claims?.exp ? new Date(claims.exp * 1000).toLocaleString() : "—";
  const issuedAt = claims?.iat ? new Date(claims.iat * 1000).toLocaleString() : "—";

  function saveProfile(e: React.FormEvent) {
    e.preventDefault();
    window.localStorage.setItem("roamnet_operator_name", displayName.trim());
    window.localStorage.setItem("roamnet_operator_email", email.trim());
    notifySuccess("Profile saved", displayName.trim());
  }

  function handleAvatarUpload(e: React.ChangeEvent<HTMLInputElement>) {
    const file = e.target.files?.[0];
    if (!file) return;
    if (file.size > 2 * 1024 * 1024) {
      notifyError("File too large", "Please choose an image smaller than 2 MB.");
      return;
    }
    const reader = new FileReader();
    reader.onload = () => {
      const dataUrl = typeof reader.result === "string" ? reader.result : "";
      if (!dataUrl) return;
      setAvatarUrl(dataUrl);
      window.localStorage.setItem("roamnet_operator_avatar", dataUrl);
      window.dispatchEvent(new Event("roamnet:avatar-updated"));
      notifySuccess("Avatar updated", file.name);
    };
    reader.readAsDataURL(file);
  }

  async function enablePush() {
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
      notifyError("Push notifications blocked", "Allow notifications in your browser site settings.");
    }
  }

  function toggleSidebarPref() {
    const next = !sidebarExpanded;
    setSidebarExpanded(next);
    window.localStorage.setItem("roamnet_sidebar_expanded", next ? "1" : "0");
    window.dispatchEvent(new Event("roamnet:sidebar-toggle"));
    notifySuccess("Sidebar updated", next ? "Icons + labels enabled" : "Icons only enabled");
  }

  function signOut() {
    sessionStorage.removeItem("roamnet_access_token");
    sessionStorage.removeItem("roamnet_refresh_token");
    nav.replace("/login");
  }

  return (
    <>
      <Panel span="s12" style={{ padding: "18px 24px" }}>
        <div className="head" style={{ alignItems: "center" }}>
          <div style={{ display: "flex", alignItems: "center", gap: 8, fontSize: 13 }}>
            <Link href="/overview" className="dim">Dashboard</Link>
            <ChevronRight size={14} className="dim" />
            <span style={{ fontWeight: 600 }}>Account &amp; Console Settings</span>
          </div>
          <div className="tabs">
            <button type="button" className={`btn ${tab === "general" ? "fill" : ""}`} style={{ padding: "7px 14px", fontSize: 13, display: "inline-flex", alignItems: "center", gap: 6 }} onClick={() => setTab("general")}>
              <UserIcon size={14} /> General
            </button>
            <button type="button" className={`btn ${tab === "security" ? "fill" : ""}`} style={{ padding: "7px 14px", fontSize: 13, display: "inline-flex", alignItems: "center", gap: 6 }} onClick={() => setTab("security")}>
              <ShieldCheck size={14} /> Security
            </button>
            <button type="button" className={`btn ${tab === "console" ? "fill" : ""}`} style={{ padding: "7px 14px", fontSize: 13, display: "inline-flex", alignItems: "center", gap: 6 }} onClick={() => setTab("console")}>
              <Bell size={14} /> Preferences
            </button>
          </div>
        </div>
      </Panel>

      {tab === "general" && (
        <>
          <Panel span="s5" style={{ textAlign: "center", padding: "32px 24px" }}>
            <div className="av-ring">
              <img src={avatarUrl} alt="Operator avatar" className="av-img" />
            </div>
            <label className="btn" style={{ display: "inline-flex", alignItems: "center", gap: 6, marginBottom: 14, padding: "6px 14px", fontSize: 12 }}>
              <Camera size={14} /> Upload photo
              <input type="file" accept="image/*" onChange={handleAvatarUpload} style={{ display: "none" }} />
            </label>
            <h2 className="h2" style={{ fontSize: 18 }}>{displayName}</h2>
            <div className="dim" style={{ fontSize: 13, marginTop: 4 }}>{email}</div>
            <div style={{ marginTop: 12 }}>
              <Tag tone="g">{claims?.role ?? "admin"}</Tag>
            </div>
            <div className="dim" style={{ fontSize: 12, marginTop: 18 }}>
              Operator account · {users.data?.length ?? 0} customers managed
            </div>
          </Panel>

          <Panel span="s8">
            <h2 className="h2" style={{ marginBottom: 16 }}>Operator details</h2>
            <form onSubmit={saveProfile} style={{ display: "grid", gap: 14 }}>
              <label style={{ display: "grid", gap: 6 }}>
                <span className="dim" style={{ fontSize: 13 }}>Display name</span>
                <input className="pill-input" value={displayName} onChange={(e) => setDisplayName(e.target.value)} required />
              </label>
              <label style={{ display: "grid", gap: 6 }}>
                <span className="dim" style={{ fontSize: 13 }}>Email address</span>
                <input className="pill-input" type="email" value={email} onChange={(e) => setEmail(e.target.value)} required />
              </label>
              <label style={{ display: "grid", gap: 6 }}>
                <span className="dim" style={{ fontSize: 13 }}>Role</span>
                <input className="pill-input" value={claims?.role ?? "admin"} disabled />
              </label>
              <div style={{ display: "flex", justifyContent: "flex-end", marginTop: 6 }}>
                <button type="submit" className="btn fill">Save changes</button>
              </div>
            </form>
          </Panel>
        </>
      )}

      {tab === "security" && (
        <Panel span="s12">
          <div className="head" style={{ marginBottom: 12 }}>
            <h2 className="h2">Active session</h2>
            <Tag tone="g">JWT Verified</Tag>
          </div>
          <Line left={<span style={{ display: "inline-flex", alignItems: "center", gap: 8 }}><UserIcon size={16} /> Subject ID</span>} right={<span className="font-mono">{claims?.sub ?? "usr-1"}</span>} />
          <Line left={<span style={{ display: "inline-flex", alignItems: "center", gap: 8 }}><ShieldCheck size={16} /> Role</span>} right={<span style={{ textTransform: "capitalize" }}>{claims?.role ?? "admin"}</span>} />
          <Line left={<span style={{ display: "inline-flex", alignItems: "center", gap: 8 }}><KeyRound size={16} /> Issued at</span>} right={<span className="dim">{issuedAt}</span>} />
          <Line left={<span style={{ display: "inline-flex", alignItems: "center", gap: 8 }}><KeyRound size={16} /> Expires at</span>} right={<span className="dim">{expiresAt}</span>} />
          <div style={{ marginTop: 18 }}>
            <button type="button" className="btn danger" style={{ display: "inline-flex", alignItems: "center", gap: 8 }} onClick={signOut}>
              <LogOut size={15} /> Sign out of this session
            </button>
          </div>
        </Panel>
      )}

      {tab === "console" && (
        <>
          <Panel span="s8">
            <h2 className="h2" style={{ marginBottom: 12 }}>Interface &amp; alerts</h2>
            <Line
              left={<span style={{ display: "inline-flex", alignItems: "center", gap: 8 }}>{isDark ? <Moon size={16} /> : <Sun size={16} />} Appearance</span>}
              right={
                <button type="button" className="btn" onClick={() => setTheme(isDark ? "light" : "dark")}>
                  {isDark ? "Dark mode (switch to light)" : "Light mode (switch to dark)"}
                </button>
              }
            />
            <Line
              left={<span style={{ display: "inline-flex", alignItems: "center", gap: 8 }}><PanelLeft size={16} /> Sidebar layout</span>}
              right={
                <button type="button" className="btn" onClick={toggleSidebarPref}>
                  {sidebarExpanded ? "Icons + labels (collapse)" : "Icons only (expand)"}
                </button>
              }
            />
            <Line
              left={<span style={{ display: "inline-flex", alignItems: "center", gap: 8 }}><Bell size={16} /> System push notifications</span>}
              right={
                pushState === "granted" ? (
                  <div style={{ display: "flex", gap: 8, alignItems: "center" }}>
                    <Tag tone="g">Enabled</Tag>
                    <button type="button" className="btn" onClick={() => sendSystemPush("Roamnet test alert", "System push notifications are working.")}>
                      Send test
                    </button>
                  </div>
                ) : pushState === "unsupported" ? (
                  <Tag tone="n">Unsupported</Tag>
                ) : (
                  <button type="button" className="btn fill" onClick={enablePush}>Enable push</button>
                )
              }
            />
          </Panel>

          <Panel span="s5">
            <h2 className="h2" style={{ marginBottom: 12 }}>Backend connection</h2>
            <Line
              left={<span style={{ display: "inline-flex", alignItems: "center", gap: 8 }}><Server size={16} /> Mode</span>}
              right={<Tag tone={apiMode === "live" ? "g" : "y"}>{apiMode === "live" ? "Live (/backend)" : "Local"}</Tag>}
            />
            <Line left="Proxy endpoint" right={<span className="font-mono">/backend/*</span>} />
          </Panel>
        </>
      )}
    </>
  );
}
