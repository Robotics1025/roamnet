package usecases

import (
	"context"
	"fmt"

	"github.com/Robotics1025/roamnet/agent/internal/application/ports"
	"github.com/Robotics1025/roamnet/agent/internal/domain"
)

// CollectTelemetry sends a heartbeat from the agent to the central API.
type CollectTelemetry struct {
	Telemetry ports.TelemetrySink
}

func NewCollectTelemetry(telemetry ports.TelemetrySink) *CollectTelemetry {
	return &CollectTelemetry{Telemetry: telemetry}
}

func (uc *CollectTelemetry) Execute(ctx context.Context, router domain.Router) error {
	if err := uc.Telemetry.SendHeartbeat(ctx, router); err != nil {
		return fmt.Errorf("send heartbeat: %w", err)
	}
	return nil
}
