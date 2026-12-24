"use client";

import { useState } from "react";
import { Dialog as D } from "@base-ui/react/dialog";
import { Search, X } from "lucide-react";
import { useSearch } from "@/components/console-shell";

export function Panel({ span = "", className = "", style, children }: { span?: "s3" | "s5" | "s8" | "s12" | ""; className?: string; style?: React.CSSProperties; children: React.ReactNode }) {
  return <section className={`panel ${span} ${className}`} style={style}>{children}</section>;
}

export function Kpis({ items, loading }: { items: [string, React.ReactNode, React.ReactNode][]; loading?: boolean }) {
  return (
    <>
      {items.map(([title, value, note]) => (
        <Panel key={title} span="s3">
          <h2 className="h2">{title}</h2>
          {loading ? <div className="skel" style={{ height: 50, margin: "6px 0" }} /> : <div className="big">{value}</div>}
          <span className="dim">{note}</span>
        </Panel>
      ))}
    </>
  );
}

export type Tone = "g" | "y" | "r" | "n";
export const Tag = ({ tone = "g", children }: { tone?: Tone; children: React.ReactNode }) => <span className={`tag ${tone}`}>{children}</span>;

export function UsageBar({ value, max, unit = "" }: { value: number; max: number; unit?: string }) {
  const pct = max > 0 ? Math.min(100, (value / max) * 100) : 0;
  return (
    <span>
      <span className="track"><b style={{ width: `${pct}%` }} /></span>
      {value} / {max}{unit}
    </span>
  );
}

export function Ring({ pct, label }: { pct: number; label: string }) {
  return (
    <div className="ring" style={{ background: `conic-gradient(var(--orange) ${pct}%, #ffffff26 0)` }}>
      <div>{label}<div className="big">{Math.round(pct)}%</div></div>
    </div>
  );
}

export function Who({ name, initials, sub }: { name: string; initials?: string; sub?: string }) {
  return (
    <span>
      <span className="av">{initials || name.slice(0, 1).toUpperCase()}</span>
      {name} {sub && <span className="dim">{sub}</span>}
    </span>
  );
}

export const Empty = ({ children }: { children: React.ReactNode }) => <div className="empty">{children}</div>;

export function Line({ left, right }: { left: React.ReactNode; right: React.ReactNode }) {
  return <div className="line"><span>{left}</span><span>{right}</span></div>;
}

export function PillTabs<T extends string>({ options, value, onChange }: { options: readonly T[]; value: T; onChange: (v: T) => void }) {
  return (
    <div className="tabs" role="tablist">
      {options.map((o) => (
        <button key={o} role="tab" aria-selected={o === value} className={`btn ${o === value ? "fill" : ""}`} onClick={() => onChange(o)}>{o}</button>
      ))}
    </div>
  );
}

/** Generic table with inline search, pagination, and global search filter. */
export function DataTable<T>({ columns, rows, rowKey, text, empty = "Nothing here yet.", loading, searchPlaceholder = "Search…", pageSize = 5 }: {
  columns: { header: string; cell: (row: T) => React.ReactNode }[];
  rows: T[];
  rowKey: (row: T) => string;
  text: (row: T) => string;
  empty?: string;
  loading?: boolean;
  searchPlaceholder?: string;
  pageSize?: number;
}) {
  const globalQuery = useSearch();
  const [localQuery, setLocalQuery] = useState("");
  const [page, setPage] = useState(1);
  const q = (localQuery || globalQuery).trim().toLowerCase();
  const visible = q ? rows.filter((r) => text(r).toLowerCase().includes(q)) : rows;
  const totalPages = Math.max(1, Math.ceil(visible.length / pageSize));
  const safePage = Math.min(page, totalPages);
  const paged = visible.slice((safePage - 1) * pageSize, safePage * pageSize);

  return (
    <div>
      <div style={{ display: "flex", alignItems: "center", justifyContent: "space-between", gap: 12, marginTop: 14, flexWrap: "wrap" }}>
        <div style={{ position: "relative", width: "min(320px, 100%)" }}>
          <Search size={15} className="dim" style={{ position: "absolute", left: 14, top: "50%", transform: "translateY(-50%)", pointerEvents: "none" }} />
          <input
            className="pill-input"
            style={{ paddingLeft: 38, paddingRight: localQuery ? 34 : 16, paddingTop: 9, paddingBottom: 9, fontSize: 13 }}
            placeholder={searchPlaceholder}
            aria-label={searchPlaceholder}
            value={localQuery}
            onChange={(e) => {
              setLocalQuery(e.target.value);
              setPage(1);
            }}
          />
          {localQuery && (
            <button
              type="button"
              aria-label="Clear search"
              onClick={() => {
                setLocalQuery("");
                setPage(1);
              }}
              style={{ position: "absolute", right: 10, top: "50%", transform: "translateY(-50%)", background: "none", border: 0, color: "var(--dim)", cursor: "pointer", display: "grid", placeItems: "center" }}
            >
              <X size={14} />
            </button>
          )}
        </div>
        <span className="dim" style={{ fontSize: 12 }}>
          {visible.length === 0 ? "0 results" : `Showing ${(safePage - 1) * pageSize + 1}–${Math.min(safePage * pageSize, visible.length)} of ${visible.length}`}
        </span>
      </div>
      <table className="tbl">
        <thead><tr>{columns.map((c) => <th key={c.header}>{c.header}</th>)}</tr></thead>
        <tbody>
          {loading
            ? [0, 1, 2].map((i) => <tr key={i}><td colSpan={columns.length}><div className="skel" style={{ height: 28 }} /></td></tr>)
            : paged.length === 0
              ? <tr><td colSpan={columns.length} className="dim" style={{ textAlign: "center" }}>{q ? "No matches." : empty}</td></tr>
              : paged.map((r) => <tr key={rowKey(r)}>{columns.map((c) => <td key={c.header}>{c.cell(r)}</td>)}</tr>)}
        </tbody>
      </table>
      {totalPages > 1 && (
        <div style={{ display: "flex", alignItems: "center", justifyContent: "space-between", gap: 10, marginTop: 14, flexWrap: "wrap" }}>
          <span className="dim" style={{ fontSize: 12 }}>Page {safePage} of {totalPages}</span>
          <div style={{ display: "flex", gap: 6 }}>
            <button type="button" className="btn" style={{ padding: "6px 14px", fontSize: 12 }} disabled={safePage <= 1} onClick={() => setPage((p) => Math.max(1, p - 1))}>
              Previous
            </button>
            <button type="button" className="btn" style={{ padding: "6px 14px", fontSize: 12 }} disabled={safePage >= totalPages} onClick={() => setPage((p) => Math.min(totalPages, p + 1))}>
              Next
            </button>
          </div>
        </div>
      )}
    </div>
  );
}

export function Modal({ open, onOpenChange, title, children }: { open: boolean; onOpenChange: (o: boolean) => void; title: string; children: React.ReactNode }) {
  return (
    <D.Root open={open} onOpenChange={onOpenChange}>
      <D.Portal>
        <D.Backdrop className="dlg-backdrop" />
        <D.Popup className="dlg">
          <div className="dlg-head">
            <D.Title className="h2" style={{ fontSize: 20 }}>{title}</D.Title>
            <D.Close className="dlg-close" aria-label="Close">
              <X size={18} strokeWidth={1.8} />
            </D.Close>
          </div>
          {children}
        </D.Popup>
      </D.Portal>
    </D.Root>
  );
}

export function ErrorNote({ error }: { error: unknown }) {
  if (!error) return null;
  return <Panel span="s12"><Tag tone="r">Error</Tag> <span className="dim">{error instanceof Error ? error.message : "Could not load data"}</span></Panel>;
}
