# MikroTik MCP configuration (OpenCode)

## Source and audit

- Repository: https://github.com/RexGuard/MikroTik-MCP (public, MIT, TypeScript/Node 20+).
- Installed at `~/roamnet-lab/mikrotik-mcp` with `npm install` (builds `dist/` automatically).
- Dependencies: `@modelcontextprotocol/sdk`, `zod`; dev: `typescript`, `@types/node`.
- Transport: RouterOS v7 REST over HTTPS (`MIKROTIK_TRANSPORT=rest`, port 443).
- Code was reviewed: tool paths are validated by `assertCommand`; write/destructive tools carry MCP annotations; no credential logging found.

## Tools exposed (22)

Read: `mikrotik_list_devices`, `mikrotik_system_overview`, `mikrotik_interfaces`, `mikrotik_ip_addresses`, `mikrotik_routes`, `mikrotik_firewall_rules`, `mikrotik_dhcp_leases`, `mikrotik_wireless_clients`, `mikrotik_arp_table`, `mikrotik_logs`, `mikrotik_ping`, `mikrotik_traceroute`.

Write: `mikrotik_print`, `mikrotik_add`, `mikrotik_set`, `mikrotik_remove`, `mikrotik_set_enabled`, `mikrotik_run_command`, `mikrotik_firewall_add_rule`, `mikrotik_address_list`, `mikrotik_backup`, `mikrotik_reboot` (needs `confirm: true`).

Generic `mikrotik_add/set/remove/print/run_command` reach every RouterOS menu, so hotspot, RADIUS, queues, WireGuard, NAT and routing are all administrable.

## OpenCode wiring

Global config `~/.config/opencode/opencode.json` keeps the existing `chrome-devtools` server unchanged and adds:

```jsonc
"mcp": {
  "servers": {
    "mikrotik-roamnet": {
      "type": "local",
      "command": ["/home/robotics1025/roamnet-lab/scripts/mcp-mikrotik-wrapper.sh"],
      "timeout": { "startup": 45000, "catalog": 30000 }
    }
  }
}
```

The wrapper sources `~/roamnet-lab/etc/secrets.env` (mode 0600) and execs `node dist/src/index.js`. **No credentials are in OpenCode config, source code, or Git.** In Code Mode the tools appear as `tools.mikrotik_roamnet.<tool>(...)`.

Verify with:

```bash
opencode mcp list
```

## Router-side account

Dedicated user `mcp-admin` in group `mcp` with policies:
`read,write,api,rest-api,test,ping,reboot,policy,sensitive` — full administration of this dedicated test router. The built-in `admin` was given a separate random password and SSH is limited to 10.99.0.0/24.

## Rotating credentials

1. Edit `~/roamnet-lab/etc/secrets.env` (keep mode 0600).
2. Run `bash ~/roamnet-lab/scripts/generate-podman-env.sh` and `generate-freeradius-config.sh`.
3. Update the RouterOS user password (using `admin`) and restart OpenCode's MCP connection (`/mcps` if needed).
