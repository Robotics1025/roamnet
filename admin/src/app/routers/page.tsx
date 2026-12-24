"use client";

import { useEffect, useState } from "react";
import { useRouter } from "next/navigation";
import { Eye, MoreVertical, RefreshCw, Settings2 } from "lucide-react";
import { useRouters } from "@/hooks/use-api";
import { notifyError, notifySuccess } from "@/lib/notify";
import { DataTable, ErrorNote, Kpis, Panel, PillTabs, Tag, UsageBar, Who } from "@/components/console/ui";
import { routerLabel, routerTone } from "@/components/console/router-dialogs";

const FILTERS = ["All", "Online", "Attention", "Offline"] as const;

export default function RoutersPage() {
  const nav = useRouter();
  const { data = [], isLoading, error, refetch, isFetching } = useRouters();
  const [filter, setFilter] = useState<(typeof FILTERS)[number]>("All");
  const [openMenuId, setOpenMenuId] = useState<string | null>(null);

  useEffect(() => {
    if (!openMenuId) return;
    const close = () => setOpenMenuId(null);
    window.addEventListener("click", close);
    return () => window.removeEventListener("click", close);
  }, [openMenuId]);

  const online = data.filter((r) => r.status === "online").length;
  const peers = data.reduce((s, r) => s + (r.activePeers ?? r.clients ?? 0), 0);
  const maxPeers = data.reduce((s, r) => s + (r.maxPeers ?? 0), 0);
  const rows = filter === "All" ? data : data.filter((r) => routerLabel(r.status) === filter);
  const up = (v?: boolean) => <Tag tone={v ? "g" : "r"}>{v ? "Up" : "Down"}</Tag>;

  async function checkRouter(name: string, id: string) {
    setOpenMenuId(null);
    const res = await refetch();
    const updated = res.data?.find((r) => r.id === id);
    if (updated?.status === "online") {
      notifySuccess(`${name} is online`, updated.heartbeat);
    } else {
      notifyError(`${name} is ${updated ? routerLabel(updated.status).toLowerCase() : "offline"}`, "Open details to inspect onboarding & heartbeat troubleshooting.");
    }
  }

  return (
    <>
      <ErrorNote error={error} />
      <Kpis
        loading={isLoading}
        items={[
          ["Total exit nodes", data.length, `${data.length - online} not online`],
          ["Online and eligible", online, `of ${data.length}`],
          ["Bandwidth", `${data.reduce((s, r) => s + (r.bandwidthMbps ?? 0), 0)} Mbps`, "total"],
          ["Peers", `${peers} / ${maxPeers}`, `${maxPeers ? Math.round((peers / maxPeers) * 100) : 0}% used`],
        ]}
      />
      <Panel span="s12" style={{ overflow: "visible" }}>
        <div className="head">
          <PillTabs options={FILTERS} value={filter} onChange={setFilter} />
          <button className="btn fill" onClick={() => nav.push("/routers/new")}>Add exit router</button>
        </div>
        <DataTable
          loading={isLoading}
          rows={rows}
          rowKey={(r) => r.id}
          text={(r) => `${r.name} ${r.site} ${r.address} ${r.model}`}
          empty="No exit routers yet. Add one to get started."
          columns={[
            { header: "Router and site", cell: (r) => <Who name={r.name} sub={r.site} /> },
            { header: "Health", cell: (r) => <Tag tone={routerTone(r.status)}>{routerLabel(r.status)}</Tag> },
            { header: "WAN / WG", cell: (r) => <>{up(r.wanUp ?? r.status !== "offline")} {up(r.tunnelUp ?? r.status === "online")}</> },
            { header: "Peer load", cell: (r) => <UsageBar value={r.activePeers ?? r.clients} max={r.maxPeers ?? 0} /> },
            { header: "Bandwidth", cell: (r) => (r.bandwidthMbps ? `${r.bandwidthMbps} Mbps` : "—") },
            { header: "CPU", cell: (r) => (r.cpuPercent != null ? `${r.cpuPercent}%` : "—") },
            { header: "Heartbeat", cell: (r) => <span className="dim">{r.heartbeat}</span> },
            {
              header: "",
              cell: (r) => (
                <div style={{ position: "relative", display: "inline-block" }} onClick={(e) => e.stopPropagation()}>
                  <button
                    type="button"
                    className="round"
                    style={{ width: 34, height: 34 }}
                    aria-label={`Actions for ${r.name}`}
                    onClick={() => setOpenMenuId((cur) => (cur === r.id ? null : r.id))}
                  >
                    <MoreVertical size={16} />
                  </button>
                  {openMenuId === r.id && (
                    <div className="pop-card" style={{ width: 200, padding: 8, top: "calc(100% + 6px)", right: 0 }}>
                      <button
                        type="button"
                        className="pop-item"
                        style={{ alignItems: "center", padding: "8px 10px" }}
                        onClick={() => { setOpenMenuId(null); nav.push(`/routers/${encodeURIComponent(r.id)}`); }}
                      >
                        <Eye size={15} />
                        <span>View details</span>
                      </button>
                      <button
                        type="button"
                        className="pop-item"
                        style={{ alignItems: "center", padding: "8px 10px" }}
                        onClick={() => { setOpenMenuId(null); nav.push(`/routers/${encodeURIComponent(r.id)}`); }}
                      >
                        <Settings2 size={15} />
                        <span>Configure / Provision</span>
                      </button>
                      <button
                        type="button"
                        className="pop-item"
                        style={{ alignItems: "center", padding: "8px 10px" }}
                        disabled={isFetching}
                        onClick={() => checkRouter(r.name, r.id)}
                      >
                        <RefreshCw size={15} />
                        <span>{r.status === "online" ? "Check status" : "Reconnect"}</span>
                      </button>
                    </div>
                  )}
                </div>
              ),
            },
          ]}
        />
      </Panel>
    </>
  );
}
