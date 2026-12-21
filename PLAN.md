# Roamnet — Clean Architecture Implementation Plan

**Buy once. Connect anywhere.**

A centralized roaming Wi-Fi billing and VPN platform, designed with Clean Architecture,
Domain-Driven Design building blocks, and Test-Driven Development (TDD) throughout.

**Design goals:**
- Domain models make illegal states unrepresentable (DDD aggregates & value objects).
- Every use case is testable in isolation without DB/network (TDD cycle: red-green-refactor).
- Ports & adapters let swap implementations without changing business rules.

---

## 1. Decisions and constraints (non-negotiable)

| Decision | Detail |
|---|---|
| No Python | Core backend is **Rust (Axum + SQLx)**. Edge agent is **Go**. |
| Clients | **React** admin dashboard, **Flutter** customer app. |
| Infrastructure | **PostgreSQL**, **FreeRADIUS**, **WireGuard**, **MikroTik RouterOS**. |
| Architecture | Clean Architecture + Hexagonal (Ports & Adapters) inside each service. |
| Isolation | Lab infra lives under `infra/mikrotik-lab/` on `10.99.0.0/16`; never route lab management to home/production networks. |
| Secrets | Never in Git. Runtime secrets come from environment files with mode `0600`. |
| Compatibility | Existing `infra/mikrotik-lab/` documentation and assets are preserved. |

---

## 2. Architectural principles

1. **The Dependency Rule** — source-code dependencies always point **inward**:
   `Frameworks/Drivers → Interface Adapters → Application → Domain`.
   The domain knows nothing about Axum, SQLx, HTTP, FreeRADIUS, RouterOS, or Kafka-style buses.
2. **Bounded contexts over shared models** — billing, identity, provisioning, and accounting
   each own their language and data. Cross-context talk happens through application ports and
   translated DTOs, never by sharing ORM structs.
3. **Use cases are the unit of change** — every business action is one application service
   (`RegisterUser`, `RedeemVoucher`, `ProvisionNetworkAccess`, `CollectUsage`). HTTP handlers are
   thin adapters that parse/validate and delegate.
4. **Explicit composition root** — `main.rs` / `main.go` is the only place that constructs concrete
   adapters and injects ports. No global singletons, no service locator.
5. **Ports before vendors** — define traits/interfaces for persistence, RADIUS, VPN, agent RPC,
   hashing, tokens, clock, and IDs. Adapters implement them.
6. **Anti-corruption layers** — FreeRADIUS tables (`radcheck`, `radacct`) and RouterOS menus are
   external languages. Translate them at the boundary; do not let them leak into the domain.
7. **Fail loudly, recover explicitly** — typed errors (`Result<T, DomainError>`), no `unwrap()` in
   request paths, retry/circuit-breaker only at outer adapters.
8. **Architecture is testable** — domain and use cases run in memory without DB, network, or clock.
9. **TDD cycle** — every use case and domain invariant has an associated unit test; the
   `cargo test` / `go test` suite is the first citizen of development; no `unwrap()` in
   request paths; domain invariants are verified before integration.
10. **DDD bounded contexts** — each context (Identity & Access, Billing, Network Provisioning,
    Usage & Accounting, Administration, Edge Management) owns its ubiquitous language and
    data model; cross-context communication goes through application ports and translated
    DTOs, never shared ORM structs or direct table access.

---

## 3. System context

```mermaid
flowchart TB
  Admin["React Admin"] -->|HTTPS / JSON| API
  Customer["Flutter App"] -->|HTTPS / JSON| API
  subgraph Edge["Go edge agent (per site)"]
    AG["Agent"]
  end
  API["Rust API (Axum)"] --> DB[("PostgreSQL")]
  API --> FR[("FreeRADIUS DB<br/>radcheck / radacct")]
  API -->|provisioning commands| AG
  AG -->|REST / API| ROS["MikroTik RouterOS<br/>hotspot · queue · WireGuard"]
  ROS -->|RADIUS auth/acct| FR
  API --> WG["WireGuard keys/config"]
  AG -.->|heartbeat / usage| API
```

## 4. Bounded contexts

| Context | Owns | Typical aggregate roots | External language translated by |
|---|---|---|---|
| Identity & Access | users, roles, credentials, tokens | `User`, `SessionAuth` | JWT / Argon2 adapters |
| Billing | plans, subscriptions, vouchers, payments | `Plan`, `Subscription`, `Voucher`, `Payment` | SQL repositories |
| Network Provisioning | hotspot users, queues, VPN peers | `NetworkAccess`, `VpnKey` | Agent client + FreeRADIUS adapter |
| Usage & Accounting | sessions, traffic, radacct reads | `UsageSession` | FreeRADIUS ACL |
| Administration | dashboards, audit trail, RBAC policies | `AuditEntry`, `AdminPolicy` | HTTP DTOs |
| Edge Management | router state, heartbeats, config apply | `Router`, `ProvisioningCommand` | RouterOS ACL |

Contexts communicate through **application events** and **ports**, not through direct table access.

---

## 5. The four layers (per service)

```mermaid
flowchart TB
  subgraph L4["4 · Frameworks & Drivers"]
    F["Axum · Tokio · SQLx · reqwest · clap · tracing"]
  end
  subgraph L3["3 · Interface Adapters"]
    A["HTTP handlers · DTOs · mappers · repositories impl · ACLs"]
  end
  subgraph L2["2 · Application"]
    U["Use cases · ports (traits) · domain events · orchestration"]
  end
  subgraph L1["1 · Domain"]
    D["Entities · value objects · aggregates · domain errors · policies"]
  end
  L4 --> L3 --> L2 --> L1
```

**Rule:** an arrow may only point **downward/inward**. Nothing in L1 imports L2–L4; nothing in L2
imports L3–L4. Cross-layer data is mapped at the boundary.

---

## 6. Rust API layout (`api/`)

```text
api/
  Cargo.toml
  src/
    main.rs                       # composition root: build adapters, inject ports, run Axum
    lib.rs                        # public application/domain facade for integration tests
    domain/                       # L1 — pure, no I/O, no framework
      mod.rs
      common.rs                   # Result<T>, DomainError, Id<T>, Money, Timestamp
      user.rs                     # User aggregate, Role, Email (value objects)
      plan.rs                     # Plan, Price, DataLimit, SpeedLimit
      subscription.rs             # Subscription aggregate + invariant checks
      voucher.rs                  # Voucher, VoucherCode, redemption policy
      payment.rs                  # Payment, PaymentStatus
      network_access.rs           # HotspotUser, QueueSpec, VpnPeer
      usage.rs                    # UsageSession, Bytes, Duration
      audit.rs                    # AuditEntry
      events.rs                   # UserRegistered, VoucherRedeemed, AccessProvisioned ...
    application/                  # L2 — use cases + port traits
      mod.rs
      errors.rs                   # ApplicationError
      ports/
        mod.rs
        repositories.rs           # UserRepository, PlanRepository, VoucherRepository, ...
        services.rs               # PasswordHasher, TokenService, Clock, IdGenerator
        integration.rs            # RadiusProvisioner, VpnProvisioner, AgentClient, EventPublisher
        uow.rs                    # UnitOfWork (transaction boundary)
      use_cases/
        register_user.rs
        authenticate.rs
        list_plans.rs
        redeem_voucher.rs
        record_payment.rs
        provision_network_access.rs    # saga / process manager
        provision_vpn.rs
        get_usage.rs
        disconnect_session.rs
        admin/
          manage_users.rs
          manage_sessions.rs
      event_handlers/              # reaction to domain events (outbox publisher, audit)
    infrastructure/               # L3/L4 — adapters and frameworks
      mod.rs
      persistence/postgres/
        pool.rs
        migrations/
        repositories/{users,plans,vouchers,payments,network_access,usage,audit}.rs
        unit_of_work.rs
        outbox.rs
        mappers.rs                 # SQL row <-> domain entity
      radius/freeradius_db.rs     # implements RadiusProvisioner (ACL over radcheck/radusergroup)
      vpn/wireguard.rs            # implements VpnProvisioner (key generation + peer spec)
      agent/http_agent_client.rs  # implements AgentClient; mTLS / API key
      security/{argon2_hasher,jwt_service}.rs
      events/{in_memory_bus,outbox_dispatcher}.rs
      time/system_clock.rs
      ids/uuid_generator.rs
      config.rs                   # env/CLI settings loader
    interfaces/http/              # L3 — driving adapter
      mod.rs
      router.rs                   # Axum Router built from use-case handles
      state.rs                    # AppState: Arc<dyn ports>
      dto/{auth,users,plans,vouchers,payments,vpn,admin,agent}.rs
      handlers/{auth,users,plans,vouchers,payments,vpn,admin,agent}.rs
      middleware/{request_id,auth,rbac,error}.rs
      mappers.rs                  # DTO <-> command/query, never DTO -> SQL
  tests/
    unit/                         # domain + use cases with in-memory fakes
    contract/                     # port contract tests (same suite for fake + real adapter)
    architecture.rs               # fitness test: forbidden imports between layers
    e2e/                          # spins API + test containers
```

### Dependency examples

- `domain/user.rs` imports only `domain::common` — never `sqlx`, `axum`, or `serde` derives that
  pull framework traits into the domain (DTOs carry serialization).
- `application/use_cases/register_user.rs` depends on `domain::user` and
  `application::ports::repositories::UserRepository` — never on `sqlx`.
- `infrastructure/persistence/postgres/repositories/users.rs` implements the port and uses SQLx.
- `interfaces/http/handlers/users.rs` depends on a use-case handle and maps HTTP DTOs.

---

## 7. Go edge agent layout (`agent/`)

```text
agent/
  cmd/agent/main.go              # composition root
  internal/
    domain/                      # Router, HotspotUser, QueueSpec, WireGuardPeer, Telemetry
    application/
      ports/                     # RouterGateway, TelemetrySink, CommandSource, Clock (interfaces)
      usecases/                  # ApplyProvisioning, CollectTelemetry, SyncConfig, Heartbeat
    adapters/
      routeros/client.go         # RouterOS REST/API client + anti-corruption mapper
      telemetry/http_sink.go     # POST /agent/usage, /agent/heartbeat
      command/http_source.go     # poll or webhook receiver from Rust API
      config/env.go
    platform/
      http/server.go
      scheduler/cron.go
      tls/certs.go
  tests/
    usecases/                    # fake RouterGateway
    contract/                    # RouterOS adapter contract
```

The agent keeps the same inward dependency rule: `cmd → adapters → usecases → domain`.

---

## 8. Ports and adapters catalogue

| Port (trait / interface) | Driven by | Concrete adapters |
|---|---|---|
| `UserRepository` | use cases | PostgreSQL repository; in-memory fake |
| `PlanRepository`, `VoucherRepository`, `PaymentRepository` | use cases | PostgreSQL repositories |
| `UnitOfWork` | use cases | SQLx transaction with outbox |
| `PasswordHasher` | `RegisterUser`, `Authenticate` | Argon2id |
| `TokenService` | `Authenticate` | JWT (access + hashed refresh) |
| `Clock`, `IdGenerator` | domain/application | system clock, UUIDv7 |
| `RadiusProvisioner` | provisioning saga | FreeRADIUS DB adapter (`radcheck`, `radusergroup`) |
| `VpnProvisioner` | provisioning saga | WireGuard key/config adapter |
| `AgentClient` | provisioning saga | HTTP client to Go agent (mTLS/API key) |
| `EventPublisher` | use cases | in-memory bus + transactional outbox dispatcher |
| `RouterGateway` (Go) | agent use cases | RouterOS REST/API ACL |
| `TelemetrySink` (Go) | agent use cases | Rust API `/agent/*` |

---

## 9. Domain building blocks

- **Entities** have identity: `User`, `Voucher`, `Payment`, `Router`.
- **Aggregates** enforce invariants: `Subscription` cannot outlive its `Plan`; `Voucher` cannot be
  redeemed twice; `NetworkAccess` always has one active queue spec.
- **Value objects**: `Email`, `Money`, `DataLimit`, `SpeedLimit`, `Bytes`, `VoucherCode`, `PeerKey`.
- **Domain errors** are typed: `InvalidEmail`, `VoucherExpired`, `PlanMismatch`, `AlreadyProvisioned`.
- **Domain events** describe facts: `UserRegistered`, `PaymentRecorded`, `VoucherRedeemed`,
  `AccessProvisionRequested`, `AccessProvisioned`, `SessionClosed`.
- **Policies / Specification**: `CanRedeemVoucher`, `EligibleForPlan` live in the domain and are
  called from use cases.

---

## 10. Use cases (first release)

| Use case | Input | Output | Notes |
|---|---|---|---|
| `RegisterUser` | email, password, profile | `UserId` | hashes password, emits `UserRegistered` |
| `Authenticate` | email, password | token pair | Argon2 verify, JWT issue |
| `ListPlans` | — | `Plan[]` | read-only query |
| `RedeemVoucher` | userId, code | `SubscriptionId` | idempotent by code |
| `RecordPayment` | userId, amount, ref | `PaymentId` | webhook-stub ready |
| `ProvisionNetworkAccess` | subscriptionId | `ProvisioningResult` | saga: RADIUS + agent + VPN |
| `ProvisionVpn` | userId | `PeerConfig` | WireGuard key pair |
| `GetUsage` | userId, range | `UsageSummary` | reads `radacct` via ACL |
| `DisconnectSession` | sessionId, actor | — | admin/RBAC guarded |
| `ManageUsers` / `ManageSessions` | admin commands | DTOs | admin context |

---

## 11. Design patterns and where they are used

| Pattern | Where | Why |
|---|---|---|
| **Ports & Adapters (Hexagonal)** | all layers | swap SQLx/RouterOS/FreeRADIUS without touching business rules |
| **Clean Architecture layers** | `api/`, `agent/` | enforce dependency direction |
| **Repository** | persistence adapters | hide SQL behind domain-oriented collections |
| **Unit of Work** | `UnitOfWork` port + SQLx impl | atomic writes across aggregates + outbox |
| **Aggregate / Value Object** | `domain/` | protect invariants and make illegal states unrepresentable |
| **Application Service (Use Case)** | `application/use_cases/` | one transaction script per business action |
| **CQRS-lite (Command/Query split)** | use cases and DTOs | read paths stay simple; write paths enforce invariants |
| **Domain Events + Transactional Outbox** | events + `outbox.rs` | reliable side effects after commit |
| **Saga / Process Manager** | `provision_network_access.rs` | coordinate RADIUS, agent, VPN with compensations |
| **Anti-Corruption Layer** | `radius/`, `routeros/`, telemetry | keep external schemas out of the domain |
| **Adapter** | DTO mappers, RouterOS mapper | translate without leakage |
| **Strategy** | `RadiusProvisioner`, `VpnProvisioner` | choose backend at composition time |
| **Factory** | WireGuard key generation, voucher codes | encapsulate construction rules |
| **Specification** | `CanRedeemVoucher`, `EligibleForPlan` | reusable business predicates |
| **Dependency Injection / Composition Root** | `main.rs`, `main.go` | explicit wiring, testable constructors |
| **Facade** | `RouterGateway`, `AgentClient` | one coarse interface over many RouterOS menus |
| **Retry + Exponential Backoff + Circuit Breaker** | agent/RADIUS adapters | tolerate flaky network without polluting use cases |
| **Idempotency Key** | voucher redeem, provisioning commands | safe retries |
| **Observer** | in-memory event bus | decouple handlers from use cases |
| **Mapper** | `mappers.rs` | DTO ⇄ command ⇄ entity conversions in one place |
| **Result type + Guard Clauses** | everywhere | no hidden panics in request paths |
| **Null Object** | `NoOpEventPublisher`, fake telemetry | simplify tests and local dev |

---

## 12. Key flows

### 12.1 Registration → plan → provisioning saga

```mermaid
sequenceDiagram
  participant C as Flutter/React
  participant H as HTTP Adapter
  participant U as Use Cases
  participant DB as PostgreSQL
  participant OB as Outbox
  participant S as Provisioning Saga
  participant R as FreeRADIUS ACL
  participant A as Agent Client
  participant RT as RouterOS

  C->>H: POST /auth/register
  H->>U: RegisterUser(command)
  U->>DB: save User (UoW)
  U->>OB: UserRegistered
  C->>H: POST /vouchers/redeem
  H->>U: RedeemVoucher(userId, code)
  U->>DB: Subscription + Voucher used (UoW)
  U->>OB: VoucherRedeemed / AccessProvisionRequested
  OB->>S: dispatch event
  S->>R: create radcheck/radusergroup
  S->>A: ApplyProvisioning(hotspot user, queue, peer)
  A->>RT: /ip/hotspot/user, /queue/simple, /interface/wireguard
  S->>DB: NetworkAccess = active
  S-->>C: provisioning complete (poll or push)
  Note over S,RT: on failure: compensate RADIUS + queue, emit AccessProvisionFailed
```

### 12.2 Hotspot authentication and accounting (unchanged external flow)

```mermaid
sequenceDiagram
  participant U as Subscriber
  participant RT as MikroTik Hotspot
  participant FR as FreeRADIUS
  participant DB as PostgreSQL
  participant API as Rust API

  U->>RT: connect / HTTP login
  RT->>FR: Access-Request (PAP/CHAP)
  FR->>DB: check radcheck / radusergroup
  FR-->>RT: Access-Accept + speed limits (reply attrs)
  RT-->>U: online, queue applied
  RT->>FR: Accounting-Request (start/interim/stop)
  FR->>DB: insert/update radacct
  API->>DB: GetUsage reads radacct via Usage ACL
  API-->>U: live usage in app
```

### 12.3 Edge agent sync and telemetry

```mermaid
sequenceDiagram
  participant A as Go Agent
  participant API as Rust API
  participant RT as RouterOS

  loop heartbeat
    A->>API: POST /agent/heartbeat (API key / mTLS)
    API-->>A: pending ProvisioningCommands[]
  end
  A->>RT: read hotspot/active, queue counters, interfaces
  A->>API: POST /agent/usage (telemetry batch)
  API->>API: CollectUsage use case -> radacct/session projection
  A->>RT: apply commands with idempotency keys
```

---

## 13. Cross-cutting concerns

| Concern | Approach |
|---|---|
| Error model | `DomainError` → `ApplicationError` → HTTP problem detail; one error mapper in `interfaces/http` |
| Validation | DTO syntax at boundary; business invariants in domain |
| Authorization | JWT claims → RBAC policy in middleware; admin and agent scopes separated |
| Password security | Argon2id; refresh tokens stored hashed; no customer JWT accepted by agent endpoints |
| Audit | every state-changing use case writes `audit_logs` through a port |
| Configuration | env-based `Config` loaded once in composition root; fail fast on missing required values |
| Observability | `tracing` spans at use-case and adapter boundaries; request IDs; metrics for saga retries |
| Resilience | timeouts on all outbound calls, bounded retries with jitter, circuit breaker per remote |
| Migrations | SQLx migrations under `infrastructure/persistence/postgres/migrations`; no schema changes in domain |
| Clock & IDs | always through ports so tests are deterministic |
| Logging | structured logs only; never log tokens, passwords, or RADIUS secrets |

---

## 14. Data ownership

| Context | Tables it owns |
|---|---|
| Identity & Access | `users`, `roles`, `sessions_auth` |
| Billing | `plans`, `subscriptions`, `vouchers`, `payments` |
| Network Provisioning | `devices`, `vpn_keys`, `network_access` |
| Usage & Accounting | FreeRADIUS-owned `radcheck`, `radusergroup`, `radacct` (read via ACL; written only by provisioning adapter) |
| Administration | `audit_logs`, `admin_policies` |
| Edge Management | agent heartbeats and command queue tables |

No foreign keys across bounded contexts where ownership differs; use IDs and events instead.

---

## 15. Testing strategy (TDD-driven)

> **TDD is the default development mode:** write a failing test first (red), make it pass
> (green), then refactor. The test suite is the primary specification of expected behavior.

1. **Domain unit tests** — aggregates, value objects, policies; no I/O. These are written
   first to lock down invariants (e.g., `Email::new` rejects invalid values, `Voucher` cannot
   be redeemed twice). `cargo test` and `go test` must pass before a commit is considered
   ready.
2. **Use-case tests** — inject in-memory repositories/fakes; verify events and error paths.
   Each use case (`RegisterUser`, `RedeemVoucher`, `ProvisionNetworkAccess`, etc.) has
   at least one test that exercises the happy path and error cases.
3. **Contract tests** — the same port contract run against fake and real adapters (Postgres,
   FreeRADIUS, RouterOS). This is the fake-versus-real verification that the architecture
   boundaries are correctly implemented.
4. **Architecture fitness test** (`tests/architecture.rs`) — fails if `domain/` imports
   `sqlx|axum|tokio|reqwest` or if `application/` imports `infrastructure|interfaces`.
   This enforces the inward-only dependency rule as a compile-time check.
5. **HTTP integration tests** — spin Axum with in-memory adapters. These test the HTTP
   layer end-to-end without a database.
6. **E2E lab tests** — use `infra/mikrotik-lab/` to verify real hotspot user creation, RADIUS
   auth, queue changes, and WireGuard provisioning against the isolated CHR. These are
   run against the lab network `10.99.0.0/16` only.
7. **Mutation checks for critical invariants** — voucher double-redeem, expired plan, wrong
   role. These ensure that the tests actually catch boundary violations.

---

## 16. Phases (architecture-first, TDD-enabled)

> **TDD is embedded in every phase:** each phase begins with a failing test (red), the feature
> is implemented to pass the test (green), and the code is refactored while tests remain green.
> The test suite gates every commit.

1. **Foundation** — Cargo workspace, layer skeleton, ports, error model, config, `main.rs`
   composition root, architecture fitness test, SQLx migrations. **TDD: add in-memory repo
   tests and architecture fitness test first; they must pass before any adapter is written.**
2. **Identity & Access** — `User` aggregate, Argon2/JWT adapters, register/authenticate use cases,
   HTTP auth DTOs and middleware. **TDD: write `RegisterUser` and `Authenticate` tests before
   implementing the use cases; use in-memory fakes for repo/publisher.**
3. **Billing** — plans, subscriptions, vouchers, payments; repositories and use cases; idempotent
   redemption. **TDD: voucher redemption invariants tested first; `RedeemVoucher` idempotency
   verified before any SQL adapter.**
4. **Network integration** — FreeRADIUS ACL adapter, WireGuard adapter, agent client, provisioning
   saga with outbox and compensations; Go agent skeleton with RouterOS ACL. **TDD: saga
   compensation tests and agent heartbeat tests written before RouterOS/FreeRADIUS adapters.**
5. **Clients** — React admin and Flutter app consuming the HTTP API only (no direct DB/RADIUS).
6. **Hardening** — RBAC, audit, rate limiting, circuit breakers, observability, load tests, CI/CD,
   backup/restore runbooks.
7. **Scale** — read replicas for usage reporting, command batching in the agent, event partitioning.

---

## 17. Definition of done per vertical slice

- Business rule lives in domain or use case, not in a handler or SQL string.
- Every outbound dependency is behind a port with a fake for tests.
- New use case has: unit tests, contract test for touched port, HTTP DTO mapping, audit event.
- `cargo test`, `go test`, and the architecture fitness test pass.
- No secret or credential appears in source, tests, fixtures, or Git history.
- Verified against the isolated lab when the slice touches RouterOS/FreeRADIUS.

---

## 18. ADRs (to be expanded)

- **ADR-001** No Python; Rust core + Go edge agent.
- **ADR-002** Clean Architecture with inward-only dependencies; composition root in `main`.
- **ADR-003** FreeRADIUS and RouterOS accessed only through anti-corruption adapters.
- **ADR-004** Transactional outbox + idempotency keys for provisioning side effects.
- **ADR-005** Customer JWT never accepted by agent endpoints; mTLS/API key only.
- **ADR-006** Lab network `10.99.0.0/16` is isolated and never exposed publicly.

---

## 19. Relationship to the existing lab

`infra/mikrotik-lab/` already implements the isolated CHR, MCP, FreeRADIUS and PostgreSQL test
environment. It is a **testing fixture**, not part of the production dependency graph. The Rust API
and Go agent should verify their adapters against it (see §15.6), but must not import lab scripts
or depend on lab-specific addresses outside configuration.

The FastAPI container currently present in the lab is a placeholder using an existing local image;
it is explicitly not the target backend and will be replaced by the Rust API from this plan.
