#!/usr/bin/env bash
# stdio wrapper for the RoamNet host-resources MCP server.
set -euo pipefail
LAB_DIR="/home/robotics1025/roamnet-lab"
cd "$LAB_DIR/host-resources-mcp"
exec node index.mjs
