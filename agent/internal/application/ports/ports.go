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
	RevokeHotspotUser(ctx context.Context, router domain.Router, username string) error
	RevokeQueue(ctx context.Context, router domain.Router, target string) error
}

// ProvisioningCommand is the complete, typed desired state for one subscription.
// VPN is provisioned by the Rust API; the explicit source marker prevents the agent
// from guessing or synthesizing VPN credentials.
type ProvisioningCommand struct {
	RouterID        string `json:"router_id"`
	UserID          string `json:"user_id"`
	SubscriptionID  string `json:"subscription_id"`
	HotspotUsername string `json:"hotspot_username"`
	HotspotPassword string `json:"hotspot_password"`
	HotspotProfile  string `json:"hotspot_profile"`
	QueueTarget     string `json:"queue_target"`
	QueueMaxLimit   string `json:"queue_max_limit"`
	VPNSource       string `json:"vpn_source"`
}

// RevokeCommand carries the resource identities needed to revoke without guessing.
type RevokeCommand struct {
	RouterID        string `json:"router_id"`
	SubscriptionID  string `json:"subscription_id"`
	HotspotUsername string `json:"hotspot_username"`
	QueueTarget     string `json:"queue_target"`
	VPNSource       string `json:"vpn_source"`
}

// TelemetrySink reports agent heartbeats to the central API.
type TelemetrySink interface {
	SendHeartbeat(ctx context.Context, router domain.Router) error
}

// AgentCommandHandler is the inbound application port invoked by the HTTP command server.
// Implementations coordinate domain use cases; HTTP/authentication remain in the adapter.
type AgentCommandHandler interface {
	ApplyProvisioning(ctx context.Context, command ProvisioningCommand) error
	RevokeProvisioning(ctx context.Context, command RevokeCommand) error
}
