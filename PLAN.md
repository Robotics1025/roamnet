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

## Backend plan

The backend is a **modular Rust monolith** (one Axum service, clear modules) plus a small **Go agent** per site. Starting monolithic avoids network hops between internal services while keeping the code organized; the agent stays separate because it runs next to the router.

### Services

| Service | Language | Responsibility |
|---|---|---|
| `api/` | Rust + Axum + SQLx + Tokio | All HTTP APIs, auth, billing, provisioning, admin |
| `agent/` | Go | MikroTik sync, heartbeat, usage reporting, config apply |
| `db` | PostgreSQL | App data + FreeRADIUS accounting tables |

### Rust API modules

```
api/src/
  main.rs          # Axum server, routing, config
  config.rs        # env config, DB URL, JWT secret
  db.rs            # SQLx pool + migrations
  error.rs         # unified error type -> HTTP responses
  auth/            # JWT, Argon2 password hashing, roles
  users/           # registration, profile, KYC-lite fields
  plans/           # plans, prices, data limits, speed limits
  vouchers/        # generate/redeem vouchers
  payments/        # payment records + gateway/webhook stub
  sessions/        # usage from radacct, active sessions
  network/         # FreeRADIUS provisioning, WireGuard keys, agent commands
  admin/           # dashboards, user/session management
  agent_api/       # authenticated endpoints for the Go agent
```

### Core tables

- `users`, `roles`, `sessions_auth`
- `plans`, `subscriptions`
- `vouchers`, `payments`
- `devices`, `vpn_keys`
- `audit_logs`
- FreeRADIUS tables in the same DB: `radcheck`, `radusergroup`, `radacct`

### Key endpoints

```
POST   /auth/register
POST   /auth/login
GET    /me
GET    /me/usage
GET    /plans
POST   /vouchers/redeem
POST   /payments/record
POST   /vpn/provision
GET    /admin/users
GET    /admin/sessions
POST   /agent/heartbeat        # agent-scoped auth
POST   /agent/usage            # agent-scoped auth
```

### Main flow

1. Customer registers → JWT issued.
2. Customer buys/redeems a plan → Rust records payment/subscription.
3. Rust provisions FreeRADIUS user (`radcheck`/`radusergroup`) and generates WireGuard keys.
4. Rust tells the Go agent → agent applies hotspot/queue/VPN config on MikroTik.
5. Customer connects → FreeRADIUS authenticates → `radacct` records usage.
6. Rust reads `radacct` → Flutter/React show live usage.

### Security

- JWT access tokens; refresh tokens stored hashed.
- Argon2id password hashing.
- Agent auth via API key or mTLS, never customer JWT.
- Admin role separated from customer role.
- All provisioning actions written to `audit_logs`.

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
