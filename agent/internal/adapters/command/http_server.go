// Package command is an inbound HTTP adapter for commands from the Rust API.
package command

import (
	"bytes"
	"context"
	"crypto/sha256"
	"crypto/subtle"
	"encoding/json"
	"io"
	"net/http"
	"strings"
	"sync"
	"time"

	"github.com/Robotics1025/roamnet/agent/internal/application/ports"
)

const (
	provisionPath = "/commands/provision"
	revokePath    = "/commands/revoke"
	maxBodyBytes  = 1 << 20
	keyRetention  = 24 * time.Hour
)

type provisionRequest = ports.ProvisioningCommand

type revokeRequest = ports.RevokeCommand

type commandResponse struct {
	Error string `json:"error,omitempty"`
}

type result struct {
	done        chan struct{}
	fingerprint [32]byte
	status      int
	body        []byte
	expiresAt   time.Time
}

// HTTPServer authenticates, deduplicates, and dispatches provisioning commands.
// A positive timeout bounds each application command. Successful idempotency results
// are retained for 24 hours; failed executions are retryable with the same key.
type HTTPServer struct {
	apiKey  string
	timeout time.Duration
	handler ports.AgentCommandHandler
	mu      sync.Mutex
	results map[string]*result
}

func NewHTTPHandler(handler ports.AgentCommandHandler, apiKey string, timeout time.Duration) http.Handler {
	server := &HTTPServer{
		apiKey: strings.TrimSpace(apiKey), timeout: timeout, handler: handler,
		results: make(map[string]*result),
	}
	mux := http.NewServeMux()
	mux.HandleFunc("POST "+provisionPath, server.provision)
	mux.HandleFunc("POST "+revokePath, server.revoke)
	return mux
}

func (s *HTTPServer) provision(w http.ResponseWriter, r *http.Request) {
	var req provisionRequest
	if !s.decode(w, r, &req) {
		return
	}
	req.UserID = strings.TrimSpace(req.UserID)
	req.SubscriptionID = strings.TrimSpace(req.SubscriptionID)
	req.HotspotUsername = strings.TrimSpace(req.HotspotUsername)
	req.HotspotProfile = strings.TrimSpace(req.HotspotProfile)
	req.QueueTarget = strings.TrimSpace(req.QueueTarget)
	req.QueueMaxLimit = strings.TrimSpace(req.QueueMaxLimit)
	req.VPNSource = strings.TrimSpace(req.VPNSource)
	if req.RouterID == "" || req.UserID == "" || req.SubscriptionID == "" || req.HotspotUsername == "" || req.HotspotPassword == "" || req.HotspotProfile == "" || req.QueueTarget == "" || req.QueueMaxLimit == "" || req.VPNSource != "rust_wireguard" {
		writeJSON(w, http.StatusBadRequest, commandResponse{Error: "complete provisioning payload and vpn_source=rust_wireguard are required"})
		return
	}
	s.dispatch(w, r, "provision", req, func(ctx context.Context) error {
		return s.handler.ApplyProvisioning(ctx, req)
	})
}

func (s *HTTPServer) revoke(w http.ResponseWriter, r *http.Request) {
	var req revokeRequest
	if !s.decode(w, r, &req) {
		return
	}
	req.SubscriptionID = strings.TrimSpace(req.SubscriptionID)
	req.HotspotUsername = strings.TrimSpace(req.HotspotUsername)
	req.QueueTarget = strings.TrimSpace(req.QueueTarget)
	req.VPNSource = strings.TrimSpace(req.VPNSource)
	if req.RouterID == "" || req.SubscriptionID == "" || req.HotspotUsername == "" || req.QueueTarget == "" || req.VPNSource != "rust_wireguard" {
		writeJSON(w, http.StatusBadRequest, commandResponse{Error: "subscription, resource identities, and vpn_source=rust_wireguard are required"})
		return
	}
	s.dispatch(w, r, "revoke", req, func(ctx context.Context) error {
		return s.handler.RevokeProvisioning(ctx, req)
	})
}

func (s *HTTPServer) decode(w http.ResponseWriter, r *http.Request, dst any) bool {
	if s.apiKey == "" {
		writeJSON(w, http.StatusServiceUnavailable, commandResponse{Error: "agent API key is not configured"})
		return false
	}
	provided := r.Header.Get("X-API-Key")
	if len(provided) != len(s.apiKey) || subtle.ConstantTimeCompare([]byte(provided), []byte(s.apiKey)) != 1 {
		writeJSON(w, http.StatusUnauthorized, commandResponse{Error: "invalid API key"})
		return false
	}
	if r.Header.Get("Content-Type") != "application/json" {
		writeJSON(w, http.StatusUnsupportedMediaType, commandResponse{Error: "application/json is required"})
		return false
	}
	body := http.MaxBytesReader(w, r.Body, maxBodyBytes)
	decoder := json.NewDecoder(body)
	decoder.DisallowUnknownFields()
	if err := decoder.Decode(dst); err != nil {
		writeJSON(w, http.StatusBadRequest, commandResponse{Error: "invalid JSON command"})
		return false
	}
	var trailing any
	if err := decoder.Decode(&trailing); err != io.EOF {
		writeJSON(w, http.StatusBadRequest, commandResponse{Error: "request must contain one JSON value"})
		return false
	}
	return true
}

func (s *HTTPServer) dispatch(w http.ResponseWriter, r *http.Request, operation string, command any, execute func(context.Context) error) {
	key := strings.TrimSpace(r.Header.Get("Idempotency-Key"))
	if key == "" || len(key) > 200 {
		writeJSON(w, http.StatusBadRequest, commandResponse{Error: "a valid Idempotency-Key is required"})
		return
	}
	payload, err := json.Marshal(command)
	if err != nil {
		writeJSON(w, http.StatusInternalServerError, commandResponse{Error: "could not encode command"})
		return
	}
	fingerprint := sha256.Sum256(append([]byte(operation+"\x00"), payload...))

	s.mu.Lock()
	s.pruneExpired(time.Now())
	if existing, ok := s.results[key]; ok {
		if existing.fingerprint != fingerprint {
			s.mu.Unlock()
			writeJSON(w, http.StatusConflict, commandResponse{Error: "Idempotency-Key was already used for a different command"})
			return
		}
		done := existing.done
		s.mu.Unlock()
		select {
		case <-done:
			replay(w, existing.status, existing.body)
		case <-r.Context().Done():
			writeJSON(w, http.StatusGatewayTimeout, commandResponse{Error: "command request cancelled"})
		}
		return
	}
	entry := &result{done: make(chan struct{}), fingerprint: fingerprint}
	s.results[key] = entry
	s.mu.Unlock()

	timeout := s.timeout
	if timeout <= 0 {
		timeout = 10 * time.Second
	}
	ctx, cancel := context.WithTimeout(r.Context(), timeout)
	defer cancel()
	err = execute(ctx)
	status := http.StatusNoContent
	response := []byte("{}")
	if err != nil {
		status = http.StatusBadGateway
		response, _ = json.Marshal(commandResponse{Error: "command execution failed"})
		if ctx.Err() != nil {
			status = http.StatusGatewayTimeout
			response, _ = json.Marshal(commandResponse{Error: "command execution timed out"})
		}
	}

	s.mu.Lock()
	entry.status = status
	entry.body = response
	entry.expiresAt = time.Now().Add(keyRetention)
	close(entry.done)
	if err != nil {
		delete(s.results, key)
	}
	s.mu.Unlock()
	replay(w, status, response)
}

func (s *HTTPServer) pruneExpired(now time.Time) {
	for key, entry := range s.results {
		if !entry.expiresAt.IsZero() && now.After(entry.expiresAt) {
			delete(s.results, key)
		}
	}
}

func replay(w http.ResponseWriter, status int, body []byte) {
	w.Header().Set("Content-Type", "application/json")
	w.Header().Set("Idempotency-Replayed", "true")
	w.WriteHeader(status)
	_, _ = io.Copy(w, bytes.NewReader(body))
}

func writeJSON(w http.ResponseWriter, status int, body commandResponse) {
	w.Header().Set("Content-Type", "application/json")
	w.WriteHeader(status)
	_ = json.NewEncoder(w).Encode(body)
}
