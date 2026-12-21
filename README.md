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

Both services currently use in-memory/fake adapters at the outer boundary so they run and test
without external systems. The SQLx/PostgreSQL and real RouterOS adapters are next.
