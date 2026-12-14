package fluidfriction

import (
	"io/fs"
	"os"
	"os/exec"
	"path/filepath"
	"strings"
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

// TestRepoHelpers exercises the same paths from the module root and a subfolder.
func TestRepoHelpers(t *testing.T) {
	root := string(repoFile(t, "go/go.mod"))
	dir := repoDir(t, "go")
	data, err := fs.ReadFile(dir, "go.mod")
	if err != nil || string(data) != root {
		t.Fatalf("repository directory: %q, %v", data, err)
	}
	t.Chdir("cgo")
	if got := string(repoFile(t, "go/go.mod")); got != root {
		t.Fatalf("subfolder read: %q, want %q", got, root)
	}
}

// TestRepoMissing checks skip and failure behavior without changing repository files.
func TestRepoMissing(t *testing.T) {
	const missing = "go/testdata/absent-repository-input"
	if helper := os.Getenv("RICEMATH_REPO_HELPER"); helper != "" {
		if helper == "file" {
			repoFile(t, missing)
		} else {
			repoDir(t, missing)
		}
		t.Fatal("missing repository input was accepted")
	}
	executable, err := os.Executable()
	if err != nil {
		t.Fatal(err)
	}
	for _, helper := range []string{"file", "dir"} {
		for _, required := range []string{"", "1"} {
			t.Run(helper+"/required="+required, func(t *testing.T) {
				t.Setenv("RICEMATH_REPO_HELPER", helper)
				t.Setenv("RICEMATH_REPO_TESTS", required)
				cmd := exec.Command(executable, "-test.run=^TestRepoMissing$", "-test.v") //nolint:gosec // Runs this test binary to observe Fatal and Skip.
				out, err := cmd.CombinedOutput()
				if required == "1" {
					if err == nil || !strings.Contains(string(out), missing) || !strings.Contains(string(out), "FAIL") {
						t.Fatalf("required input: %v\n%s", err, out)
					}
				} else if err != nil || !strings.Contains(string(out), missing+": not in a clone of the repository") || !strings.Contains(string(out), "SKIP") {
					t.Fatalf("optional input: %v\n%s", err, out)
				}
			})
		}
	}
}
