"use client";

import { notifyConfirm, notifyError, notifySuccess, sendSystemPush } from "@/lib/notify";
import { useDisconnectSession, useSessions } from "@/hooks/use-api";
import { DataTable, ErrorNote, Kpis, Panel, Tag, Who } from "@/components/console/ui";

export default function SessionsPage() {
  const { data = [], isLoading, error } = useSessions();
  const disconnect = useDisconnectSession();

  const byRouter = data.reduce<Record<string, number>>((a, s) => ({ ...a, [s.router]: (a[s.router] ?? 0) + 1 }), {});
  const peak = Object.entries(byRouter).sort((a, b) => b[1] - a[1])[0];

  async function drop(id: string, user: string) {
    const confirmed = await notifyConfirm("Disconnect tunnel?", `This will terminate ${user}'s active WireGuard session.`, "Disconnect");
    if (!confirmed) return;
    try {
      await disconnect.mutateAsync(id);
      notifySuccess("Tunnel disconnected", user);
      sendSystemPush("Tunnel disconnected", `${user} was disconnected.`);
    } catch (err) {
      notifyError("Could not disconnect", err instanceof Error ? err.message : undefined);
    }
  }

  return (
    <>
      <ErrorNote error={error} />
      <Kpis
        loading={isLoading}
        items={[
          ["Active tunnels", data.length, "live now"],
          ["Exit routers in use", Object.keys(byRouter).length, "carrying traffic"],
          ["Peak exit node", peak?.[0] ?? "—", peak ? `${peak[1]} peers` : "no tunnels"],
          ["Locations", new Set(data.map((s) => s.location)).size, "distinct"],
        ]}
      />
      <Panel span="s12">
        <h2 className="h2">Active tunnels</h2>
        <DataTable
          loading={isLoading}
          rows={data}
          rowKey={(s) => s.id}
          text={(s) => `${s.user} ${s.router} ${s.ip} ${s.location}`}
          empty="No active tunnels right now."
          columns={[
            { header: "Customer", cell: (s) => <Who name={s.user} initials={s.initials} sub={s.location} /> },
            { header: "Exit router", cell: (s) => s.router },
            { header: "Tunnel IP", cell: (s) => <span className="font-mono">{s.ip}</span> },
            { header: "Data used", cell: (s) => s.usage },
            { header: "Started", cell: (s) => <>{s.startedAt} <span className="dim">· {s.duration}</span></> },
            { header: "Status", cell: () => <Tag>Active</Tag> },
            {
              header: "",
              cell: (s) => (
                <button className="btn danger" disabled={disconnect.isPending} onClick={() => drop(s.id, s.user)}>
                  Disconnect
                </button>
              ),
            },
          ]}
        />
      </Panel>
    </>
  );
}
