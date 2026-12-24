// Composition root for the per-router site agent.
package main

import (
	"context"
	"log"
	"net/http"
	"os"
	"strings"
	"time"

	"github.com/Robotics1025/roamnet/agent/internal/adapters/command"
	"github.com/Robotics1025/roamnet/agent/internal/adapters/routeros"
	"github.com/Robotics1025/roamnet/agent/internal/adapters/telemetry"
	"github.com/Robotics1025/roamnet/agent/internal/application/usecases"
	"github.com/Robotics1025/roamnet/agent/internal/domain"
)

func env(key, fallback string) string {
	if value := os.Getenv(key); value != "" {
		return value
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
	apiKey := requiredEnv("ROAMNET_AGENT_API_KEY")
	if len(apiKey) < 32 {
		log.Fatal("ROAMNET_AGENT_API_KEY must be at least 32 characters")
	}

	gateway := routeros.NewWithTLS(
		router.Address,
		requiredEnv("ROAMNET_ROUTER_USER"),
		requiredEnv("ROAMNET_ROUTER_PASSWORD"),
		strings.EqualFold(os.Getenv("ROAMNET_ROUTER_TLS_INSECURE"), "true"),
	)
	commandHandler := usecases.NewCommandHandler(router, gateway)
	commandHTTP := command.NewHTTPHandler(commandHandler, apiKey, 30*time.Second)
	mux := http.NewServeMux()
	mux.Handle("/commands/", commandHTTP)
	mux.HandleFunc("GET /healthz", func(w http.ResponseWriter, _ *http.Request) {
		w.Header().Set("Content-Type", "application/json")
		w.WriteHeader(http.StatusOK)
		_, _ = w.Write([]byte(`{"status":"ok","service":"roamnet-site-agent"}`))
	})

	telemetrySink := telemetry.New(requiredEnv("ROAMNET_API_URL"), apiKey)
	go func() {
		if err := telemetrySink.SendHeartbeat(context.Background(), router); err != nil {
			log.Printf("initial heartbeat failed: %v", err)
		}
		ticker := time.NewTicker(30 * time.Second)
		defer ticker.Stop()
		for range ticker.C {
			ctx, cancel := context.WithTimeout(context.Background(), 10*time.Second)
			err := telemetrySink.SendHeartbeat(ctx, router)
			cancel()
			if err != nil {
				log.Printf("heartbeat failed: %v", err)
			}
		}
	}()

	server := &http.Server{
		Addr:              env("ROAMNET_AGENT_LISTEN_ADDR", "0.0.0.0:8080"),
		Handler:           mux,
		ReadHeaderTimeout: 5 * time.Second,
		ReadTimeout:       35 * time.Second,
		WriteTimeout:      35 * time.Second,
		IdleTimeout:       60 * time.Second,
	}
	log.Printf("site agent for %s listening on %s", router.ID, server.Addr)
	if err := server.ListenAndServe(); err != nil && err != http.ErrServerClosed {
		log.Fatal(err)
	}
}
