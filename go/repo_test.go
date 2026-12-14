package fluidfriction

import (
	"io/fs"
	"os"
	"path/filepath"
	"testing"
)

// repoPath finds the repository root from the nearest Go module.
func repoPath(t *testing.T, rel string) string {
	t.Helper()
	dir, err := os.Getwd()
	if err != nil {
		t.Fatal(err)
	}
	for {
		if _, err := os.Stat(filepath.Join(dir, "go.mod")); err == nil {
			return filepath.Join(filepath.Dir(dir), rel)
		}
		parent := filepath.Dir(dir)
		if parent == dir {
			t.Fatal("cannot find go.mod")
		}
		dir = parent
	}
}

// repoMissing skips only absent repository data outside a required clone.
func repoMissing(t *testing.T, rel string, err error) {
	t.Helper()
	if os.IsNotExist(err) && os.Getenv("RICEMATH_REPO_TESTS") != "1" {
		t.Skipf("%s: not in a clone of the repository", rel)
	}
	t.Fatalf("%s: %v", rel, err)
}

// repoFile reads a file relative to the repository root.
func repoFile(t *testing.T, rel string) []byte {
	t.Helper()
	data, err := fs.ReadFile(os.DirFS(filepath.Dir(repoPath(t, rel))), filepath.Base(rel))
	if err != nil {
		repoMissing(t, rel, err)
	}
	return data
}

// repoDir opens a directory relative to the repository root.
func repoDir(t *testing.T, rel string) fs.FS {
	t.Helper()
	path := repoPath(t, rel)
	info, err := os.Stat(path)
	if err != nil {
		repoMissing(t, rel, err)
	}
	if !info.IsDir() {
		t.Fatalf("%s: not a directory", rel)
	}
	return os.DirFS(path)
}
