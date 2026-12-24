package usecases

import (
	"context"
	"fmt"
	"strings"

	"github.com/Robotics1025/roamnet/agent/internal/application/ports"
	"github.com/Robotics1025/roamnet/agent/internal/domain"
)

const rustWireGuardSource = "rust_wireguard"

// CommandHandler resolves the typed command into RouterOS operations. It never
// creates credentials: all per-subscription values must be supplied by the API.
type CommandHandler struct {
	router  domain.Router
	gateway ports.RouterGateway
}

func NewCommandHandler(router domain.Router, gateway ports.RouterGateway) *CommandHandler {
	return &CommandHandler{router: router, gateway: gateway}
}

func (h *CommandHandler) ApplyProvisioning(ctx context.Context, command ports.ProvisioningCommand) error {
	if strings.TrimSpace(command.RouterID) != h.router.ID || strings.TrimSpace(command.UserID) == "" || strings.TrimSpace(command.SubscriptionID) == "" || command.VPNSource != rustWireGuardSource {
		return fmt.Errorf("matching router, user, subscription, and supported VPN source are required")
	}
	user, err := domain.NewHotspotUser(command.HotspotUsername, command.HotspotPassword, command.HotspotProfile)
	if err != nil {
		return err
	}
	queue, err := domain.NewQueueSpec(command.QueueTarget, command.QueueMaxLimit)
	if err != nil {
		return err
	}
	if err := h.gateway.ApplyHotspotUser(ctx, h.router, user); err != nil {
		return fmt.Errorf("apply hotspot user: %w", err)
	}
	if err := h.gateway.ApplyQueue(ctx, h.router, queue); err != nil {
		return fmt.Errorf("apply queue: %w", err)
	}
	return nil
}

func (h *CommandHandler) RevokeProvisioning(ctx context.Context, command ports.RevokeCommand) error {
	if strings.TrimSpace(command.RouterID) != h.router.ID || strings.TrimSpace(command.SubscriptionID) == "" || strings.TrimSpace(command.HotspotUsername) == "" || strings.TrimSpace(command.QueueTarget) == "" || command.VPNSource != rustWireGuardSource {
		return fmt.Errorf("matching router, subscription, resource identities, and supported VPN source are required")
	}
	if err := h.gateway.RevokeHotspotUser(ctx, h.router, command.HotspotUsername); err != nil {
		return fmt.Errorf("revoke hotspot user: %w", err)
	}
	if err := h.gateway.RevokeQueue(ctx, h.router, command.QueueTarget); err != nil {
		return fmt.Errorf("revoke queue: %w", err)
	}
	return nil
}
