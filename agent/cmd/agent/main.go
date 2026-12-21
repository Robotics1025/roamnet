// Composition root: the only place concrete adapters are constructed.
package main

import (
	"context"
	"log"
	"os"
	"time"

	"github.com/Robotics1025/roamnet/agent/internal/adapters/routeros"
	"github.com/Robotics1025/roamnet/agent/internal/adapters/telemetry"
	"github.com/Robotics1025/roamnet/agent/internal/application/usecases"
	"github.com/Robotics1025/roamnet/agent/internal/domain"
)

func env(key, fallback string) string {
	if v := os.Getenv(key); v != "" {
		return v
	}
	return fallback
}

func main() {
	router, err := domain.NewRouter(env("ROAMNET_ROUTER_ID", "roamnet-chr"), env("ROAMNET_ROUTER_ADDRESS", "https://10.99.0.2"))
	if err != nil {
		log.Fatal(err)
	}
	user, err := domain.NewHotspotUser(env("ROAMNET_TEST_USER", "agent-test"), env("ROAMNET_TEST_PASSWORD", ""), "default")
	if err != nil {
		log.Fatal(err)
	}
	queue, err := domain.NewQueueSpec("10.99.2.100/32", env("ROAMNET_MAX_LIMIT", "5M/5M"))
	if err != nil {
		log.Fatal(err)
	}

	ros := routeros.New(router.Address, env("ROAMNET_ROUTER_USER", "mcp-admin"), env("ROAMNET_ROUTER_PASSWORD", ""))
	sink := telemetry.New(env("ROAMNET_API_URL", "http://127.0.0.1:3000"), env("ROAMNET_AGENT_API_KEY", ""))
	uc := usecases.NewApplyProvisioning(ros, sink)

	ctx, cancel := context.WithTimeout(context.Background(), 30*time.Second)
	defer cancel()
	if err := uc.Execute(ctx, router, user, queue); err != nil {
		log.Fatalf("provisioning failed: %v", err)
	}
	log.Printf("provisioning applied to %s", router.ID)
}
