# Build from the repository root: docker build -f api/Dockerfile .
FROM rust:1.89-bookworm AS build
WORKDIR /src/api

COPY api/Cargo.toml api/Cargo.lock ./
COPY api/src ./src
COPY api/migrations ./migrations
RUN cargo build --release --locked --bin roamnet-api

FROM debian:bookworm-slim AS runtime
RUN apt-get update \
    && apt-get install -y --no-install-recommends ca-certificates curl \
    && rm -rf /var/lib/apt/lists/* \
    && useradd --system --uid 10001 --create-home --shell /usr/sbin/nologin roamnet
COPY --from=build /src/api/target/release/roamnet-api /usr/local/bin/roamnet-api
COPY --from=build --chown=10001:10001 /src/api/migrations /src/api/migrations
ENV CARGO_MANIFEST_DIR=/src/api
USER 10001:10001
EXPOSE 3000
HEALTHCHECK --interval=30s --timeout=3s --start-period=10s --retries=3 \
    CMD curl --fail --silent http://127.0.0.1:3000/ready || exit 1
ENTRYPOINT ["/usr/local/bin/roamnet-api"]
