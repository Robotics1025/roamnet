// Composition root: the only place concrete adapters are constructed.
package main

import (
	"context"
	"log"
	"os"
	"strings"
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

func requiredEnv(key string) string {
	var value string
	if path := os.Getenv(key + "_FILE"); path != "" {
		contents, err := os.ReadFile(path)
		if err != nil {
			log.Fatalf("unable to read secret file configured by %s_FILE", key)
		}
		value = strings.TrimSpace(string(contents))
	} else {
		value = os.Getenv(key)
	}
	if value == "" {
		log.Fatalf("required configuration %s (or %s_FILE) is missing", key, key)
	}
	return value
}

func main() {
	router, err := domain.NewRouter(requiredEnv("ROAMNET_ROUTER_ID"), requiredEnv("ROAMNET_ROUTER_ADDRESS"))
	if err != nil {
		log.Fatal(err)
	}
	user, err := domain.NewHotspotUser(requiredEnv("ROAMNET_TEST_USER"), requiredEnv("ROAMNET_TEST_PASSWORD"), "default")
	if err != nil {
		log.Fatal(err)
	}
	queue, err := domain.NewQueueSpec("10.99.2.100/32", env("ROAMNET_MAX_LIMIT", "5M/5M"))
	if err != nil {
		log.Fatal(err)
	}

	apiKey := requiredEnv("ROAMNET_AGENT_API_KEY")
	if len(apiKey) < 32 {
		log.Fatal("ROAMNET_AGENT_API_KEY must be at least 32 characters")
	}
	ros := routeros.New(router.Address, requiredEnv("ROAMNET_ROUTER_USER"), requiredEnv("ROAMNET_ROUTER_PASSWORD"))
	sink := telemetry.New(requiredEnv("ROAMNET_API_URL"), apiKey)
	uc := usecases.NewApplyProvisioning(ros, sink)

	ctx, cancel := context.WithTimeout(context.Background(), 30*time.Second)
	defer cancel()
	if err := uc.Execute(ctx, router, user, queue); err != nil {
		log.Fatalf("provisioning failed: %v", err)
	}
	log.Printf("provisioning applied to %s", router.ID)
}
