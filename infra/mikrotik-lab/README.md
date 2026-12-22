# RoamNet MikroTik AI Network Lab

An isolated RouterOS test environment on an Ubuntu 24.04 laptop:

- **CHR VM** (KVM/libvirt): RouterOS 7.24.8 long-term, three isolated host-only networks.
- **MikroTik MCP** (RexGuard): stdio MCP server, connected to OpenCode.
- **Podman services**: FreeRADIUS, PostgreSQL, MCP container, and the Rust/Axum API built from this repository. The Go RouterOS provisioning agent is built separately and is never started automatically by the lab.

All lab traffic stays in `10.99.0.0/16`; no lab port is published to your home/Wi-Fi network.

## Quick start

```bash
ROAMNET_SOURCE_DIR="$PWD" ~/roamnet-lab/scripts/lab-up.sh  # build API and start the isolated lab
~/roamnet-lab/scripts/lab-down.sh                         # stop everything (keeps data)
```

## Layout

| Path | Purpose |
|---|---|
| `images/` | Official CHR image and 8 GiB thin qcow2 disk |
| `virt/` | libvirt network and domain XML |
| `mikrotik-mcp/` | MCP source (git clone) + built `dist/` |
| `host-resources-mcp/` | MCP server exposing host libvirt, Podman, USB, serial, disks, filesystem |
| `scripts/` | bootstrap, start/stop, config generation |
| `etc/secrets.env` | **0600** single source of truth for credentials |
| `podman/` | compose reference, generated env/config, volumes |
| `docs/` | installation, topology, IPs, MCP, operations, troubleshooting |

## Safety

- `etc/secrets.env`, `podman/*.env`, and `podman/generated/*` are mode 0600 and are not for Git.
- RouterOS API is restricted to `10.99.0.0/24` and uses HTTPS with a self-signed lab certificate.
- Existing Kannel/SMPPsim/Kali containers are never touched.

Host/libvirt/Podman/USB/serial/filesystem exposure is documented in `docs/RESOURCE-ACCESS.md`.

Full docs: `docs/INSTALL.md`.
