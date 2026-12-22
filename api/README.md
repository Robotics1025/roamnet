# roamnet-api

Rust/Axum core API, structured as Clean Architecture (ports and adapters).

## Run locally

The API fails closed unless all four independent secrets are supplied. For local work, create random development-only values rather than using lab or production credentials:

```bash
export ROAMNET_AGENT_API_KEY="$(openssl rand -hex 32)"
export ROAMNET_ADMIN_TOKEN="$(openssl rand -hex 32)"
export ROAMNET_CUSTOMER_TOKEN="$(openssl rand -hex 32)"
export ROAMNET_JWT_SECRET="$(openssl rand -hex 32)"
ROAMNET_BIND_ADDR=127.0.0.1:3000 cargo run
```

Secrets can be supplied through the corresponding `_FILE` variables (including `ROAMNET_JWT_SECRET_FILE`) instead of environment values. File contents must contain at least 32 characters and may end in a newline. Do not log or commit either form.

## HTTP security baseline

- Exact-origin CORS allowlist via comma-separated `ROAMNET_CORS_ORIGINS`; wildcard origins are rejected. Empty means browser cross-origin access is disabled.
- 64 KiB default request body cap (`ROAMNET_MAX_BODY_BYTES`, hard maximum 1 MiB), 10-second handler/body timeout (`ROAMNET_REQUEST_TIMEOUT_SECS`), and per-source-IP fixed-window limit (`ROAMNET_RATE_LIMIT_PER_MINUTE`, default 120). The API only trusts the socket peer address; it does not trust forwarded-IP headers.
- Role-based route gates: public registration and plan listing; customer token for voucher redemption; admin token for user/voucher/RouterOS listings and payment writes; dedicated API key for agent heartbeats. Tokens are opaque bootstrap secrets, not end-user sessions. Replace them with per-user identity/session tokens before exposing customer accounts broadly.
- Internal/persistence errors and authentication failures return generic JSON messages. Unknown paths return JSON 404s.
- `/health` is liveness; `/ready` is readiness after configuration and startup dependencies have initialized. Both are intentionally unauthenticated for internal probes.

## Build and test

From the repository root:

```bash
./scripts/test.sh
./scripts/build-images.sh
```

Or in this directory, `cargo fmt --all -- --check && cargo test --locked`.

## Lab deployment

The lab Compose file builds this image from the repository root, keeps it on the existing isolated `roamnet-lab` network, and publishes no ports. Generate `podman/api.env` from the external 0600 secrets file before starting the lab. Required secrets are `ROAMNET_AGENT_API_KEY`, `ROAMNET_ADMIN_TOKEN`, and `ROAMNET_CUSTOMER_TOKEN`, all distinct and at least 32 characters. Configure `ROAMNET_CORS_ORIGINS` only with exact HTTPS origins (or localhost origins for development).

The API can connect to PostgreSQL using `ROAMNET_DATABASE_URL`; without it, the in-memory adapter is used. A production deployment must set this variable and verify migrations/backups before handling durable data.

## Layers

| Directory | Rule |
|---|---|
| `src/domain` | Pure entities, value objects, events, typed errors. No I/O. |
| `src/application` | Use cases + port traits. Depends on domain only. |
| `src/infrastructure` | Adapter implementations, including PostgreSQL and in-memory adapters. |
| `src/interfaces/http` | Axum DTOs, handlers, transport guards, and RBAC. |
| `src/main.rs` | Composition root. Only place concrete adapters are wired. |
