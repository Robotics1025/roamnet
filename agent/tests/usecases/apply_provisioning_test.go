package usecases_test

import (
	"context"
	"errors"
	"testing"

	"github.com/Robotics1025/roamnet/agent/internal/application/usecases"
	"github.com/Robotics1025/roamnet/agent/internal/domain"
)

type fakeGateway struct {
	calls []string
	fail  string
}

func (f *fakeGateway) ApplyHotspotUser(_ context.Context, _ domain.Router, _ domain.HotspotUser) error {
	f.calls = append(f.calls, "user")
	if f.fail == "user" {
		return errors.New("boom")
	}
	return nil
}

func (f *fakeGateway) ApplyQueue(_ context.Context, _ domain.Router, _ domain.QueueSpec) error {
	f.calls = append(f.calls, "queue")
	if f.fail == "queue" {
		return errors.New("boom")
	}
	return nil
}

func (f *fakeGateway) RevokeHotspotUser(_ context.Context, _ domain.Router, _ string) error {
	return nil
}
func (f *fakeGateway) RevokeQueue(_ context.Context, _ domain.Router, _ string) error { return nil }

type fakeSink struct {
	calls int
}

func (f *fakeSink) SendHeartbeat(_ context.Context, _ domain.Router) error {
	f.calls++
	return nil
}

func TestApplyProvisioningOrderAndCompensationPoint(t *testing.T) {
	router, _ := domain.NewRouter("r1", "https://10.99.0.2")
	user, _ := domain.NewHotspotUser("u", "p", "default")
	queue, _ := domain.NewQueueSpec("10.99.2.100/32", "5M/5M")
	gw := &fakeGateway{}
	sink := &fakeSink{}
	uc := usecases.NewApplyProvisioning(gw, sink)

	if err := uc.Execute(context.Background(), router, user, queue); err != nil {
		t.Fatalf("unexpected error: %v", err)
	}
	if len(gw.calls) != 2 || gw.calls[0] != "user" || gw.calls[1] != "queue" {
		t.Fatalf("unexpected call order: %v", gw.calls)
	}
	if sink.calls != 1 {
		t.Fatalf("expected one heartbeat, got %d", sink.calls)
	}
}

func TestApplyProvisioningStopsOnFailure(t *testing.T) {
	router, _ := domain.NewRouter("r1", "https://10.99.0.2")
	user, _ := domain.NewHotspotUser("u", "p", "default")
	queue, _ := domain.NewQueueSpec("10.99.2.100/32", "5M/5M")
	gw := &fakeGateway{fail: "user"}
	uc := usecases.NewApplyProvisioning(gw, &fakeSink{})

	if err := uc.Execute(context.Background(), router, user, queue); err == nil {
		t.Fatal("expected error")
	}
	if len(gw.calls) != 1 {
		t.Fatalf("expected only hotspot call, got %v", gw.calls)
	}
}
