# Installed components and status

| Component | Version / detail | Status |
|---|---|---|
| Ubuntu host | 24.04.5 LTS, x86_64, kernel 6.17.0-40 | Audited, unchanged |
| KVM / virtio | `/dev/kvm`, `kvm_intel`, VT-x | Available and used |
| libvirtd | 10.0.0 | active |
| libvirt networks | roamnet-mgmt/wan/lan, all `forward mode=none` | active, autostart, persistent |
| CHR VM | roamnet-chr, 2 vCPU, 768 MiB, 8 GiB thin qcow2, 3 virtio NICs | running |
| RouterOS | 7.24.8 long-term (official image, SHA256 verified) | reachable at 10.99.0.2 |
| CHR license | free p1 (1 Gbps cap), no key | active |
| Scoped sudoers | `/etc/sudoers.d/roamnet-lab`, root:root 0440 | installed, `visudo -c` OK |
| MikroTik MCP | RexGuard v0.1.0, Node 22, isolated npm project + built `dist/` | connected to OpenCode |
| Host-resources MCP | custom Node 22 server, 10 tools | connected as `roamnet-host-resources` |
| Filesystem MCP | official `@modelcontextprotocol/server-filesystem`, roots `/home/robotics1025` + `/tmp` | connected, 18 tools |
| OpenCode MCP entry | `mcp.servers.mikrotik-roamnet` + wrapper script | connected; 22 tools visible |
| Podman network | `roamnet-lab`, 10.99.3.0/24, `--internal` | active |
| Podman volume | `roamnet-postgres-data` | created, persistent |
| roamnet-postgres | postgres:17, 10.99.3.11 | Up, no published ports |
| roamnet-freeradius | 3.2.11-alpine, 10.99.3.10 | Up, 10.99.0.1:1812/udp only |
| roamnet-api | localhost/roamnet-api:latest (Rust/Axum), 10.99.3.12:3000 | Up, no published ports; `/health` and `/ready` ok |
| roamnet-mcp | node:22-alpine, 10.99.3.13 | Up (prepared stdio container) |
| Secrets | `etc/secrets.env` and generated env/config files | mode 0600, outside Git |
| Documentation | this `docs/` set | complete |

## Pre-existing infrastructure (preserved)

- `mtn-smsc`, `airtel-smsc` (both exited before work began), `pensive_kare` (running) — unchanged.
- Existing `postgres-data` volume and default `podman` bridge — unchanged.
- VirtualBox kernel modules — unchanged.
- `chrome-devtools` MCP server — unchanged and connected.
- Pre-existing broken `my-python-mcp` OpenCode entry — left untouched as requested; it was already failing before this work.

## Resource snapshot after install

- RAM: ~1.1 GiB available of 7.6 GiB (6.6 GiB used). Lab uses 768 MiB for CHR; expect swapping under load.
- Disk: 27 GiB free of 937 GiB (97% used). CHR qcow2 occupies ~45 MiB; container images added ~100–200 MiB.

## Re-verified 2026-12-24

- CHR VM `roamnet-chr` running, RouterOS 7.24.8 reachable via MCP at 10.99.0.2; mgmt/wan/lan
  interfaces and addresses 10.99.0.2/24, 10.99.1.2/24, 10.99.2.2/24 present.
- Podman services up: `roamnet-postgres` (10.99.3.11, healthy), `roamnet-freeradius`
  (10.99.3.10, 10.99.0.1:1812/udp), `roamnet-api` (10.99.3.12, no published ports),
  `roamnet-mcp` (10.99.3.13).
- `podman/api.env` generated from `etc/secrets.env` with JWT/agent key/RADIUS secret; weak
  `testing123` FreeRADIUS localhost secret removed.
- Host snapshot: 46 GiB free (95% used), 1.8 GiB RAM available, 1.2 GiB swap used.
- See `docs/PRODUCTION.md` in the repository for remaining production gaps.
