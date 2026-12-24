"use client";

import Link from "next/link";
import { use } from "react";
import { useRouter } from "next/navigation";
import { ArrowLeft, ChevronRight } from "lucide-react";
import { useCustomerDetails } from "@/hooks/use-api";
import { DataTable, ErrorNote, Line, Panel, Tag } from "@/components/console/ui";

export default function CustomerDetailPage({ params }: { params: Promise<{ id: string }> }) {
  const { id } = use(params);
  const customerId = decodeURIComponent(id);
  const nav = useRouter();
  const { data, isLoading, error } = useCustomerDetails(customerId);

  return (
    <>
      <ErrorNote error={error} />

      <Panel span="s12" style={{ padding: "18px 24px" }}>
        <div className="head" style={{ alignItems: "center" }}>
          <div style={{ display: "flex", alignItems: "center", gap: 8, fontSize: 13 }}>
            <button type="button" className="round" style={{ width: 36, height: 36 }} aria-label="Back to customers" onClick={() => nav.push("/customers")}>
              <ArrowLeft size={16} />
            </button>
            <Link href="/overview" className="dim">Dashboard</Link>
            <ChevronRight size={14} className="dim" />
            <Link href="/customers" className="dim">Customers</Link>
            <ChevronRight size={14} className="dim" />
            <span style={{ fontWeight: 600 }}>{data?.displayName ?? customerId}</span>
          </div>
          <Tag tone={data?.activeSubscription ? "g" : "y"}>
            {data?.activeSubscription ? "Active plan" : "No active plan"}
          </Tag>
        </div>
      </Panel>

      <Panel span="s5">
        <h2 className="h2" style={{ marginBottom: 12 }}>Customer profile</h2>
        {isLoading ? (
          <div className="skel" style={{ height: 150 }} />
        ) : (
          <>
            <Line left="Name" right={data?.displayName ?? "—"} />
            <Line left="Email" right={<span className="dim">{data?.email ?? "—"}</span>} />
            <Line left="Customer ID" right={<span className="font-mono">{data?.id ?? customerId}</span>} />
            <Line left="Payments" right={data?.payments.length ?? 0} />
          </>
        )}
      </Panel>

      <Panel span="s8">
        <h2 className="h2" style={{ marginBottom: 12 }}>Active package</h2>
        {isLoading ? (
          <div className="skel" style={{ height: 150 }} />
        ) : data?.activeSubscription ? (
          <>
            <Line left="Plan" right={<strong>{data.activeSubscription.planName ?? data.activeSubscription.planId}</strong>} />
            <Line left="Data" right={<Tag tone="g">Unlimited</Tag>} />
            <Line
              left="Duration"
              right={data.activeSubscription.durationSeconds ? `${Math.round(data.activeSubscription.durationSeconds / 3600)} hours` : "—"}
            />
            <Line left="Expires at" right={<span className="dim">{data.activeSubscription.expiresAt}</span>} />
            <Line left="Status" right={<Tag tone="g">{data.activeSubscription.status}</Tag>} />
          </>
        ) : (
          <div className="empty">This customer does not have an active package running right now.</div>
        )}
      </Panel>

      <Panel span="s12">
        <h2 className="h2">Payment history</h2>
        <DataTable
          loading={isLoading}
          rows={data?.payments ?? []}
          rowKey={(p) => p.id}
          text={(p) => `${p.reference} ${p.currency} ${p.status}`}
          searchPlaceholder="Search payments…"
          empty="No payments recorded for this customer yet."
          columns={[
            { header: "Reference", cell: (p) => <span className="font-mono">{p.reference}</span> },
            { header: "Amount", cell: (p) => `${p.currency} ${(p.amountCents / 100).toLocaleString()}` },
            { header: "Status", cell: (p) => <Tag tone="g">{p.status}</Tag> },
            { header: "Recorded at", cell: (p) => <span className="dim">{p.recordedAt}</span> },
          ]}
        />
      </Panel>
    </>
  );
}
