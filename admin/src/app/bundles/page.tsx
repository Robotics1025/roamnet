"use client";

import { useState } from "react";
import { Pencil, Trash2 } from "lucide-react";
import { notifyConfirm, notifyError, notifySuccess, sendSystemPush } from "@/lib/notify";
import { useCreatePlan, useDeletePlan, usePlans, useUpdatePlan } from "@/hooks/use-api";
import type { Plan } from "@/types/domain";
import { ErrorNote, Line, Modal, Panel, Tag } from "@/components/console/ui";

const FIELDS = [
  ["name", "Plan name (e.g. Day Pass)"],
  ["price", "Price (UGX)"],
  ["hours", "Duration (hours, e.g. 24 = 1 day, 72 = 3 days)"],
  ["mbps", "Speed limit (Mbps)"],
] as const;

export default function BundlesPage() {
  const { data = [], isLoading, error } = usePlans();
  const create = useCreatePlan();
  const update = useUpdatePlan();
  const remove = useDeletePlan();
  const [open, setOpen] = useState(false);
  const [editing, setEditing] = useState<Plan | null>(null);
  const [form, setForm] = useState<Record<string, string>>({});
  const [active, setActive] = useState(true);

  function openCreate() {
    setEditing(null);
    setForm({});
    setActive(true);
    setOpen(true);
  }

  function openEdit(p: Plan) {
    setEditing(p);
    setForm({
      name: p.name,
      price: p.priceCents != null ? String(p.priceCents / 100) : "",
      hours: p.durationSeconds != null ? String(Math.round(p.durationSeconds / 3600)) : "24",
      mbps: p.speedLimitKbps != null ? String(Math.round(p.speedLimitKbps / 1000)) : "10",
    });
    setActive(p.status === "active");
    setOpen(true);
  }

  async function submit(e: React.FormEvent) {
    e.preventDefault();
    const payload = {
      name: form.name ?? "",
      priceCents: Math.round(Number(form.price) * 100),
      currency: editing?.currency ?? "UGX",
      dataLimitBytes: 1_099_511_627_776,
      durationSeconds: Math.round(Number(form.hours) * 3600),
      speedLimitKbps: Math.round(Number(form.mbps) * 1000),
    };
    try {
      if (editing) {
        await update.mutateAsync({ id: editing.id, input: { ...payload, active } });
        notifySuccess("Plan updated", payload.name);
      } else {
        await create.mutateAsync(payload);
        notifySuccess("Plan created", payload.name);
        sendSystemPush("Plan created", `${payload.name} is now live.`);
      }
      setForm({});
      setEditing(null);
      setOpen(false);
    } catch (err) {
      notifyError(editing ? "Could not update plan" : "Could not create plan", err instanceof Error ? err.message : undefined);
    }
  }

  async function handleDelete(p: Plan) {
    const ok = await notifyConfirm("Delete plan?", `Remove "${p.name}" from sellable duration plans?`, "Delete");
    if (!ok) return;
    try {
      await remove.mutateAsync(p.id);
      notifySuccess("Plan deleted", p.name);
    } catch (err) {
      notifyError("Could not delete plan", err instanceof Error ? err.message : undefined);
    }
  }

  const busy = create.isPending || update.isPending;

  return (
    <>
      <ErrorNote error={error} />
      <Panel span="s12">
        <div className="head" style={{ alignItems: "center" }}>
          <div><h2 className="h2">Duration plans</h2><span className="dim">{data.length} unlimited duration plans</span></div>
          <button className="btn fill" onClick={openCreate}>Create plan</button>
        </div>
      </Panel>

      {isLoading && [0, 1, 2].map((i) => <Panel key={i}><div className="skel" style={{ height: 300 }} /></Panel>)}
      {data.map((p) => (
        <Panel key={p.id}>
          <div className="head">
            <h2 className="h2">{p.name}</h2>
            <Tag tone={p.status === "draft" ? "y" : "g"}>{p.status === "draft" ? "Draft" : "Active"}</Tag>
          </div>
          <div className="money"><span>Price</span><div className="big">{p.price}</div></div>
          <Line left="Data" right={p.allowance} />
          <Line left="Duration" right={p.period} />
          <div style={{ display: "flex", gap: 8, marginTop: 16 }}>
            <button type="button" className="btn" style={{ flex: 1, display: "inline-flex", alignItems: "center", justifyContent: "center", gap: 6 }} onClick={() => openEdit(p)}>
              <Pencil size={14} /> Edit
            </button>
            <button type="button" className="btn danger" style={{ padding: "10px 14px", display: "inline-flex", alignItems: "center", justifyContent: "center" }} aria-label={`Delete ${p.name}`} disabled={remove.isPending} onClick={() => handleDelete(p)}>
              <Trash2 size={14} />
            </button>
          </div>
        </Panel>
      ))}

      <Modal open={open} onOpenChange={setOpen} title={editing ? `Edit ${editing.name}` : "Create duration plan"}>
        <form onSubmit={submit}>
          {FIELDS.map(([key, label]) => (
            <input
              key={key}
              className="pill-input"
              placeholder={label}
              aria-label={label}
              required
              type={key === "name" ? "text" : "number"}
              min={key === "name" ? undefined : 1}
              step="any"
              value={form[key] ?? ""}
              onChange={(e) => setForm((f) => ({ ...f, [key]: e.target.value }))}
            />
          ))}
          {editing && (
            <select
              className="pill-input"
              aria-label="Plan status"
              value={active ? "active" : "draft"}
              onChange={(e) => setActive(e.target.value === "active")}
            >
              <option value="active">Active</option>
              <option value="draft">Draft (hidden)</option>
            </select>
          )}
          <button className="btn fill" style={{ width: "100%" }} disabled={busy}>
            {busy ? "Saving…" : editing ? "Save changes" : "Create plan"}
          </button>
        </form>
      </Modal>
    </>
  );
}
