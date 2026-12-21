// Package telemetry is layer 3/4: outbound adapter to the central Rust API.
package telemetry

import (
	"bytes"
	"context"
	"encoding/json"
	"fmt"
	"net/http"
	"time"

	"github.com/Robotics1025/roamnet/agent/internal/domain"
)

type HTTPSink struct {
	BaseURL string
	APIKey  string
	HTTP    *http.Client
}

func New(baseURL, apiKey string) *HTTPSink {
	return &HTTPSink{
		BaseURL: baseURL,
		APIKey:  apiKey,
		HTTP:    &http.Client{Timeout: 10 * time.Second},
	}
}

type heartbeatDTO struct {
	RouterID string `json:"router_id"`
	Status   string `json:"status"`
}

func (s *HTTPSink) SendHeartbeat(ctx context.Context, router domain.Router) error {
	payload, err := json.Marshal(heartbeatDTO{RouterID: router.ID, Status: "online"})
	if err != nil {
		return fmt.Errorf("encode heartbeat: %w", err)
	}
	req, err := http.NewRequestWithContext(ctx, http.MethodPost, s.BaseURL+"/agent/heartbeat", bytes.NewReader(payload))
	if err != nil {
		return fmt.Errorf("build heartbeat: %w", err)
	}
	req.Header.Set("Content-Type", "application/json")
	req.Header.Set("X-API-Key", s.APIKey)
	resp, err := s.HTTP.Do(req)
	if err != nil {
		return fmt.Errorf("send heartbeat: %w", err)
	}
	defer resp.Body.Close()
	if resp.StatusCode < 200 || resp.StatusCode >= 300 {
		return fmt.Errorf("heartbeat returned %s", resp.Status)
	}
	return nil
}
