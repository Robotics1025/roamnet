#!/usr/bin/env bash
# Regenerate Podman env files from the single 0600 lab secrets file.
set -euo pipefail
LAB_DIR="/home/robotics1025/roamnet-lab"
# shellcheck disable=SC1091
source "${LAB_DIR}/etc/secrets.env"

umask 077
cat > "${LAB_DIR}/podman/postgres.env" <<EOF
POSTGRES_DB=roamnet
POSTGRES_USER=roamnet
POSTGRES_PASSWORD=${POSTGRES_PASSWORD}
EOF
cat > "${LAB_DIR}/podman/fastapi.env" <<EOF
DATABASE_URL=postgresql+psycopg://roamnet:${POSTGRES_PASSWORD}@10.99.3.11:5432/roamnet
RADIUS_HOST=10.99.3.10
RADIUS_SECRET=${FREERADIUS_SECRET}
ROUTEROS_HOST=${MIKROTIK_HOST}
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
echo "Generated podman/postgres.env, fastapi.env, routeros-mcp.env (all 0600)"
