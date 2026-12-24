"use client";

import { useState } from "react";
import { Download, Check, Copy } from "lucide-react";
import { useCreateRouter, useProvisionNetworkAccess, useRouterBootstrap, useRouters, useUsers } from "@/hooks/use-api";
import { notifyError, notifySuccess, sendSystemPush } from "@/lib/notify";
import type { Router } from "@/types/domain";
import { Modal, Tag, type Tone } from "./ui";

export const routerTone = (s: Router["status"]): Tone => (s === "online" ? "g" : s === "warning" ? "y" : "r");
export const routerLabel = (s: Router["status"]) => (s === "online" ? "Online" : s === "warning" ? "Attention" : "Offline");

const FIELDS = [
  ["name", "Router name (e.g. Kampala Edge 1)"],
  ["site", "Site / location (e.g. Kampala, UG)"],
  ["model", "Hardware model (e.g. MikroTik RB5009)"],
  ["address", "Management IP (e.g. 10.99.0.10)"],
  ["maxPeers", "Max WireGuard peers (default 50)"],
  ["bandwidthMbps", "Capacity in Mbps (default 100)"],
] as const;

export function AddRouterDialog({ open, onOpenChange, onCreated }: { open: boolean; onOpenChange: (o: boolean) => void; onCreated: (r: Router) => void }) {
  const create = useCreateRouter();
  const [form, setForm] = useState<Record<string, string>>({ platform: "mikrotik-routeros" });

  async function submit(e: React.FormEvent) {
    e.preventDefault();
    try {
      const router = await create.mutateAsync({
        name: form.name ?? "",
        site: form.site ?? "",
        model: form.model ?? "",
        address: form.address ?? "",
        platform: form.platform || "mikrotik-routeros",
        maxPeers: form.maxPeers ? Number(form.maxPeers) : undefined,
        bandwidthMbps: form.bandwidthMbps ? Number(form.bandwidthMbps) : undefined,
      });
      notifySuccess("Exit router registered", `${router.name} (${router.id})`);
      sendSystemPush("Exit router registered", `${router.name} at ${router.site} is ready for .rsc onboarding.`);
      setForm({ platform: "mikrotik-routeros" });
      onOpenChange(false);
      onCreated(router);
    } catch (err) {
      notifyError("Could not add router", err instanceof Error ? err.message : undefined);
    }
  }

  return (
    <Modal open={open} onOpenChange={onOpenChange} title="Add real exit router">
      <form onSubmit={submit}>
        <select
          className="pill-input"
          aria-label="Router platform"
          value={form.platform ?? "mikrotik-routeros"}
          onChange={(e) => setForm((f) => ({ ...f, platform: e.target.value }))}
        >
          <option value="mikrotik-routeros">MikroTik RouterOS (Hardware)</option>
          <option value="mikrotik-chr">MikroTik CHR (Cloud Hosted Router)</option>
        </select>
        {FIELDS.map(([key, label]) => (
          <input
            key={key}
            className="pill-input"
            placeholder={label}
            aria-label={label}
            required={key !== "maxPeers" && key !== "bandwidthMbps"}
            type={key === "maxPeers" || key === "bandwidthMbps" ? "number" : "text"}
            min={key === "maxPeers" || key === "bandwidthMbps" ? 1 : undefined}
            value={form[key] ?? ""}
            onChange={(e) => setForm((f) => ({ ...f, [key]: e.target.value }))}
          />
        ))}
        <button className="btn fill" style={{ width: "100%" }} disabled={create.isPending}>
          {create.isPending ? "Registering router…" : "Register & generate .rsc script"}
        </button>
      </form>
    </Modal>
  );
}

export function BootstrapDialog({ router, onOpenChange }: { router: Router | null; onOpenChange: (o: boolean) => void }) {
  const { data, isLoading, error } = useRouterBootstrap(router?.id ?? null);
  const { data: liveRouters = [] } = useRouters();
  const [copied, setCopied] = useState(false);

  const liveRouter = router ? liveRouters.find((r) => r.id === router.id) ?? router : null;

  async function copy() {
    if (!data) return;
    try {
      await navigator.clipboard.writeText(data.script);
      setCopied(true);
      setTimeout(() => setCopied(false), 2000);
    } catch {
      notifyError("Copy failed", "Select the script text manually to copy.");
    }
  }

  function downloadRsc() {
    if (!data || !liveRouter) return;
    const blob = new Blob([data.script], { type: "text/plain;charset=utf-8" });
    const url = URL.createObjectURL(blob);
    const a = document.createElement("a");
    a.href = url;
    a.download = `${liveRouter.id}.rsc`;
    a.click();
    URL.revokeObjectURL(url);
  }

  return (
    <Modal open={Boolean(router)} onOpenChange={onOpenChange} title={`Onboarding script${liveRouter ? ` · ${liveRouter.name}` : ""}`}>
      {isLoading ? <div className="skel" style={{ height: 160 }} /> : error ? <Tag tone="r">Could not load script</Tag> : <pre>{data?.script}</pre>}
      <p className="dim" style={{ marginTop: 12, fontSize: 13 }}>
        1. Copy or download the <code>.rsc</code> script. 2. Run it in the MikroTik terminal (or upload and <code>/import {liveRouter?.id}.rsc</code>). 3. The router will phone home to <code>/agent/heartbeat</code> every 30s.
      </p>
      <div style={{ display: "flex", gap: 10, alignItems: "center", flexWrap: "wrap", marginTop: 12 }}>
        <button className="btn fill" onClick={copy} disabled={!data} style={{ display: "inline-flex", alignItems: "center", gap: 6 }}>
          {copied ? <Check size={15} /> : <Copy size={15} />}
          {copied ? "Copied" : "Copy script"}
        </button>
        <button className="btn" onClick={downloadRsc} disabled={!data} style={{ display: "inline-flex", alignItems: "center", gap: 6 }}>
          <Download size={15} />
          Download .rsc
        </button>
        {liveRouter && (
          <Tag tone={liveRouter.status === "online" ? "g" : "y"}>
            {liveRouter.status === "online" ? `Online · ${liveRouter.heartbeat}` : "Waiting for first heartbeat"}
          </Tag>
        )}
      </div>
    </Modal>
  );
}

export function ProvisionDialog({ router, onOpenChange }: { router: Router | null; onOpenChange: (o: boolean) => void }) {
  const { data: users = [] } = useUsers();
  const provision = useProvisionNetworkAccess();
  const [form, setForm] = useState({
    userId: "",
    subscriptionId: "sub-1",
    hotspotUsername: "",
    hotspotPassword: "",
    hotspotProfile: "default",
    queueTarget: "10.200.0.10/32",
    queueMaxLimit: "10M/10M",
  });

  async function submit(e: React.FormEvent) {
    e.preventDefault();
    if (!router) return;
    try {
      const res = await provision.mutateAsync({
        routerId: router.id,
        userId: form.userId || users[0]?.id || "",
        subscriptionId: form.subscriptionId,
        hotspotUsername: form.hotspotUsername,
        hotspotPassword: form.hotspotPassword,
        hotspotProfile: form.hotspotProfile,
        queueTarget: form.queueTarget,
        queueMaxLimit: form.queueMaxLimit,
      });
      notifySuccess("Access provisioned", `${res.routerId} (${res.status})`);
      onOpenChange(false);
    } catch (err) {
      notifyError("Provisioning failed", err instanceof Error ? err.message : undefined);
    }
  }

  return (
    <Modal open={Boolean(router)} onOpenChange={onOpenChange} title={`Provision access${router ? ` · ${router.name}` : ""}`}>
      <form onSubmit={submit}>
        <select
          className="pill-input"
          aria-label="Customer"
          value={form.userId || users[0]?.id || ""}
          onChange={(e) => setForm((f) => ({ ...f, userId: e.target.value }))}
        >
          {users.map((u) => (
            <option key={u.id} value={u.id}>{u.name} ({u.email})</option>
          ))}
        </select>
        <input className="pill-input" placeholder="Subscription ID" aria-label="Subscription ID" required value={form.subscriptionId} onChange={(e) => setForm((f) => ({ ...f, subscriptionId: e.target.value }))} />
        <input className="pill-input" placeholder="Hotspot username" aria-label="Hotspot username" required value={form.hotspotUsername} onChange={(e) => setForm((f) => ({ ...f, hotspotUsername: e.target.value }))} />
        <input className="pill-input" type="password" placeholder="Hotspot password" aria-label="Hotspot password" required value={form.hotspotPassword} onChange={(e) => setForm((f) => ({ ...f, hotspotPassword: e.target.value }))} />
        <input className="pill-input" placeholder="Hotspot profile (e.g. default)" aria-label="Hotspot profile" required value={form.hotspotProfile} onChange={(e) => setForm((f) => ({ ...f, hotspotProfile: e.target.value }))} />
        <input className="pill-input" placeholder="Queue target (e.g. 10.200.0.10/32)" aria-label="Queue target" required value={form.queueTarget} onChange={(e) => setForm((f) => ({ ...f, queueTarget: e.target.value }))} />
        <input className="pill-input" placeholder="Queue max limit (e.g. 10M/10M)" aria-label="Queue max limit" required value={form.queueMaxLimit} onChange={(e) => setForm((f) => ({ ...f, queueMaxLimit: e.target.value }))} />
        <button className="btn fill" style={{ width: "100%" }} disabled={provision.isPending || users.length === 0}>
          {provision.isPending ? "Provisioning…" : "Provision router access"}
        </button>
      </form>
    </Modal>
  );
}
