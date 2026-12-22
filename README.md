# Roamnet

**Buy once. Connect anywhere.**

A centralized roaming Wi-Fi billing and VPN platform.

## Technology

- Rust (core API — Axum + SQLx)
- Go (edge/network agent)
- FreeRADIUS
- WireGuard
- MikroTik
- PostgreSQL
- React
- Flutter

## Code layout

| Path | What it is |
|---|---|
| `api/` | Rust/Axum core API — Clean Architecture, ports and adapters. `cargo test` passes. |
| `agent/` | Go edge daemon for MikroTik sites — same layering. `go test ./...` passes. |
| `infra/mikrotik-lab/` | Isolated CHR/FreeRADIUS/PostgreSQL lab and host-resource MCP servers. |
| `PLAN.md` | Architecture and implementation plan. |

The API supports PostgreSQL-backed persistence when `ROAMNET_DATABASE_URL` is configured; without it,
it intentionally runs with in-memory adapters for local tests. The lab Compose configuration builds
and runs the API on the existing isolated network without publishing management ports. The Go agent
image is built separately and is not auto-started because it applies router changes.

Run `./scripts/test.sh` to format/test/build both services, and `./scripts/build-images.sh` to build
the API and agent images. See `api/README.md` for the HTTP security model and secret setup.
