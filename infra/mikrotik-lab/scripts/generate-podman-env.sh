#!/usr/bin/env bash
# Regenerate Podman env files from the single 0600 lab secrets file.
set -euo pipefail
LAB_DIR="/home/robotics1025/roamnet-lab"
# shellcheck disable=SC1091
source "${LAB_DIR}/etc/secrets.env"

umask 077
for name in ROAMNET_AGENT_API_KEY ROAMNET_JWT_SECRET; do
  value="${!name:-}"
  if [[ ${#value} -lt 32 ]]; then
    echo "${name} must be present and at least 32 characters in etc/secrets.env" >&2
    exit 1
  fi
done
if [[ "${ROAMNET_AGENT_API_KEY}" == "${ROAMNET_JWT_SECRET}" ]]; then
  echo "ROAMNET_AGENT_API_KEY and ROAMNET_JWT_SECRET must be distinct" >&2
  exit 1
fi
if [[ ${#FREERADIUS_SECRET} -lt 16 ]]; then
  echo "FREERADIUS_SECRET must be at least 16 characters in etc/secrets.env" >&2
  exit 1
fi
bootstrap_password="${ROAMNET_BOOTSTRAP_ADMIN_PASSWORD:-}"
if [[ -n "${ROAMNET_BOOTSTRAP_ADMIN_EMAIL:-}" || -n "$bootstrap_password" ]]; then
  if [[ -z "${ROAMNET_BOOTSTRAP_ADMIN_EMAIL:-}" || ${#bootstrap_password} -lt 12 ]]; then
    echo "Bootstrap admin email and password (at least 12 characters) must both be set in etc/secrets.env" >&2
    exit 1
  fi
fi

export POSTGRES_PASSWORD
DATABASE_URL="$(python3 -c 'from urllib.parse import quote; import os; print("postgres://roamnet:" + quote(os.environ["POSTGRES_PASSWORD"], safe="") + "@10.99.3.11:5432/roamnet")')"
cat > "${LAB_DIR}/podman/postgres.env" <<EOF
POSTGRES_DB=roamnet
POSTGRES_USER=roamnet
POSTGRES_PASSWORD=${POSTGRES_PASSWORD}
EOF
cat > "${LAB_DIR}/podman/api.env" <<EOF
ROAMNET_BIND_ADDR=0.0.0.0:3000
ROAMNET_DATABASE_URL=${DATABASE_URL}
ROAMNET_AGENT_API_KEY=${ROAMNET_AGENT_API_KEY}
ROAMNET_JWT_SECRET=${ROAMNET_JWT_SECRET}
ROAMNET_RADIUS_SECRET=${FREERADIUS_SECRET}
ROAMNET_BOOTSTRAP_ADMIN_EMAIL=${ROAMNET_BOOTSTRAP_ADMIN_EMAIL:-}
ROAMNET_BOOTSTRAP_ADMIN_PASSWORD=${ROAMNET_BOOTSTRAP_ADMIN_PASSWORD:-}
ROAMNET_CORS_ORIGINS=${ROAMNET_CORS_ORIGINS:-http://localhost:3000}
ROAMNET_MAX_BODY_BYTES=${ROAMNET_MAX_BODY_BYTES:-65536}
ROAMNET_REQUEST_TIMEOUT_SECS=${ROAMNET_REQUEST_TIMEOUT_SECS:-10}
ROAMNET_RATE_LIMIT_PER_MINUTE=${ROAMNET_RATE_LIMIT_PER_MINUTE:-120}
EOF
cat > "${LAB_DIR}/podman/routeros-mcp.env" <<EOF
MIKROTIK_HOST=${MIKROTIK_HOST}
MIKROTIK_USERNAME=${MIKROTIK_USERNAME}
MIKROTIK_PASSWORD=${MIKROTIK_PASSWORD}
MIKROTIK_TRANSPORT=${MIKROTIK_TRANSPORT}
MIKROTIK_PORT=${MIKROTIK_PORT}
MIKROTIK_TLS=${MIKROTIK_TLS}
MIKROTIK_INSECURE=${MIKROTIK_INSECURE}
MIKROTIK_READ_ONLY=${MIKROTIK_READ_ONLY}
EOF
if [[ -n "${ROAMNET_PUBLIC_API_URL:-}" ]]; then
  printf 'ROAMNET_PUBLIC_API_URL=%s\n' "${ROAMNET_PUBLIC_API_URL}" >> "${LAB_DIR}/podman/api.env"
fi
chmod 0600 "${LAB_DIR}/podman/postgres.env" "${LAB_DIR}/podman/api.env" "${LAB_DIR}/podman/routeros-mcp.env"
echo "Generated podman/postgres.env, api.env, routeros-mcp.env (all 0600)"
