# roamnet agent

Small Go edge daemon that runs near each MikroTik router. Not an AI agent.

## Build and test

```bash
go test ./...
go vet ./...
go build ./cmd/agent
# from repository root
docker build -f agent/Dockerfile -t localhost/roamnet-agent:latest .
```

## Layers

| Directory | Rule |
|---|---|
| `internal/domain` | Router, HotspotUser, QueueSpec. Pure, no I/O. |
| `internal/application/ports` | RouterGateway, TelemetrySink interfaces. |
| `internal/application/usecases` | ApplyProvisioning orchestration. |
| `internal/adapters/routeros` | RouterOS REST adapter + anti-corruption DTOs. |
| `internal/adapters/telemetry` | Heartbeat POST to the Rust API. |
| `cmd/agent/main.go` | Composition root. |

`tests/architecture` enforces inward-only imports; `tests/usecases` uses fakes with no network.

## Configuration

`ROAMNET_ROUTER_ID`, `ROAMNET_ROUTER_ADDRESS`, `ROAMNET_ROUTER_USER`,
`ROAMNET_ROUTER_PASSWORD`, `ROAMNET_API_URL`, `ROAMNET_AGENT_API_KEY`,
`ROAMNET_TEST_USER`, `ROAMNET_TEST_PASSWORD`, `ROAMNET_MAX_LIMIT`.
The router credentials, test-user credentials, API URL, and agent API key are required at
startup; the agent API key must be at least 32 characters. Passwords and API keys can be
provided with corresponding `_FILE` variables in deployments that mount secret files.

The agent applies provisioning changes on its target router when run. Its image is therefore
not included in the default lab startup; deploy it only in a deliberate, isolated edge-agent
rollout with narrowly scoped RouterOS credentials. Never commit any of these values.
