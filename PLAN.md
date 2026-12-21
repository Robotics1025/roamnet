# Roamnet — Implementation Plan (No Python)

## Decision
Python/FastAPI is removed. The platform uses **Rust** for the core backend and **Go** for the edge/network agent.

## Architecture

```
React Admin  ─┐
Flutter App  ─┼──> Rust API (Axum) ──> PostgreSQL
MikroTik     ─┘          │
                         ├──> FreeRADIUS (auth / accounting)
                         ├──> WireGuard (key provisioning)
                         └──> Go agent (router sync / telemetry)
```

- **Rust (Axum + SQLx)** — billing, users, vouchers, sessions, payments, VPN key provisioning, admin API.
- **Go agent** — lightweight daemon near routers: MikroTik API sync, usage reporting, health checks.
- **FreeRADIUS** — authentication and RADIUS accounting (unchanged, C).
- **WireGuard** — encrypted tunnels (unchanged, kernel).
- **PostgreSQL** — single source of truth.
- **React** — admin dashboard.
- **Flutter** — customer mobile app.

## Phases

1. **Foundation**
   - Rust workspace with Axum, SQLx, JWT auth, migrations.
   - PostgreSQL schema: users, plans, vouchers, sessions, payments, devices, vpn_keys.
2. **Identity & billing**
   - Registration, login, plan selection, voucher redemption, payment records.
3. **Network integration**
   - FreeRADIUS client/user provisioning from the Rust API.
   - WireGuard key generation + config push.
   - Go agent for MikroTik hotspot/queue management.
4. **Clients**
   - React admin dashboard.
   - Flutter app: buy plan, connect, view usage.
5. **Hardening & scale**
   - Observability, rate limiting, backups, CI/CD, load tests.

## Repository layout (target)

```
roamnet/
  README.md
  PLAN.md
  api/            # Rust (Axum + SQLx)
  agent/          # Go edge agent
  web/            # React admin
  mobile/         # Flutter app
  infra/          # Docker Compose, FreeRADIUS + WireGuard config, migrations
```
