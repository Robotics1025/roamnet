#!/usr/bin/env bash
set -euo pipefail

API_URL="${API_URL:-http://127.0.0.1:8081}"
AGENT_KEY="${ROAMNET_AGENT_API_KEY:-local-dev-agent-key-12345678901234567890}"

TOKEN=$(curl -sf -X POST "$API_URL/auth/login" \
  -H 'Content-Type: application/json' \
  -d '{"email":"admin@roamnet.local","password":"roamnet-admin-password-123"}' \
  | python3 -c "import sys,json; print(json.load(sys.stdin)['access_token'])")

for p in \
  '{"name":"Quick 3 Hours","price_cents":100000,"currency":"UGX","duration_seconds":10800,"speed_limit_kbps":15000}' \
  '{"name":"Daily Unlimited","price_cents":250000,"currency":"UGX","duration_seconds":86400,"speed_limit_kbps":25000}' \
  '{"name":"Weekly Unlimited","price_cents":1200000,"currency":"UGX","duration_seconds":604800,"speed_limit_kbps":35000}' \
  '{"name":"Monthly Unlimited","price_cents":3500000,"currency":"UGX","duration_seconds":2592000,"speed_limit_kbps":50000}'; do
  curl -sf -X POST "$API_URL/plans" \
    -H "Authorization: Bearer $TOKEN" \
    -H 'Content-Type: application/json' \
    -d "$p" >/dev/null
done

for r in \
  '{"name":"rtr-kampala-01","site":"Kampala Central","model":"MikroTik RB5009","management_address":"10.20.0.11","platform":"hardware","bandwidth_mbps":250}' \
  '{"name":"rtr-entebbe-01","site":"Entebbe Express","model":"MikroTik CCR2004","management_address":"10.20.0.12","platform":"hardware","bandwidth_mbps":300}' \
  '{"name":"rtr-jinja-01","site":"Jinja Industrial","model":"MikroTik hAP ax3","management_address":"10.20.0.13","platform":"hardware","bandwidth_mbps":150}' \
  '{"name":"rtr-mukono-01","site":"Mukono Fibre","model":"MikroTik CCR2004","management_address":"10.20.0.14","platform":"hardware","bandwidth_mbps":500}'; do
  RID=$(curl -sf -X POST "$API_URL/routers" \
    -H "Authorization: Bearer $TOKEN" \
    -H 'Content-Type: application/json' \
    -d "$r" | python3 -c "import sys,json; print(json.load(sys.stdin)['router_id'])")
  curl -sf -X POST "$API_URL/agent/heartbeat" \
    -H "x-api-key: $AGENT_KEY" \
    -H 'Content-Type: application/json' \
    -d "{\"router_id\":\"$RID\",\"status\":\"online\",\"wan_up\":true,\"tunnel_up\":true,\"cpu_percent\":12,\"active_peers\":5}" >/dev/null
done

echo "Seeded plans and online routers on $API_URL"
