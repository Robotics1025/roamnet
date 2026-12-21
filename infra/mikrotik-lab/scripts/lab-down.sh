#!/usr/bin/env bash
# Stop the RoamNet lab. Never touches Kannel, SMPPsim, or other containers.
set -euo pipefail
LAB_DIR="/home/robotics1025/roamnet-lab"
echo "Stopping roamnet-* Podman containers only..."
for c in roamnet-mcp roamnet-fastapi roamnet-freeradius roamnet-postgres; do
  podman stop "$c" >/dev/null 2>&1 && echo "stopped $c" || echo "$c was not running"
done
echo "Stopping CHR VM..."
sudo -n virsh shutdown roamnet-chr >/dev/null 2>&1 || true
for _ in $(seq 1 15); do
  [[ "$(sudo -n virsh domstate roamnet-chr 2>/dev/null)" == "shut off" ]] && break
  sleep 2
done
sudo -n virsh domstate roamnet-chr
echo "Done. Data volumes and VM disk are preserved."
