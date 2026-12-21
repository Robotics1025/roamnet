// Package ports is layer 2: interfaces owned by use cases.
package ports

import (
	"context"

	"github.com/Robotics1025/roamnet/agent/internal/domain"
)

// RouterGateway is an outbound port implemented by the RouterOS adapter.
type RouterGateway interface {
	ApplyHotspotUser(ctx context.Context, router domain.Router, user domain.HotspotUser) error
	ApplyQueue(ctx context.Context, router domain.Router, queue domain.QueueSpec) error
}

// TelemetrySink reports agent heartbeats to the central API.
type TelemetrySink interface {
	SendHeartbeat(ctx context.Context, router domain.Router) error
}
