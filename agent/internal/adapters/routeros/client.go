// Package routeros is layer 3/4: outbound adapter with an anti-corruption mapper.
package routeros

import (
	"bytes"
	"context"
	"crypto/tls"
	"encoding/json"
	"fmt"
	"net/http"
	"net/url"
	"strings"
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
	return NewWithTLS(baseURL, user, password, false)
}

// NewWithTLS configures the RouterOS HTTPS client. Skipping certificate checks
// must be limited to isolated labs using RouterOS self-signed certificates.
func NewWithTLS(baseURL, user, password string, insecureSkipVerify bool) *Client {
	return &Client{
		BaseURL:  baseURL,
		User:     user,
		Password: password,
		HTTP: &http.Client{
			Timeout:   10 * time.Second,
			Transport: &http.Transport{TLSClientConfig: &tls.Config{InsecureSkipVerify: insecureSkipVerify}},
		},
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

func (c *Client) findID(ctx context.Context, path, field, value string) (string, error) {
	requestURL := c.BaseURL + path + "?" + url.QueryEscape(field) + "=" + url.QueryEscape(value)
	req, err := http.NewRequestWithContext(ctx, http.MethodGet, requestURL, nil)
	if err != nil {
		return "", fmt.Errorf("build lookup %s: %w", path, err)
	}
	req.SetBasicAuth(c.User, c.Password)
	resp, err := c.HTTP.Do(req)
	if err != nil {
		return "", fmt.Errorf("lookup %s: %w", path, err)
	}
	defer resp.Body.Close()
	if resp.StatusCode < 200 || resp.StatusCode >= 300 {
		return "", fmt.Errorf("lookup %s returned %s", path, resp.Status)
	}
	var rows []struct {
		ID string `json:".id"`
	}
	if err := json.NewDecoder(resp.Body).Decode(&rows); err != nil {
		return "", fmt.Errorf("decode lookup %s: %w", path, err)
	}
	if len(rows) == 0 {
		return "", nil
	}
	if rows[0].ID == "" {
		return "", fmt.Errorf("lookup %s returned an item without .id", path)
	}
	return rows[0].ID, nil
}

func (c *Client) remove(ctx context.Context, path, field, value string) error {
	id, err := c.findID(ctx, path, field, value)
	if err != nil || id == "" {
		return err
	}
	// RouterOS item identifiers begin with an asterisk (for example, *2).
	// Its REST API rejects the percent-encoded form, so preserve only that
	// character while path-escaping the rest of the identifier.
	escapedID := strings.ReplaceAll(url.PathEscape(id), "%2A", "*")
	req, err := http.NewRequestWithContext(ctx, http.MethodDelete, c.BaseURL+path+"/"+escapedID, nil)
	if err != nil {
		return fmt.Errorf("build remove %s: %w", path, err)
	}
	req.SetBasicAuth(c.User, c.Password)
	resp, err := c.HTTP.Do(req)
	if err != nil {
		return fmt.Errorf("remove %s: %w", path, err)
	}
	defer resp.Body.Close()
	if resp.StatusCode < 200 || resp.StatusCode >= 300 {
		return fmt.Errorf("remove %s returned %s", path, resp.Status)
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

func (c *Client) RevokeHotspotUser(ctx context.Context, _ domain.Router, username string) error {
	return c.remove(ctx, "/rest/ip/hotspot/user", "name", username)
}

func (c *Client) RevokeQueue(ctx context.Context, _ domain.Router, target string) error {
	return c.remove(ctx, "/rest/queue/simple", "name", "agent-"+target)
}
