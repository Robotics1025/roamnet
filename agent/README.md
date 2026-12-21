# roamnet agent

Small Go edge daemon that runs near each MikroTik router. Not an AI agent.

## Build and test

```bash
go test ./...
go build ./cmd/agent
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

Never commit these values.
