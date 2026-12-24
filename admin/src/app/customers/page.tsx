"use client";

import { useState } from "react";
import { useRouter } from "next/navigation";
import { Eye } from "lucide-react";
import { useUsers } from "@/hooks/use-api";
import type { User } from "@/types/domain";
import { DataTable, ErrorNote, Kpis, Panel, PillTabs, Tag, Who, type Tone } from "@/components/console/ui";

const FILTERS = ["All", "Active", "Pending"] as const;
const tone: Record<User["status"], Tone> = { active: "g", pending: "y", suspended: "r" };
const label = (s: User["status"]) => s[0].toUpperCase() + s.slice(1);

export default function CustomersPage() {
  const nav = useRouter();
  const { data = [], isLoading, error } = useUsers();
  const [filter, setFilter] = useState<(typeof FILTERS)[number]>("All");

  const count = (s: User["status"]) => data.filter((u) => u.status === s).length;
  const rows = filter === "All" ? data : data.filter((u) => label(u.status) === filter);

  return (
    <>
      <ErrorNote error={error} />
      <Kpis
        loading={isLoading}
        items={[
          ["Customers", data.length, "registered via app"],
          ["Active", count("active"), "with active plan"],
          ["Pending", count("pending"), "no active plan"],
          ["With plans", data.filter((u) => u.plan !== "—").length, "running packages"],
        ]}
      />
      <Panel span="s12">
        <div className="head">
          <PillTabs options={FILTERS} value={filter} onChange={setFilter} />
        </div>
        <DataTable
          loading={isLoading}
          rows={rows}
          rowKey={(u) => u.id}
          text={(u) => `${u.name} ${u.email} ${u.plan}`}
          searchPlaceholder="Search customers…"
          empty="No customers yet."
          columns={[
            {
              header: "Customer",
              cell: (u) => (
                <button
                  type="button"
                  onClick={() => nav.push(`/customers/${encodeURIComponent(u.id)}`)}
                  style={{ background: "none", border: 0, padding: 0, color: "inherit", font: "inherit", cursor: "pointer", textAlign: "left" }}
                >
                  <Who name={u.name} initials={u.initials} sub={u.email} />
                </button>
              ),
            },
            { header: "Active plan", cell: (u) => u.plan || "—" },
            { header: "Status", cell: (u) => <Tag tone={tone[u.status]}>{label(u.status)}</Tag> },
            {
              header: "",
              cell: (u) => (
                <button type="button" className="btn" style={{ padding: "6px 12px", fontSize: 12, display: "inline-flex", alignItems: "center", gap: 5 }} onClick={() => nav.push(`/customers/${encodeURIComponent(u.id)}`)}>
                  <Eye size={13} /> View
                </button>
              ),
            },
          ]}
        />
      </Panel>
    </>
  );
}
