"use client";

import Link from "next/link";
import { use, useState } from "react";
import { useRouter } from "next/navigation";
import { ArrowLeft, ChevronRight, FileCode2, RefreshCw, Terminal } from "lucide-react";
import { useDeployRouterSsh, useProvisionNetworkAccess, useRouters, useUsers } from "@/hooks/use-api";
import { notifyError, notifySuccess } from "@/lib/notify";
import { ErrorNote, Panel, Tag, UsageBar } from "@/components/console/ui";
import { routerLabel, routerTone } from "@/components/console/router-dialogs";

export default function RouterDetailPage({ params }: { params: Promise<{ id: string }> }) {
  const { id } = use(params);
  const routerId = decodeURIComponent(id);
  const nav = useRouter();

  const routers = useRouters();
  const users = useUsers();
  const deploySsh = useDeployRouterSsh();
  const provision = useProvisionNetworkAccess();

  const router = (routers.data ?? []).find((r) => r.id === routerId);

  const [sshForm, setSshForm] = useState({
    host: "",
    port: "22",
    username: "admin",
    authMode: "password" as "password" | "key",
    password: "",
    privateKey: "",
  });

  const [provForm, setProvForm] = useState({
    userId: "",
    subscriptionId: "sub-1",
    hotspotUsername: "",
    hotspotPassword: "",
    hotspotProfile: "default",
    queueTarget: "10.200.0.10/32",
    queueMaxLimit: "10M/10M",
  });

  async function submitSsh(e: React.FormEvent) {
    e.preventDefault();
    const host = (sshForm.host || (router?.address && router.address !== "—" ? router.address : "")).trim();
    try {
      const res = await deploySsh.mutateAsync({
        routerId,
        host,
        port: Number(sshForm.port) || 22,
        username: sshForm.username.trim(),
        password: sshForm.authMode === "password" ? sshForm.password : undefined,
        privateKey: sshForm.authMode === "key" ? sshForm.privateKey : undefined,
      });
      notifySuccess("Deployed via SSH", `${res.routerId} (${res.status})`);
      setSshForm((f) => ({ ...f, password: "", privateKey: "" }));
    } catch (err) {
      notifyError("SSH deployment failed", err instanceof Error ? err.message : undefined);
    }
  }

  async function submitProvision(e: React.FormEvent) {
    e.preventDefault();
    try {
      const res = await provision.mutateAsync({
        routerId,
        userId: provForm.userId || users.data?.[0]?.id || "",
        subscriptionId: provForm.subscriptionId,
        hotspotUsername: provForm.hotspotUsername,
        hotspotPassword: provForm.hotspotPassword,
        hotspotProfile: provForm.hotspotProfile,
        queueTarget: provForm.queueTarget,
        queueMaxLimit: provForm.queueMaxLimit,
      });
      notifySuccess("Access provisioned", `${res.routerId} (${res.status})`);
    } catch (err) {
      notifyError("Provisioning failed", err instanceof Error ? err.message : undefined);
    }
  }

  return (
    <>
      <ErrorNote error={routers.error} />

      {/* Minimal-style Breadcrumb & Toolbar */}
      <Panel span="s12" style={{ padding: "18px 24px" }}>
        <div className="head" style={{ alignItems: "center" }}>
          <div style={{ display: "flex", alignItems: "center", gap: 8, flexWrap: "wrap", fontSize: 13 }}>
            <button type="button" className="round" style={{ width: 36, height: 36 }} aria-label="Back to exit nodes" onClick={() => nav.push("/routers")}>
              <ArrowLeft size={16} />
            </button>
            <Link href="/overview" className="dim">Dashboard</Link>
            <ChevronRight size={14} className="dim" />
            <Link href="/routers" className="dim">Exit Nodes</Link>
            <ChevronRight size={14} className="dim" />
            <span style={{ fontWeight: 600 }}>{router?.name ?? routerId}</span>
          </div>
          <div style={{ display: "flex", gap: 8, flexWrap: "wrap" }}>
            <button type="button" className="btn" onClick={() => routers.refetch()} disabled={routers.isFetching} style={{ display: "inline-flex", alignItems: "center", gap: 6 }}>
              <RefreshCw size={14} /> {routers.isFetching ? "Checking…" : "Refresh"}
            </button>
            <button
              type="button"
              className="btn fill"
              onClick={() => nav.push(`/routers/${encodeURIComponent(routerId)}/script`)}
              style={{ display: "inline-flex", alignItems: "center", gap: 6 }}
            >
              <FileCode2 size={14} /> Onboarding script
            </button>
          </div>
        </div>
      </Panel>

      {/* Minimal Invoice-Details-style Unified Sheet */}
      <Panel span="s12" style={{ padding: "32px" }}>
        <div style={{ display: "flex", justifyContent: "space-between", alignItems: "flex-start", gap: 16, flexWrap: "wrap", paddingBottom: 24, borderBottom: "1px solid var(--line)" }}>
          <div style={{ display: "flex", alignItems: "center", gap: 14 }}>
            <img src="/roamnet-logo.jpg" alt="Roamnet" style={{ width: 44, height: 44, borderRadius: 12, objectFit: "cover" }} />
            <div>
              <h2 className="h2" style={{ fontSize: 22 }}>{router?.name ?? routerId}</h2>
              <div className="dim font-mono" style={{ fontSize: 12, marginTop: 2 }}>{routerId}</div>
            </div>
          </div>
          <div style={{ textAlign: "right" }}>
            {router && <Tag tone={routerTone(router.status)}>{routerLabel(router.status)}</Tag>}
            <div className="dim" style={{ fontSize: 12, marginTop: 6 }}>Last heartbeat: {router?.heartbeat ?? "—"}</div>
          </div>
        </div>

        {/* Two-column Metadata */}
        <div style={{ display: "grid", gridTemplateColumns: "repeat(auto-fit, minmax(240px, 1fr))", gap: 24, padding: "24px 0", borderBottom: "1px solid var(--line)" }}>
          <div>
            <div className="dim" style={{ fontSize: 12, textTransform: "uppercase", letterSpacing: ".06em", marginBottom: 8 }}>Router identity</div>
            <div style={{ fontWeight: 600, fontSize: 15 }}>{router?.name ?? "—"}</div>
            <div className="dim" style={{ fontSize: 13, marginTop: 4 }}>Site: {router?.site ?? "—"}</div>
            <div className="dim" style={{ fontSize: 13, marginTop: 2 }}>Model: {router?.model ?? "—"}</div>
            <div className="dim font-mono" style={{ fontSize: 13, marginTop: 2 }}>Management IP: {router?.address ?? "—"}</div>
          </div>
          <div>
            <div className="dim" style={{ fontSize: 12, textTransform: "uppercase", letterSpacing: ".06em", marginBottom: 8 }}>Network &amp; capacity</div>
            <div style={{ fontWeight: 600, fontSize: 15 }}>{router?.bandwidthMbps ? `${router.bandwidthMbps} Mbps` : "—"} capacity</div>
            <div className="dim" style={{ fontSize: 13, marginTop: 4 }}>Max peers: {router?.maxPeers ?? 50}</div>
            <div className="dim" style={{ fontSize: 13, marginTop: 2 }}>Active peers: {router?.activePeers ?? 0}</div>
            <div className="dim" style={{ fontSize: 13, marginTop: 2 }}>Registered: {router?.registeredAt ? new Date(router.registeredAt).toLocaleString() : "—"}</div>
          </div>
        </div>

        {/* Telemetry Breakdown Table */}
        <div style={{ padding: "20px 0", borderBottom: "1px solid var(--line)" }}>
          <div className="dim" style={{ fontSize: 12, textTransform: "uppercase", letterSpacing: ".06em", marginBottom: 10 }}>Interface &amp; tunnel health</div>
          <table className="tbl" style={{ marginTop: 0 }}>
            <thead>
              <tr>
                <th>Component</th>
                <th>Status</th>
                <th>Metric</th>
              </tr>
            </thead>
            <tbody>
              <tr>
                <td>WAN Uplink</td>
                <td><Tag tone={router?.wanUp ? "g" : "r"}>{router?.wanUp ? "Up" : "Down"}</Tag></td>
                <td className="dim">{router?.address ?? "—"}</td>
              </tr>
              <tr>
                <td>WireGuard Tunnel</td>
                <td><Tag tone={router?.tunnelUp ? "g" : "r"}>{router?.tunnelUp ? "Up" : "Down"}</Tag></td>
                <td className="dim">10.200.0.1/16</td>
              </tr>
              <tr>
                <td>WireGuard Peers</td>
                <td><Tag tone="n">Capacity</Tag></td>
                <td><UsageBar value={router?.activePeers ?? 0} max={router?.maxPeers ?? 50} /></td>
              </tr>
              <tr>
                <td>Router CPU</td>
                <td><Tag tone={(router?.cpuPercent ?? 0) > 85 ? "r" : "g"}>{router?.cpuPercent != null ? "Normal" : "Idle"}</Tag></td>
                <td className="dim">{router?.cpuPercent != null ? `${router.cpuPercent}%` : "—"}</td>
              </tr>
            </tbody>
          </table>
        </div>

        {/* Direct SSH Deployment (raw script hidden on /routers/[id]/script) */}
        <div style={{ padding: "24px 0", borderBottom: "1px solid var(--line)" }}>
          <div style={{ display: "flex", justifyContent: "space-between", alignItems: "center", gap: 12, marginBottom: 12, flexWrap: "wrap" }}>
            <div style={{ display: "flex", alignItems: "center", gap: 8 }}>
              <Terminal size={16} />
              <span className="dim" style={{ fontSize: 12, textTransform: "uppercase", letterSpacing: ".06em" }}>Deploy via SSH</span>
            </div>
            <button type="button" className="btn" style={{ padding: "6px 14px", fontSize: 12 }} onClick={() => nav.push(`/routers/${encodeURIComponent(routerId)}/script`)}>
              View / edit script
            </button>
          </div>
          <form onSubmit={submitSsh} style={{ display: "grid", gridTemplateColumns: "repeat(auto-fit, minmax(190px, 1fr))", gap: 10 }}>
            <input
              className="pill-input"
              placeholder="Router SSH IP"
              aria-label="Router SSH IP"
              required
              value={sshForm.host || (router?.address && router.address !== "—" ? router.address : "")}
              onChange={(e) => setSshForm((f) => ({ ...f, host: e.target.value }))}
            />
            <input
              className="pill-input"
              type="number"
              min={1}
              max={65535}
              placeholder="SSH port"
              aria-label="SSH port"
              required
              value={sshForm.port}
              onChange={(e) => setSshForm((f) => ({ ...f, port: e.target.value }))}
            />
            <input
              className="pill-input"
              placeholder="SSH username"
              aria-label="SSH username"
              required
              value={sshForm.username}
              onChange={(e) => setSshForm((f) => ({ ...f, username: e.target.value }))}
            />
            <select
              className="pill-input"
              aria-label="SSH authentication method"
              value={sshForm.authMode}
              onChange={(e) => setSshForm((f) => ({ ...f, authMode: e.target.value as "password" | "key" }))}
            >
              <option value="password">Password</option>
              <option value="key">SSH private key</option>
            </select>
            {sshForm.authMode === "password" ? (
              <input
                className="pill-input"
                type="password"
                placeholder="SSH password"
                aria-label="SSH password"
                required
                value={sshForm.password}
                onChange={(e) => setSshForm((f) => ({ ...f, password: e.target.value }))}
              />
            ) : (
              <textarea
                className="pill-input font-mono"
                style={{ gridColumn: "1 / -1", borderRadius: 16 }}
                rows={4}
                placeholder="Paste SSH private key (PEM / OpenSSH)"
                aria-label="SSH private key"
                required
                value={sshForm.privateKey}
                onChange={(e) => setSshForm((f) => ({ ...f, privateKey: e.target.value }))}
              />
            )}
            <button type="submit" className="btn fill" disabled={deploySsh.isPending}>
              {deploySsh.isPending ? "Deploying via SSH…" : "Push & import via SSH"}
            </button>
          </form>
        </div>

        {/* Provision Customer Access */}
        <div style={{ paddingTop: 24 }}>
          <div className="dim" style={{ fontSize: 12, textTransform: "uppercase", letterSpacing: ".06em", marginBottom: 12 }}>Provision customer access</div>
          <form onSubmit={submitProvision} style={{ display: "grid", gridTemplateColumns: "repeat(auto-fit, minmax(200px, 1fr))", gap: 10 }}>
            <select
              className="pill-input"
              aria-label="Customer"
              value={provForm.userId || users.data?.[0]?.id || ""}
              onChange={(e) => setProvForm((f) => ({ ...f, userId: e.target.value }))}
            >
              {(users.data ?? []).map((u) => (
                <option key={u.id} value={u.id}>{u.name} ({u.email})</option>
              ))}
            </select>
            <input className="pill-input" placeholder="Subscription ID" aria-label="Subscription ID" required value={provForm.subscriptionId} onChange={(e) => setProvForm((f) => ({ ...f, subscriptionId: e.target.value }))} />
            <input className="pill-input" placeholder="Hotspot username" aria-label="Hotspot username" required value={provForm.hotspotUsername} onChange={(e) => setProvForm((f) => ({ ...f, hotspotUsername: e.target.value }))} />
            <input className="pill-input" type="password" placeholder="Hotspot password" aria-label="Hotspot password" required value={provForm.hotspotPassword} onChange={(e) => setProvForm((f) => ({ ...f, hotspotPassword: e.target.value }))} />
            <input className="pill-input" placeholder="Hotspot profile" aria-label="Hotspot profile" required value={provForm.hotspotProfile} onChange={(e) => setProvForm((f) => ({ ...f, hotspotProfile: e.target.value }))} />
            <input className="pill-input" placeholder="Queue target (e.g. 10.200.0.10/32)" aria-label="Queue target" required value={provForm.queueTarget} onChange={(e) => setProvForm((f) => ({ ...f, queueTarget: e.target.value }))} />
            <input className="pill-input" placeholder="Queue max limit (e.g. 10M/10M)" aria-label="Queue max limit" required value={provForm.queueMaxLimit} onChange={(e) => setProvForm((f) => ({ ...f, queueMaxLimit: e.target.value }))} />
            <button type="submit" className="btn fill" disabled={provision.isPending || (users.data ?? []).length === 0}>
              {provision.isPending ? "Provisioning…" : "Provision access"}
            </button>
          </form>
        </div>
      </Panel>
    </>
  );
}
