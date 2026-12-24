"use client";

import { useRouter } from "next/navigation";
import { usePayments, useUsers } from "@/hooks/use-api";
import { DataTable, ErrorNote, Kpis, Panel, Tag } from "@/components/console/ui";

export default function IncomePage() {
  const nav = useRouter();
  const { data = [], isLoading, error } = usePayments();
  const users = useUsers();

  const totalCents = data.reduce((s, p) => s + p.amountCents, 0);
  const currency = data[0]?.currency ?? "UGX";
  const avgCents = data.length ? Math.round(totalCents / data.length) : 0;

  const customerName = (userId: string) => {
    const u = (users.data ?? []).find((x) => x.id === userId);
    return u ? u.name : userId;
  };

  return (
    <>
      <ErrorNote error={error} />
      <Kpis
        loading={isLoading}
        items={[
          ["Total income", `${currency} ${(totalCents / 100).toLocaleString()}`, `${data.length} app payments`],
          ["Payments", data.length, "completed transactions"],
          ["Average payment", `${currency} ${(avgCents / 100).toLocaleString()}`, "per transaction"],
          ["Customers", users.data?.length ?? 0, "registered via app"],
        ]}
      />

      <Panel span="s12">
        <div className="head">
          <div>
            <h2 className="h2">Income ledger</h2>
            <span className="dim">Payments received from the customer app</span>
          </div>
        </div>
        <DataTable
          loading={isLoading}
          rows={data}
          rowKey={(p) => p.id}
          text={(p) => `${p.reference} ${customerName(p.userId)} ${p.currency} ${p.status}`}
          searchPlaceholder="Search reference or customer…"
          empty="No income recorded yet."
          columns={[
            { header: "Reference", cell: (p) => <span className="font-mono">{p.reference}</span> },
            {
              header: "Customer",
              cell: (p) => (
                <button
                  type="button"
                  onClick={() => nav.push(`/customers/${encodeURIComponent(p.userId)}`)}
                  style={{ background: "none", border: 0, padding: 0, color: "inherit", font: "inherit", cursor: "pointer", textDecoration: "underline", textUnderlineOffset: 3 }}
                >
                  {customerName(p.userId)}
                </button>
              ),
            },
            { header: "Amount", cell: (p) => <strong>{p.currency} {(p.amountCents / 100).toLocaleString()}</strong> },
            { header: "Status", cell: (p) => <Tag tone="g">{p.status}</Tag> },
            { header: "Recorded", cell: (p) => <span className="dim">{p.recordedAt}</span> },
          ]}
        />
      </Panel>
    </>
  );
}
