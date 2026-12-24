"use client";

import { HelpCircle, KeyRound, Router as RouterIcon, Terminal } from "lucide-react";
import { Line, Panel } from "@/components/console/ui";

export default function HelpPage() {
  return (
    <>
      <Panel span="s8">
        <div style={{ display: "flex", alignItems: "center", gap: 10, marginBottom: 14 }}>
          <div className="round"><RouterIcon size={20} /></div>
          <h2 className="h2">How router onboarding works</h2>
        </div>
        <Line left="1. Register the exit node" right={<span className="dim">Saves identity, management IP, max peers, and bandwidth</span>} />
        <Line left="2. Apply the .rsc script" right={<span className="dim">Configures WireGuard, egress NAT, and 30s heartbeat</span>} />
        <Line left="3. Live telemetry &amp; peers" right={<span className="dim">Router reports active peers, WAN, tunnel, and CPU every 30s</span>} />
        <Line left="4. Automatic online status" right={<span className="dim">Flips from Attention to Online once the first heartbeat arrives</span>} />
      </Panel>

      <Panel span="s5">
        <div style={{ display: "flex", alignItems: "center", gap: 10, marginBottom: 14 }}>
          <div className="round"><Terminal size={20} /></div>
          <h2 className="h2">SSH &amp; cable deployment</h2>
        </div>
        <p className="dim" style={{ fontSize: 13, lineHeight: 1.6 }}>
          You can paste the generated <code>.rsc</code> script into WinBox/WebFig Terminal, download and import it over SSH, or connect via the local management bridge (<code>10.99.0.0/24</code>) when provisioning a physical router by cable.
        </p>
      </Panel>

      <Panel span="s12">
        <div style={{ display: "flex", alignItems: "center", gap: 10, marginBottom: 10 }}>
          <div className="round"><KeyRound size={20} /></div>
          <h2 className="h2">Capacity, billing &amp; WireGuard peers</h2>
        </div>
        <div className="line" style={{ fontSize: 13 }}>
          <span>Active WireGuard peers</span>
          <span className="dim">Reported automatically by the router heartbeat and synced when customers connect</span>
        </div>
        <div className="line" style={{ fontSize: 13 }}>
          <span>Router bandwidth &amp; max peers</span>
          <span className="dim">Configured per exit node so the hub balances load across healthy routers</span>
        </div>
        <div className="line" style={{ fontSize: 13, borderBottom: 0 }}>
          <span style={{ display: "inline-flex", alignItems: "center", gap: 6 }}><HelpCircle size={14} /> Billing &amp; data usage</span>
          <span className="dim">Tracked via FreeRADIUS accounting &amp; recorded payments in real time</span>
        </div>
      </Panel>
    </>
  );
}
