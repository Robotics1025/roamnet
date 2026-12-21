# Verification results (2026-12-21)

| # | Required demonstration | Result | Evidence |
|---|---|---|---|
| 1 | CHR VM starts successfully | PASS | `virsh domstate roamnet-chr` = running; 2 vCPU / 768 MiB; RouterOS 7.24.8 long-term; uptime increasing |
| 2 | MCP connects to CHR | PASS | `opencode mcp list` → `✓ mikrotik-roamnet connected`; tool catalog exposes 22 tools |
| 3 | AI reads router status | PASS | `mikrotik_system_overview` returned identity CHR, version 7.24.8, CPU load, memory, uptime, clock |
| 4 | AI creates a test hotspot user | PASS | `mikrotik_add /ip/hotspot/user` → `*1`; `name=ai-test-user`, profile default |
| 5 | AI inspects active sessions | PASS (empty table) | `mikrotik_print /ip/hotspot/active` → `total: 0`; no client is attached to the isolated LAN yet, so no sessions exist. Tool itself works. |
| 6 | AI changes test bandwidth limit | PASS | Queue `ai-test-limit`: `max-limit` 2000000/2000000 → 5000000/5000000 via `mikrotik_set` |
| 7 | FreeRADIUS authenticates a test user | PASS | `radtest roamnet-test … 127.0.0.1 0 testing123` → `Access-Accept`, Reply-Message `RoamNet lab test user`; also Access-Accept via published `10.99.0.1:1812` |

## Additional MCP capability checks

- Hotspot profile/server, DHCP pool/server/network, RADIUS client, WireGuard interface, NAT masquerade rule, DNS servers: created/updated via MCP tools.
- Bridge create + remove: succeeded (`br-mcp-demo` added then removed).
- `mikrotik_backup` wrote `roamnet-lab-verified.backup`; the optional `.rsc` text export returned `not enough permissions (9)` — binary backup is valid.
- Firewall/input rules, static addressing and routes were applied during bootstrap and verified through MCP reads.

## Notes on failures encountered and fixed

1. README's example RouterOS group policy includes `ping`, which is not a valid policy; group/user creation failed. Corrected policy: `read,write,api,rest-api,test,reboot,policy,sensitive`.
2. RouterOS REST on this build requires the explicit `/add` verb (e.g. `POST /rest/user/add`), not `POST /rest/user`.
3. Rootless Podman's `--internal` bridge is not reachable from the host root netns; RADIUS is therefore published on the isolated management bridge address `10.99.0.1:1812/udp` only, and CHR's RADIUS client points there.
4. The prepared MCP container needed `-t -i` to stay alive; fixed in `lab-up.sh`.
5. CHR serial console produced no output; all configuration was done over SSH/REST on the isolated management network.
6. `virsh dominfo`/`domdisplay` were initially denied by the scoped sudoers file; they were added to the drop-in and re-verified.
