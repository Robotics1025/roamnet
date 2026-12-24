# RoamNet production readiness

This document describes what is required to run RoamNet beyond the isolated lab, and what is
already in place versus what still needs work.

## Verified baseline

- `./scripts/test.sh` passes: `cargo fmt --check`, `cargo test --locked` (52 Rust tests),
  `go test ./...`, `go vet ./...`, Go build.
- CI (`.github/workflows/ci.yml`) runs backend format/tests/build and admin typecheck/build.
- `admin`: `pnpm exec tsc --noEmit` and `pnpm build` pass.
- Isolated lab: `roamnet-chr` (RouterOS 7.24.8) reachable at `10.99.0.2`, Postgres 17 healthy,
  FreeRADIUS 3.2.11 ready, API `/health` and `/ready` returning ok on `10.99.3.12:3000`.

## Secrets and configuration

- Required API secrets: `ROAMNET_AGENT_API_KEY` and `ROAMNET_JWT_SECRET`, each >=32 characters and
  distinct. Prefer the `*_FILE` variants (`ROAMNET_AGENT_API_KEY_FILE`, `ROAMNET_JWT_SECRET_FILE`,
  `ROAMNET_RADIUS_SECRET_FILE`) with 0600 files or a secret manager. Never commit `.env` files.
- Bootstrap the first admin once with `ROAMNET_BOOTSTRAP_ADMIN_EMAIL` and
  `ROAMNET_BOOTSTRAP_ADMIN_PASSWORD` (>=12 characters); remove them afterwards.
- Fail-closed provisioning: leave `ROAMNET_RADIUS_DATABASE_URL`, `ROAMNET_AGENT_BASE_URL`,
  `ROAMNET_RADIUS_SECRET`, and `ROAMNET_WG_*` unset until each integration is actually deployed.
  Missing dependencies return HTTP 503 rather than silently succeeding.
- Validate `ROAMNET_CORS_ORIGINS` as an exact HTTPS allowlist; wildcards and non-localhost HTTP
  origins are rejected by config validation.

## Data persistence

- `ROAMNET_DATABASE_URL` **must** be set in production; without it the API uses in-memory adapters
  and all data is lost on restart.
- SQLx migrations in `api/migrations/` run automatically at startup. Run them against a staging
  database first, and take a backup before any upgrade.
- Back up the Postgres volume (`roamnet-postgres-data`) on a schedule and test restores. The lab
  has no automated backup yet.
- Note: the database still contains a legacy `vouchers` table; vouchers are no longer part of the
  API domain or HTTP routes.

## Network and TLS

- The lab network (`roamnet-lab`, `10.99.3.0/24`, `forward mode=none`) publishes no API or database
  ports. Keep it that way; never expose router management, Postgres, or the API directly to the LAN.
- In production, terminate TLS at a reverse proxy (Caddy/Nginx/Envoy) in front of the API with
  HSTS, modern TLS 1.2/1.3 ciphers, and access logging. Set `ROAMNET_PUBLIC_API_URL` to the public
  HTTPS origin so generated router bootstrap scripts use the correct URL.
- Configure `ROAMNET_CORS_ORIGINS` with the exact admin console HTTPS origin.
- RADIUS (UDP 1812) should only be reachable from the NAS/router management network.

## Container hardening

- API container already runs `read_only: true`, `no-new-privileges`, `cap_drop: ALL`, a noexec
  16 MiB `/tmp` tmpfs, non-root UID 10001, and `/ready` healthcheck.
- FreeRADIUS container in `infra/mikrotik-lab/podman/compose.yaml` now has `no-new-privileges`,
  `cap_drop: ALL`, and a process healthcheck.
- `infra/mikrotik-lab/scripts/generate-freeradius-config.sh` enforces a strong shared secret
  (>=16 characters) for all RADIUS clients, including `localhost` (no `testing123`).
- Use `podman generate systemd` or a supervisor with `restart=unless-stopped` and ordered startup
  (Postgres healthy before API).

## Known gaps before real production use

1. **TLS / reverse proxy** — not provisioned in this repo; must be added in front of the API.
2. **Secrets management** — lab uses a 0600 `etc/secrets.env` file; use a secret manager in production.
3. **Backups and monitoring** — no automated DB backups, metrics, log aggregation, or alerting yet.
4. **Admin token storage** — `admin/src/services/live-api.ts` keeps JWTs in `sessionStorage`;
   review XSS exposure and consider HttpOnly secure cookies with CSRF protection.
5. **Host resources** — root disk is ~95% full and RAM is tight (7.6 GiB total); clean up unused
   images/containers and size the host before adding load. A stray host `roamnet-api` process on
   `127.0.0.1:8081` is still running from an older deployment and should be stopped once nothing
   depends on it.
6. **Mobile app** — `mobile/` is an early Flutter scaffold and is not part of CI.
7. **Lab documentation** — `infra/mikrotik-lab/docs/COMPONENTS-STATUS.md` describes an older
   FastAPI placeholder service and should be kept in sync with the Rust API deployment.
8. **Uncommitted redesign** — a large set of changes on top of HEAD `good` is still uncommitted;
   review and commit in logical chunks before any deployment.
