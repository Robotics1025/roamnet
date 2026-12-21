package architecture_test

import (
	"os"
	"path/filepath"
	"strings"
	"testing"
)

func sources(t *testing.T, dir string) string {
	t.Helper()
	var b strings.Builder
	err := filepath.Walk(dir, func(path string, info os.FileInfo, err error) error {
		if err != nil {
			return err
		}
		if info.IsDir() || !strings.HasSuffix(path, ".go") {
			return nil
		}
		data, err := os.ReadFile(path)
		if err != nil {
			return err
		}
		for _, line := range strings.Split(string(data), "\n") {
			if !strings.HasPrefix(strings.TrimSpace(line), "//") {
				b.WriteString(line)
				b.WriteString("\n")
			}
		}
		return nil
	})
	if err != nil {
		t.Fatal(err)
	}
	return b.String()
}

func TestDomainHasNoOutwardImports(t *testing.T) {
	src := sources(t, "../../internal/domain")
	for _, forbidden := range []string{"net/http", "database/sql", "adapters", "usecases"} {
		if strings.Contains(src, forbidden) {
			t.Fatalf("domain/ must not import %s", forbidden)
		}
	}
}

func TestApplicationHasNoAdapterImports(t *testing.T) {
	src := sources(t, "../../internal/application")
	for _, forbidden := range []string{"net/http", "database/sql", "internal/adapters"} {
		if strings.Contains(src, forbidden) {
			t.Fatalf("application/ must not import %s", forbidden)
		}
	}
}
