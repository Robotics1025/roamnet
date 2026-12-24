package command_test

import (
	"context"
	"encoding/json"
	"net/http"
	"net/http/httptest"
	"strings"
	"sync"
	"testing"
	"time"

	commandadapter "github.com/Robotics1025/roamnet/agent/internal/adapters/command"
	"github.com/Robotics1025/roamnet/agent/internal/application/ports"
)

type fakeHandler struct {
	mu        sync.Mutex
	provision []string
	revoke    []string
	wait      bool
}

func (f *fakeHandler) ApplyProvisioning(ctx context.Context, command ports.ProvisioningCommand) error {
	if f.wait {
		<-ctx.Done()
		return ctx.Err()
	}
	f.mu.Lock()
	defer f.mu.Unlock()
	f.provision = append(f.provision, command.UserID+":"+command.SubscriptionID)
	return nil
}

func (f *fakeHandler) RevokeProvisioning(_ context.Context, command ports.RevokeCommand) error {
	f.mu.Lock()
	defer f.mu.Unlock()
	f.revoke = append(f.revoke, command.SubscriptionID)
	return nil
}

func send(handler http.Handler, path, key, idempotencyKey, body string) *httptest.ResponseRecorder {
	req := httptest.NewRequest(http.MethodPost, path, strings.NewReader(body))
	req.Header.Set("Content-Type", "application/json")
	if key != "" {
		req.Header.Set("X-API-Key", key)
	}
	if idempotencyKey != "" {
		req.Header.Set("Idempotency-Key", idempotencyKey)
	}
	response := httptest.NewRecorder()
	handler.ServeHTTP(response, req)
	return response
}

func TestProvisionRequiresAuthenticationAndValidIdempotencyKey(t *testing.T) {
	processor := &fakeHandler{}
	handler := commandadapter.NewHTTPHandler(processor, "secret", time.Second)
	body := `{"router_id":"rtr-1","user_id":"usr-1","subscription_id":"sub-1","hotspot_username":"usr-1","hotspot_password":"test-password","hotspot_profile":"default","queue_target":"10.20.0.10/32","queue_max_limit":"10M/10M","vpn_source":"rust_wireguard"}`

	if got := send(handler, "/commands/provision", "wrong", "k1", body).Code; got != http.StatusUnauthorized {
		t.Fatalf("wrong API key status = %d", got)
	}
	if got := send(handler, "/commands/provision", "secret", "", body).Code; got != http.StatusBadRequest {
		t.Fatalf("missing idempotency key status = %d", got)
	}
	if got := send(handler, "/commands/provision", "secret", "k1", body).Code; got != http.StatusNoContent {
		t.Fatalf("valid command status = %d", got)
	}
	if got := send(handler, "/commands/provision", "secret", "k1", body).Code; got != http.StatusNoContent {
		t.Fatalf("replayed command status = %d", got)
	}
	if processorCount := len(processor.provision); processorCount != 1 {
		t.Fatalf("command executed %d times, want exactly once", processorCount)
	}
}

func TestIdempotencyKeyCannotBeReusedForDifferentCommand(t *testing.T) {
	processor := &fakeHandler{}
	handler := commandadapter.NewHTTPHandler(processor, "secret", time.Second)
	first := send(handler, "/commands/provision", "secret", "same", `{"router_id":"rtr-1","user_id":"u1","subscription_id":"s1","hotspot_username":"u1","hotspot_password":"p1","hotspot_profile":"default","queue_target":"10.1.0.1/32","queue_max_limit":"10M/10M","vpn_source":"rust_wireguard"}`)
	second := send(handler, "/commands/provision", "secret", "same", `{"router_id":"rtr-1","user_id":"u2","subscription_id":"s1","hotspot_username":"u2","hotspot_password":"p2","hotspot_profile":"default","queue_target":"10.1.0.2/32","queue_max_limit":"10M/10M","vpn_source":"rust_wireguard"}`)
	if first.Code != http.StatusNoContent || second.Code != http.StatusConflict {
		t.Fatalf("statuses = %d, %d; want 204, 409", first.Code, second.Code)
	}
}

func TestRevokeEndpointDispatchesOnce(t *testing.T) {
	processor := &fakeHandler{}
	handler := commandadapter.NewHTTPHandler(processor, "secret", time.Second)
	body := `{"router_id":"rtr-1","subscription_id":"sub-9","hotspot_username":"usr-9","queue_target":"10.20.0.9/32","vpn_source":"rust_wireguard"}`
	for i := 0; i < 2; i++ {
		if got := send(handler, "/commands/revoke", "secret", "revoke-sub-9", body).Code; got != http.StatusNoContent {
			t.Fatalf("revoke status = %d", got)
		}
	}
	if len(processor.revoke) != 1 || processor.revoke[0] != "sub-9" {
		t.Fatalf("revoke calls = %v", processor.revoke)
	}
}

func TestProvisionHonorsCommandTimeout(t *testing.T) {
	processor := &fakeHandler{wait: true}
	handler := commandadapter.NewHTTPHandler(processor, "secret", 10*time.Millisecond)
	response := send(handler, "/commands/provision", "secret", "slow", `{"router_id":"rtr-1","user_id":"u1","subscription_id":"s1","hotspot_username":"u1","hotspot_password":"p1","hotspot_profile":"default","queue_target":"10.1.0.1/32","queue_max_limit":"10M/10M","vpn_source":"rust_wireguard"}`)
	if response.Code != http.StatusGatewayTimeout {
		t.Fatalf("timeout status = %d, want 504", response.Code)
	}
	var payload map[string]string
	if err := json.Unmarshal(response.Body.Bytes(), &payload); err != nil || payload["error"] != "command execution timed out" {
		t.Fatalf("unexpected timeout response: %s (%v)", response.Body.String(), err)
	}
}

func TestRejectsMalformedAndUnknownFields(t *testing.T) {
	handler := commandadapter.NewHTTPHandler(&fakeHandler{}, "secret", time.Second)
	for _, body := range []string{`{`, `{"user_id":"u1","subscription_id":"s1","unexpected":true}`} {
		if got := send(handler, "/commands/provision", "secret", "bad", body).Code; got != http.StatusBadRequest {
			t.Fatalf("body %q status = %d, want 400", body, got)
		}
	}
}
