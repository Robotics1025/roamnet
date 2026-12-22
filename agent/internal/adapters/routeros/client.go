// Package routeros is layer 3/4: outbound adapter with an anti-corruption mapper.
package routeros

import (
	"bytes"
	"context"
	"encoding/json"
	"fmt"
	"io"
	"net/http"
	"net/url"
	"time"

	"github.com/Robotics1025/roamnet/agent/internal/domain"
)

type Client struct {
	BaseURL  string
	User     string
	Password string
	HTTP     *http.Client
}

func New(baseURL, user, password string) *Client {
	return &Client{
		BaseURL:  baseURL,
		User:     user,
		Password: password,
		HTTP:     &http.Client{Timeout: 10 * time.Second},
	}
}

// routerOSUserDTO is the external language; domain.HotspotUser never sees it.
type routerOSUserDTO struct {
	Name     string `json:"name"`
	Password string `json:"password"`
	Profile  string `json:"profile"`
}

type routerOSQueueDTO struct {
	Name     string `json:"name"`
	Target   string `json:"target"`
	MaxLimit string `json:"max-limit"`
}

func (c *Client) post(ctx context.Context, path string, body any) error {
	payload, err := json.Marshal(body)
	if err != nil {
		return fmt.Errorf("encode %s: %w", path, err)
	}
	req, err := http.NewRequestWithContext(ctx, http.MethodPost, c.BaseURL+path, bytes.NewReader(payload))
	if err != nil {
		return fmt.Errorf("build %s: %w", path, err)
	}
	req.SetBasicAuth(c.User, c.Password)
	req.Header.Set("Content-Type", "application/json")
	resp, err := c.HTTP.Do(req)
	if err != nil {
		return fmt.Errorf("call %s: %w", path, err)
	}
	defer resp.Body.Close()
	if resp.StatusCode < 200 || resp.StatusCode >= 300 {
		return fmt.Errorf("%s returned %s", path, resp.Status)
	}
	return nil
}

func (c *Client) ApplyHotspotUser(ctx context.Context, _ domain.Router, user domain.HotspotUser) error {
	return c.post(ctx, "/rest/ip/hotspot/user/add", routerOSUserDTO{
		Name: user.Username, Password: user.Password, Profile: user.Profile,
	})
}

func (c *Client) ApplyQueue(ctx context.Context, _ domain.Router, queue domain.QueueSpec) error {
	return c.post(ctx, "/rest/queue/simple/add", routerOSQueueDTO{
		Name: "agent-" + queue.Target, Target: queue.Target, MaxLimit: queue.MaxLimit,
	})
}
