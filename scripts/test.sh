#!/usr/bin/env bash
set -euo pipefail
ROOT="$(cd "$(dirname "${BASH_SOURCE[0]}")/.." && pwd)"

printf '%s\n' '== Rust format and tests =='
(cd "${ROOT}/api" && cargo fmt --all -- --check && cargo test --locked)

printf '%s\n' '== Go tests, vet, and build =='
(cd "${ROOT}/agent" && go test ./... && go vet ./... && go build -trimpath -o "${TMPDIR:-/tmp}/roamnet-agent-test" ./cmd/agent)
rm -f "${TMPDIR:-/tmp}/roamnet-agent-test"
