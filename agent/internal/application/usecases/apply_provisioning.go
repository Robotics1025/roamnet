// Package usecases is layer 2: one business action per service.
package usecases

import (
	"context"
	"fmt"

	"github.com/Robotics1025/roamnet/agent/internal/application/ports"
	"github.com/Robotics1025/roamnet/agent/internal/domain"
)

// ApplyProvisioning pushes desired router state. It depends only on ports.
type ApplyProvisioning struct {
	gateway   ports.RouterGateway
	telemetry ports.TelemetrySink
}

func NewApplyProvisioning(gateway ports.RouterGateway, telemetry ports.TelemetrySink) *ApplyProvisioning {
	return &ApplyProvisioning{gateway: gateway, telemetry: telemetry}
}

func (uc *ApplyProvisioning) Execute(
	ctx context.Context,
	router domain.Router,
	user domain.HotspotUser,
	queue domain.QueueSpec,
) error {
	if err := uc.gateway.ApplyHotspotUser(ctx, router, user); err != nil {
		return fmt.Errorf("apply hotspot user: %w", err)
	}
	if err := uc.gateway.ApplyQueue(ctx, router, queue); err != nil {
		return fmt.Errorf("apply queue: %w", err)
	}
	if err := uc.telemetry.SendHeartbeat(ctx, router); err != nil {
		return fmt.Errorf("send heartbeat: %w", err)
	}
	return nil
}
