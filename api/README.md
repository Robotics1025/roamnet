# roamnet-api

Rust/Axum core API, structured as Clean Architecture (ports and adapters).

## Run

```bash
ROAMNET_BIND_ADDR=127.0.0.1:3000 cargo run
curl http://127.0.0.1:3000/health
curl -X POST http://127.0.0.1:3000/users \
  -H 'content-type: application/json' \
  -d '{"email":"alice@example.com","display_name":"Alice"}'
curl http://127.0.0.1:3000/users
```

## Test

```bash
cargo test
```

`tests/architecture.rs` fails the build if `src/domain` imports framework/infrastructure crates
or if `src/application` imports adapters. `tests/use_cases.rs` exercises use cases with in-memory
fakes — no DB or network.

## Layers

| Directory | Rule |
|---|---|
| `src/domain` | Pure entities, value objects, events, typed errors. No I/O. |
| `src/application` | Use cases + port traits. Depends on domain only. |
| `src/infrastructure` | Adapter implementations (currently in-memory; SQLx/PostgreSQL next). |
| `src/interfaces/http` | Axum DTOs and handlers; maps to use-case commands. |
| `src/main.rs` | Composition root. Only place concrete adapters are wired. |

The current persistence adapter is in-memory so the skeleton runs without PostgreSQL. Replacing
it with a SQLx adapter requires no changes to domain or use cases.
