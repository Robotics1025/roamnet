# roamnet-api

Rust/Axum core API, structured as Clean Architecture (ports and adapters).

## Run locally

The API fails closed unless both independent secrets are supplied (each at least 32 characters,
distinct, with no surrounding whitespace). For local work, create random development-only values
rather than using lab or production credentials:

```bash
export ROAMNET_AGENT_API_KEY="$(openssl rand -hex 32)"
export ROAMNET_JWT_SECRET="$(openssl rand -hex 32)"
ROAMNET_BIND_ADDR=127.0.0.1:3000 cargo run
```

Both secrets can be supplied via `ROAMNET_AGENT_API_KEY_FILE` and `ROAMNET_JWT_SECRET_FILE`
instead of environment values. File contents must contain at least 32 characters and may end in a
newline. `ROAMNET_RADIUS_SECRET_FILE` is supported for the RADIUS disconnect secret. Do not log or
commit any of these values.

To create an initial administrator, set `ROAMNET_BOOTSTRAP_ADMIN_EMAIL` and
`ROAMNET_BOOTSTRAP_ADMIN_PASSWORD` (at least 12 characters). The account is created only if no user
with that email exists.

## HTTP security baseline

- Exact-origin CORS allowlist via comma-separated `ROAMNET_CORS_ORIGINS`; wildcard origins are
  rejected. Empty means browser cross-origin access is disabled. Only `https://` origins and
  `http://localhost` / `http://127.0.0.1` (development) are accepted.
- 64 KiB default request body cap (`ROAMNET_MAX_BODY_BYTES`, hard maximum 1 MiB), 10-second
  handler/body timeout (`ROAMNET_REQUEST_TIMEOUT_SECS`), and per-source-IP fixed-window limit
  (`ROAMNET_RATE_LIMIT_PER_MINUTE`, default 120). The API only trusts the socket peer address; it
  does not trust forwarded-IP headers.
- Authentication is JWT-based (15-minute access tokens, 30-day refresh tokens) with `customer` and
  `admin` roles. Public routes: `POST /users` (registration), `POST /auth/login`,
  `POST /auth/refresh`, `GET /plans`, `GET /nodes`, `/health`, `/ready`. Customer or admin access
  tokens are required for `POST /vpn`, `POST /vpn/connect`, and `POST /subscriptions/purchase`.
  Admin access tokens are required for user/session/plan/router/payment management,
  `POST /network-access`, and router bootstrap/deploy/provision. The dedicated
  `ROAMNET_AGENT_API_KEY` is required for `POST /agent/heartbeat`.
- Network provisioning stays fail-closed until its dependencies are set:
  `ROAMNET_RADIUS_DATABASE_URL` enables FreeRADIUS membership writes, `ROAMNET_AGENT_BASE_URL`
  enables commands to the Go agent, `ROAMNET_RADIUS_SECRET` enables RADIUS Disconnect-Requests,
  and `ROAMNET_WG_INTERFACE` plus the other `ROAMNET_WG_*` values (with `ROAMNET_DATABASE_URL`)
  enable WireGuard. Missing pieces return HTTP 503.
- Internal/persistence errors and authentication failures return generic JSON messages. Unknown
  paths return JSON 404s.
- `/health` is liveness; `/ready` is readiness after configuration and startup dependencies have
  initialized. Both are intentionally unauthenticated for internal probes.

## Configuration reference

| Variable | Required | Purpose |
|---|---|---|
| `ROAMNET_AGENT_API_KEY` / `_FILE` | yes | Agent heartbeat API key (≥32 chars, distinct from JWT secret) |
| `ROAMNET_JWT_SECRET` / `_FILE` | yes | JWT signing secret (≥32 chars) |
| `ROAMNET_BIND_ADDR` | no | Listen address, default `0.0.0.0:3000` |
| `ROAMNET_DATABASE_URL` | no | Primary PostgreSQL DSN; unset uses in-memory persistence (dev/test only) |
| `ROAMNET_DATABASE_MAX_CONNECTIONS` | no | Pool size, 1–100, default 10 |
| `ROAMNET_BOOTSTRAP_ADMIN_EMAIL` / `_PASSWORD` | no | One-time admin bootstrap |
| `ROAMNET_CORS_ORIGINS` | no | Comma-separated exact origins |
| `ROAMNET_MAX_BODY_BYTES` | no | 1024–1048576, default 65536 |
| `ROAMNET_REQUEST_TIMEOUT_SECS` | no | 1–120, default 10 |
| `ROAMNET_RATE_LIMIT_PER_MINUTE` | no | 1–100000, default 120 |
| `ROAMNET_AGENT_BASE_URL` / `_TIMEOUT_SECS` | no | Go edge agent URL and timeout (default 5s) |
| `ROAMNET_RADIUS_DATABASE_URL` | no | FreeRADIUS accounting/membership DB |
| `ROAMNET_RADIUS_SECRET` / `_FILE` | no | RADIUS Disconnect-Request secret (≥16 chars) |
| `ROAMNET_RADIUS_PORT` / `_TIMEOUT_MS` / `_MAX_ATTEMPTS` | no | RADIUS disconnect tuning |
| `ROAMNET_RADIUS_CIRCUIT_FAILURE_THRESHOLD` / `_CIRCUIT_OPEN_SECS` | no | Disconnect circuit breaker |
| `ROAMNET_WG_INTERFACE` | no | Enables WireGuard provisioning; requires `ROAMNET_DATABASE_URL` |
| `ROAMNET_WG_SERVER_PUBLIC_KEY`, `ROAMNET_WG_ENDPOINT`, `ROAMNET_WG_ADDRESS_POOL`, `ROAMNET_WG_STORAGE_KEY` | when WG enabled | WG server details; storage key is base64 of 32 bytes |
| `ROAMNET_WG_CLIENT_DNS`, `ROAMNET_WG_CLIENT_ALLOWED_IPS`, `ROAMNET_WG_PERSISTENT_KEEPALIVE` | no | WG client defaults |
| `ROAMNET_PUBLIC_API_URL`, `ROAMNET_WG_HUB_PUBLIC_KEY` | no | Rendered into router bootstrap scripts |

## Build and test

From the repository root:

```bash
./scripts/test.sh
./scripts/build-images.sh
```

Or in this directory, `cargo fmt --all -- --check && cargo test --locked`.

## Lab deployment

The lab Compose file builds this image from the repository root, keeps it on the existing isolated
`roamnet-lab` network, and publishes no ports. Generate `podman/api.env` from the external 0600
secrets file before starting the lab. Configure `ROAMNET_CORS_ORIGINS` only with exact HTTPS origins
(or localhost origins for development).

A production deployment must set `ROAMNET_DATABASE_URL`, keep secrets in 0600 files or a secret
manager, terminate TLS in front of the API, and verify migrations/backups before handling durable
data. See `docs/PRODUCTION.md` at the repository root.

## Layers

| Directory | Rule |
|---|---|
| `src/domain` | Pure entities, value objects, events, typed errors. No I/O. |
| `src/application` | Use cases + port traits. Depends on domain only. |
| `src/infrastructure` | Adapter implementations, including PostgreSQL and in-memory adapters. |
| `src/interfaces/http` | Axum DTOs, handlers, transport guards, and RBAC. |
| `src/main.rs` | Composition root. Only place concrete adapters are wired. |
