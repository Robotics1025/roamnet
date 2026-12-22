#!/usr/bin/env bash
set -euo pipefail
ROOT="$(cd "$(dirname "${BASH_SOURCE[0]}")/.." && pwd)"
ENGINE="${CONTAINER_ENGINE:-}"
if [[ -z "${ENGINE}" ]]; then
  if command -v podman >/dev/null 2>&1; then
    ENGINE=podman
  elif command -v docker >/dev/null 2>&1; then
    ENGINE=docker
  else
    echo 'Install Podman or Docker to build container images' >&2
    exit 1
  fi
fi

"${ENGINE}" build -t localhost/roamnet-api:latest -f "${ROOT}/api/Dockerfile" "${ROOT}"
"${ENGINE}" build -t localhost/roamnet-agent:latest -f "${ROOT}/agent/Dockerfile" "${ROOT}"
