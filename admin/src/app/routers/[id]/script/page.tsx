"use client";

import Link from "next/link";
import { use, useState } from "react";
import { useRouter } from "next/navigation";
import { ArrowLeft, Check, ChevronRight, Copy, Download, Pencil, RotateCcw } from "lucide-react";
import { useRouterBootstrap, useRouters } from "@/hooks/use-api";
import { notifyError } from "@/lib/notify";
import { ErrorNote, Panel, Tag } from "@/components/console/ui";

export default function RouterScriptPage({ params }: { params: Promise<{ id: string }> }) {
  const { id } = use(params);
  const routerId = decodeURIComponent(id);
  const nav = useRouter();

  const routers = useRouters();
  const bootstrap = useRouterBootstrap(routerId);
  const [copied, setCopied] = useState(false);
  const [editing, setEditing] = useState(false);
  const [customScript, setCustomScript] = useState<string | null>(null);

  const router = (routers.data ?? []).find((r) => r.id === routerId);
  const activeScript = customScript ?? bootstrap.data?.script ?? "";

  async function copyScript() {
    if (!activeScript) return;
    try {
      await navigator.clipboard.writeText(activeScript);
      setCopied(true);
      setTimeout(() => setCopied(false), 2000);
    } catch {
      notifyError("Copy failed", "Select the script text manually to copy.");
    }
  }

  function downloadRsc() {
    if (!activeScript) return;
    const blob = new Blob([activeScript], { type: "text/plain;charset=utf-8" });
    const url = URL.createObjectURL(blob);
    const a = document.createElement("a");
    a.href = url;
    a.download = `${routerId}.rsc`;
    a.click();
    URL.revokeObjectURL(url);
  }

  return (
    <>
      <ErrorNote error={bootstrap.error} />

      <Panel span="s12" style={{ padding: "18px 24px" }}>
        <div className="head" style={{ alignItems: "center" }}>
          <div style={{ display: "flex", alignItems: "center", gap: 8, flexWrap: "wrap", fontSize: 13 }}>
            <button type="button" className="round" style={{ width: 36, height: 36 }} aria-label="Back to router details" onClick={() => nav.push(`/routers/${encodeURIComponent(routerId)}`)}>
              <ArrowLeft size={16} />
            </button>
            <Link href="/overview" className="dim">Dashboard</Link>
            <ChevronRight size={14} className="dim" />
            <Link href="/routers" className="dim">Exit Nodes</Link>
            <ChevronRight size={14} className="dim" />
            <Link href={`/routers/${encodeURIComponent(routerId)}`} className="dim">{router?.name ?? routerId}</Link>
            <ChevronRight size={14} className="dim" />
            <span style={{ fontWeight: 600 }}>Onboarding Script</span>
          </div>
          <div style={{ display: "flex", gap: 8, flexWrap: "wrap" }}>
            {customScript !== null && (
              <button type="button" className="btn" onClick={() => setCustomScript(null)} style={{ display: "inline-flex", alignItems: "center", gap: 6 }}>
                <RotateCcw size={14} /> Reset
              </button>
            )}
            <button type="button" className="btn" onClick={() => setEditing((v) => !v)} disabled={!activeScript} style={{ display: "inline-flex", alignItems: "center", gap: 6 }}>
              <Pencil size={14} /> {editing ? "Preview" : "Edit script"}
            </button>
            <button type="button" className="btn" onClick={copyScript} disabled={!activeScript} style={{ display: "inline-flex", alignItems: "center", gap: 6 }}>
              {copied ? <Check size={14} /> : <Copy size={14} />} {copied ? "Copied" : "Copy"}
            </button>
            <button type="button" className="btn fill" onClick={downloadRsc} disabled={!activeScript} style={{ display: "inline-flex", alignItems: "center", gap: 6 }}>
              <Download size={14} /> Download .rsc
            </button>
          </div>
        </div>
      </Panel>

      <Panel span="s12" style={{ padding: "28px" }}>
        <div className="head" style={{ marginBottom: 14, alignItems: "center" }}>
          <div>
            <h2 className="h2" style={{ fontSize: 18 }}>{router?.name ?? routerId} · {routerId}.rsc</h2>
            <span className="dim" style={{ fontSize: 12 }}>
              {activeScript.split("\n").length} lines · {activeScript.length.toLocaleString()} bytes
            </span>
          </div>
          {customScript !== null && <Tag tone="y">Modified</Tag>}
        </div>

        {bootstrap.isLoading ? (
          <div className="skel" style={{ height: 260 }} />
        ) : editing ? (
          <textarea
            className="font-mono"
            aria-label="Edit .rsc onboarding script"
            rows={18}
            value={activeScript}
            onChange={(e) => setCustomScript(e.target.value)}
            style={{
              width: "100%",
              background: "var(--pre)",
              color: "var(--text)",
              border: "1px solid var(--outline)",
              padding: 16,
              borderRadius: 16,
              fontSize: 13,
              lineHeight: 1.55,
              resize: "vertical",
              outline: "none",
              maxHeight: "65svh",
            }}
          />
        ) : (
          <pre style={{ whiteSpace: "pre-wrap", background: "var(--pre)", padding: 18, borderRadius: 16, fontSize: 13, lineHeight: 1.55, maxHeight: "65svh", overflow: "auto" }}>
            {activeScript}
          </pre>
        )}
      </Panel>
    </>
  );
}
