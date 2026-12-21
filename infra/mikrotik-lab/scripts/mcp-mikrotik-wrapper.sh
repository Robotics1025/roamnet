#!/usr/bin/env bash
# MCP stdio wrapper: loads lab secrets from a 0600 file, then execs the
# MikroTik MCP server. OpenCode config contains no credentials.
set -euo pipefail

LAB_DIR="/home/robotics1025/roamnet-lab"
SECRETS_FILE="${LAB_DIR}/etc/secrets.env"

if [[ ! -r "${SECRETS_FILE}" ]]; then
  echo "mcp-mikrotik-wrapper: cannot read ${SECRETS_FILE}" >&2
  exit 1
fi

# shellcheck disable=SC1090
set -a
source "${SECRETS_FILE}"
set +a

exec node "${LAB_DIR}/mikrotik-mcp/dist/src/index.js"
