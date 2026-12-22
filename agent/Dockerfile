# Build from the repository root: docker build -f agent/Dockerfile .
FROM golang:1.24-alpine AS build
WORKDIR /src/agent
COPY agent/go.mod ./go.mod
COPY agent/ ./
RUN CGO_ENABLED=0 go build -trimpath -ldflags="-s -w" -o /out/roamnet-agent ./cmd/agent

FROM alpine:3.22 AS runtime
RUN apk add --no-cache ca-certificates \
    && addgroup -S -g 65532 roamnet \
    && adduser -S -D -H -u 65532 -G roamnet roamnet
COPY --from=build /out/roamnet-agent /usr/local/bin/roamnet-agent
USER 65532:65532
ENTRYPOINT ["/usr/local/bin/roamnet-agent"]
