"use client";

import { useState } from "react";
import { useRouter } from "next/navigation";
import { ArrowLeft } from "lucide-react";
import { useCreateRouter } from "@/hooks/use-api";
import { notifyError, notifySuccess, sendSystemPush } from "@/lib/notify";
import { Panel } from "@/components/console/ui";

export default function NewRouterPage() {
  const nav = useRouter();
  const create = useCreateRouter();
  const [form, setForm] = useState({
    name: "",
    site: "",
    model: "",
    address: "",
    maxPeers: "50",
    bandwidthMbps: "100",
  });

  async function submit(e: React.FormEvent) {
    e.preventDefault();
    try {
      const created = await create.mutateAsync({
        name: form.name.trim(),
        site: form.site.trim(),
        model: form.model.trim(),
        address: form.address.trim(),
        maxPeers: form.maxPeers ? Number(form.maxPeers) : 50,
        bandwidthMbps: form.bandwidthMbps ? Number(form.bandwidthMbps) : 100,
      });
      notifySuccess("Exit router registered", `${created.name} is ready for onboarding.`);
      sendSystemPush("Exit router registered", `${created.name} (${created.site}) added.`);
      nav.push(`/routers/${encodeURIComponent(created.id)}`);
    } catch (err) {
      notifyError("Could not add router", err instanceof Error ? err.message : undefined);
    }
  }

  return (
    <>
      <Panel span="s12">
        <div className="head" style={{ alignItems: "center" }}>
          <div style={{ display: "flex", alignItems: "center", gap: 12 }}>
            <button type="button" className="round" aria-label="Back to exit nodes" onClick={() => nav.push("/routers")}>
              <ArrowLeft size={18} />
            </button>
            <div>
              <h2 className="h2" style={{ fontSize: 18 }}>Add exit router</h2>
              <span className="dim">Register a MikroTik exit node and generate its WireGuard configuration</span>
            </div>
          </div>
        </div>
      </Panel>

      <Panel span="s12">
        <form onSubmit={submit} style={{ display: "grid", gridTemplateColumns: "repeat(auto-fit, minmax(280px, 1fr))", gap: 16 }}>
          <label style={{ display: "grid", gap: 6 }}>
            <span className="dim" style={{ fontSize: 13 }}>Router name</span>
            <input
              className="pill-input"
              placeholder="e.g. Kampala Edge 1"
              required
              value={form.name}
              onChange={(e) => setForm((f) => ({ ...f, name: e.target.value }))}
            />
          </label>
          <label style={{ display: "grid", gap: 6 }}>
            <span className="dim" style={{ fontSize: 13 }}>Site / location</span>
            <input
              className="pill-input"
              placeholder="e.g. Kampala, UG"
              required
              value={form.site}
              onChange={(e) => setForm((f) => ({ ...f, site: e.target.value }))}
            />
          </label>
          <label style={{ display: "grid", gap: 6 }}>
            <span className="dim" style={{ fontSize: 13 }}>Router model</span>
            <input
              className="pill-input"
              placeholder="e.g. MikroTik RB5009UG+S+"
              required
              value={form.model}
              onChange={(e) => setForm((f) => ({ ...f, model: e.target.value }))}
            />
          </label>
          <label style={{ display: "grid", gap: 6 }}>
            <span className="dim" style={{ fontSize: 13 }}>Management IP (router IP reachable for admin / SSH)</span>
            <input
              className="pill-input"
              placeholder="e.g. 10.99.0.10"
              required
              value={form.address}
              onChange={(e) => setForm((f) => ({ ...f, address: e.target.value }))}
            />
          </label>
          <label style={{ display: "grid", gap: 6 }}>
            <span className="dim" style={{ fontSize: 13 }}>Max WireGuard peers</span>
            <input
              className="pill-input"
              type="number"
              min={1}
              required
              value={form.maxPeers}
              onChange={(e) => setForm((f) => ({ ...f, maxPeers: e.target.value }))}
            />
          </label>
          <label style={{ display: "grid", gap: 6 }}>
            <span className="dim" style={{ fontSize: 13 }}>Bandwidth capacity (Mbps)</span>
            <input
              className="pill-input"
              type="number"
              min={1}
              required
              value={form.bandwidthMbps}
              onChange={(e) => setForm((f) => ({ ...f, bandwidthMbps: e.target.value }))}
            />
          </label>
          <div style={{ gridColumn: "1 / -1", display: "flex", gap: 10, marginTop: 6 }}>
            <button type="submit" className="btn fill" disabled={create.isPending}>
              {create.isPending ? "Registering router…" : "Create exit router"}
            </button>
            <button type="button" className="btn" onClick={() => nav.push("/routers")}>
              Cancel
            </button>
          </div>
        </form>
      </Panel>
    </>
  );
}
