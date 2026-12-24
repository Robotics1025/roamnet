"use client";

import { useRouter } from "next/navigation";
import { Activity, Boxes, Plus, Users } from "lucide-react";
import { CartesianGrid, Cell, Line as RLine, LineChart, Pie, PieChart, ResponsiveContainer, Tooltip, XAxis, YAxis } from "recharts";
import { useDashboard, useRouters } from "@/hooks/use-api";
import { Empty, ErrorNote, Kpis, Line, Panel, Tag, UsageBar } from "@/components/console/ui";
import { routerLabel, routerTone } from "@/components/console/router-dialogs";

const PREVIEW_LIMIT = 4;

export default function OverviewPage() {
  const nav = useRouter();
  const dash = useDashboard();
  const routers = useRouters();

  const list = routers.data ?? [];
  const online = list.filter((r) => r.status === "online").length;
  const warning = list.filter((r) => r.status === "warning").length;
  const offline = list.filter((r) => r.status === "offline").length;
  const capacity = list.reduce((s, r) => s + (r.bandwidthMbps ?? 0), 0);
  const peers = list.reduce((s, r) => s + (r.activePeers ?? r.clients ?? 0), 0);
  const maxPeers = list.reduce((s, r) => s + (r.maxPeers ?? 0), 0);
  const metrics = dash.data?.metrics ?? [];
  const traffic = dash.data?.traffic ?? [];

  const healthData = [
    { name: "Online", value: online, color: "#e95420" },
    { name: "Attention", value: warning, color: "#f99b11" },
    { name: "Offline", value: offline, color: "#c7162b" },
  ].filter((d) => d.value > 0);
  const healthPct = list.length ? Math.round((online / list.length) * 100) : 0;

  const recentActivity = [...list]
    .filter((r) => (r.seenAt ?? 0) > 0)
    .sort((a, b) => (b.seenAt ?? 0) - (a.seenAt ?? 0))
    .slice(0, PREVIEW_LIMIT);

  const sites = Object.entries(
    list.reduce<Record<string, number>>((a, r) => ({ ...a, [r.site]: (a[r.site] ?? 0) + (r.activePeers ?? r.clients ?? 0) }), {}),
  );

  const actions = [
    { label: "Add router", icon: Plus, run: () => nav.push("/routers/new") },
    { label: "Tunnels", icon: Activity, run: () => nav.push("/sessions") },
    { label: "Plans", icon: Boxes, run: () => nav.push("/bundles") },
    { label: "Customers", icon: Users, run: () => nav.push("/customers") },
  ];

  return (
    <>
      <ErrorNote error={dash.error || routers.error} />
      <Kpis
        loading={routers.isLoading}
        items={[
          ["Exit capacity", `${capacity} Mbps`, `across ${list.length} routers`],
          ["Online exit nodes", `${online} / ${list.length}`, `${list.length - online} not online`],
          ["Active tunnels", peers, "connected peers"],
          [metrics[0]?.label ?? "Active plans", metrics[0]?.value ?? "—", metrics[0]?.note ?? ""],
        ]}
      />

      <Panel span="s8">
        <div className="head">
          <div>
            <h2 className="h2">Network activity</h2>
            <div className="big">{traffic.reduce((s, t) => s + t.bandwidth, 0).toLocaleString()}<small className="accent">Mbps active</small></div>
          </div>
          <span className="btn" style={{ cursor: "default" }}>
            <span style={{ color: "var(--orange-soft)" }}>Bandwidth</span> &nbsp; <span style={{ color: "var(--violet)" }}>Peers</span>
          </span>
        </div>
        <div style={{ height: 240, marginTop: 16 }}>
          {dash.isLoading ? <div className="skel" style={{ height: "100%" }} /> : traffic.length === 0 ? <Empty>No traffic recorded yet.</Empty> : (
            <ResponsiveContainer>
              <LineChart data={traffic} margin={{ left: -20, right: 10, top: 10 }}>
                <CartesianGrid stroke="var(--line)" vertical={false} />
                <XAxis dataKey="time" stroke="var(--dim)" tickLine={false} axisLine={false} />
                <YAxis stroke="var(--th)" tickLine={false} axisLine={false} />
                <Tooltip contentStyle={{ background: "var(--dlg)", color: "var(--text)", border: 0, borderRadius: 14 }} />
                <RLine type="monotone" dataKey="bandwidth" stroke="#ff7a47" strokeWidth={3} dot={{ r: 4 }} />
                <RLine type="monotone" dataKey="sessions" stroke="#b57bff" strokeWidth={3} dot={{ r: 4 }} />
              </LineChart>
            </ResponsiveContainer>
          )}
        </div>
      </Panel>

      <Panel>
        <div className="head"><h2 className="h2">WireGuard hub</h2><span className="dim">10.200.0.1/16</span></div>
        <div className="money" style={{ cursor: "pointer" }} onClick={() => nav.push("/income")}>
          <span>{metrics[1]?.label ?? "Money earned"}</span>
          <div><div className="big">{metrics[1]?.value ?? "—"}</div>{metrics[1]?.note}</div>
        </div>
        <div className="acts">
          {actions.map(({ label, icon: Icon, run }) => (
            <button key={label} onClick={run}><span className="round"><Icon size={22} strokeWidth={1.6} /></span>{label}</button>
          ))}
        </div>
      </Panel>

      <Panel>
        <div className="head">
          <div>
            <h2 className="h2">Exit-node load</h2>
            <span className="dim">Connected peers out of capacity</span>
          </div>
          {list.length > PREVIEW_LIMIT && (
            <button type="button" className="btn" style={{ padding: "4px 12px", fontSize: 12 }} onClick={() => nav.push("/routers")}>
              View all ({list.length})
            </button>
          )}
        </div>
        {list.length === 0 && <Empty>No exit routers yet.</Empty>}
        {list.slice(0, PREVIEW_LIMIT).map((r) => (
          <Line key={r.id} left={r.name} right={<UsageBar value={r.activePeers ?? r.clients} max={r.maxPeers ?? 0} />} />
        ))}
      </Panel>

      <Panel>
        <h2 className="h2">Network health</h2>
        <div style={{ position: "relative", height: 220, marginTop: 8 }}>
          {healthData.length === 0 ? (
            <Empty>No router health data yet.</Empty>
          ) : (
            <>
              <ResponsiveContainer>
                <PieChart>
                  <Pie data={healthData} dataKey="value" nameKey="name" innerRadius={64} outerRadius={88} paddingAngle={3} stroke="none">
                    {healthData.map((entry) => (
                      <Cell key={entry.name} fill={entry.color} />
                    ))}
                  </Pie>
                  <Tooltip contentStyle={{ background: "var(--dlg)", color: "var(--text)", border: 0, borderRadius: 12 }} />
                </PieChart>
              </ResponsiveContainer>
              <div style={{ position: "absolute", inset: 0, display: "grid", placeContent: "center", textAlign: "center", pointerEvents: "none" }}>
                <div className="big" style={{ fontSize: 34 }}>{healthPct}%</div>
                <span className="dim" style={{ fontSize: 12 }}>Online</span>
              </div>
            </>
          )}
        </div>
        <div style={{ textAlign: "center" }}>Fleet peers <UsageBar value={peers} max={maxPeers} /></div>
      </Panel>

      <Panel>
        <div className="head">
          <h2 className="h2">Recent router activity</h2>
          {list.length > PREVIEW_LIMIT && (
            <button type="button" className="btn" style={{ padding: "4px 12px", fontSize: 12 }} onClick={() => nav.push("/routers")}>
              View all
            </button>
          )}
        </div>
        {recentActivity.length === 0 && <Empty>No recent heartbeats yet.</Empty>}
        {recentActivity.map((r) => (
          <Line
            key={r.id}
            left={<button className="btn" style={{ border: 0, padding: 0 }} onClick={() => nav.push(`/routers/${encodeURIComponent(r.id)}`)}>{r.name}</button>}
            right={<><Tag tone={routerTone(r.status)}>{routerLabel(r.status)}</Tag> <span className="dim">{r.heartbeat}</span></>}
          />
        ))}
        <div className="head" style={{ marginTop: 22 }}>
          <h2 className="h2">Site distribution</h2>
          {sites.length > PREVIEW_LIMIT && (
            <button type="button" className="btn" style={{ padding: "4px 12px", fontSize: 12 }} onClick={() => nav.push("/routers")}>
              View all ({sites.length})
            </button>
          )}
        </div>
        {sites.length === 0 && <Empty>No sites yet.</Empty>}
        {sites.slice(0, PREVIEW_LIMIT).map(([site, n]) => <Line key={site} left={site} right={<UsageBar value={n} max={peers || 1} />} />)}
      </Panel>
    </>
  );
}
