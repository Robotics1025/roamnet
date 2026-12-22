#!/usr/bin/env bash
# Start the complete RoamNet lab. Idempotent; only touches roamnet-* resources.
set -euo pipefail
LAB_DIR="/home/robotics1025/roamnet-lab"
REPO_DIR="${ROAMNET_SOURCE_DIR:-$(pwd)}"
if [[ ! -f "${REPO_DIR}/api/Dockerfile" ]]; then
  echo "Set ROAMNET_SOURCE_DIR to the RoamNet source repository" >&2
  exit 1
fi

echo "[1/6] libvirtd and isolated networks"
sudo -n systemctl start libvirtd
for n in mgmt wan lan; do
  sudo -n virsh net-start "roamnet-${n}" 2>/dev/null || true
done

echo "[2/6] CHR VM"
if [[ "$(sudo -n virsh domstate roamnet-chr 2>/dev/null || true)" != "running" ]]; then
  sudo -n virsh start roamnet-chr
fi
sudo -n virsh domstate roamnet-chr

echo "[3/6] Podman network and volume"
podman network inspect roamnet-lab >/dev/null 2>&1 || \
  podman network create --internal --subnet 10.99.3.0/24 --gateway 10.99.3.1 --label roamnet=lab roamnet-lab
podman volume inspect roamnet-postgres-data >/dev/null 2>&1 || podman volume create roamnet-postgres-data

echo "[4/6] Regenerate 0600 env/config files"
bash "${LAB_DIR}/scripts/generate-podman-env.sh"
bash "${LAB_DIR}/scripts/generate-freeradius-config.sh"

echo "[5/6] Podman services"
podman run --replace -d --name roamnet-postgres \
  --network roamnet-lab --ip 10.99.3.11 \
  --env-file "${LAB_DIR}/podman/postgres.env" \
  -v roamnet-postgres-data:/var/lib/postgresql/data:Z \
  --restart unless-stopped \
  --health-cmd 'pg_isready -U roamnet -d roamnet' \
  --health-interval 10s --health-timeout 3s --health-retries 5 \
  docker.io/library/postgres:17

until podman exec roamnet-postgres pg_isready -U roamnet -d roamnet >/dev/null 2>&1; do
  sleep 2
done

podman run --replace -d --name roamnet-freeradius \
  --network roamnet-lab --ip 10.99.3.10 \
  -p 10.99.0.1:1812:1812/udp \
  -v "${LAB_DIR}/podman/generated/clients.conf:/opt/etc/raddb/clients.conf:ro,Z" \
  -v "${LAB_DIR}/podman/generated/users:/opt/etc/raddb/mods-config/files/authorize:ro,Z" \
  --restart unless-stopped \
  docker.io/freeradius/freeradius-server:3.2.11-alpine \
  radiusd -f -l stdout

# Build the API from this checkout; its service port is not published to the host.
podman build -t localhost/roamnet-api:latest -f "${REPO_DIR}/api/Dockerfile" "${REPO_DIR}"
podman run --replace -d --name roamnet-api \
  --network roamnet-lab --ip 10.99.3.12 \
  --env-file "${LAB_DIR}/podman/api.env" \
  --read-only --tmpfs /tmp:rw,noexec,nosuid,size=16m \
  --security-opt no-new-privileges --cap-drop=ALL \
  --restart unless-stopped \
  localhost/roamnet-api:latest

podman run --replace -d --name roamnet-mcp \
  --network roamnet-lab --ip 10.99.3.13 \
  -v "${LAB_DIR}/mikrotik-mcp:/opt/mikrotik-mcp:ro,Z" \
  -v "${LAB_DIR}/podman/routeros-mcp.env:/opt/secrets.env:ro,Z" \
  -w /opt/mikrotik-mcp --entrypoint /bin/sh -t -i \
  docker.io/library/node:22-alpine \
  -c 'set -a; . /opt/secrets.env; set +a; exec node dist/src/index.js'

echo "[6/6] Status"
podman ps --filter 'name=roamnet-' --format 'table {{.Names}}\t{{.Status}}\t{{.Ports}}'
echo "Lab up. No service ports published."
