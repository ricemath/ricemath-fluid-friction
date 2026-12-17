package fluidfriction

import (
	"errors"
	"fmt"
	"os"
	"regexp"
	"slices"
	"strings"
	"testing"
)

const outputMarker = "<!-- expected output of go/example_test.go -->"

// trimmedLines returns the lines of text without their indentation.
func trimmedLines(text string) []string {
	lines := strings.Split(strings.TrimRight(text, "\n"), "\n")
	for i := range lines {
		lines[i] = strings.TrimSpace(lines[i])
	}
	return lines
}

// fenced returns the body of each fenced block of the given language.
func fenced(doc, language string) []string {
	re := regexp.MustCompile("(?m)^```(\\w*)\n((?:[^\n]*\n)*?)```$")
	var out []string
	for _, m := range re.FindAllStringSubmatch(doc, -1) {
		if m[1] == language {
			out = append(out, m[2])
		}
	}
	return out
}

// markedParts returns the code between each "docs:start" and "docs:end" line.
func markedParts(source string) []string {
	re := regexp.MustCompile(`(?m)^[ \t]*// docs:start\n((?:[^\n]*\n)*?)[ \t]*// docs:end$`)
	matches := re.FindAllStringSubmatch(source, -1)
	out := make([]string, 0, len(matches))
	for _, m := range matches {
		out = append(out, m[1])
	}
	return out
}

// outputLines returns the "// Output:" lines of the named example function.
func outputLines(source, name string) ([]string, error) {
	_, body, found := strings.Cut(source, "func "+name+"() {\n")
	body, _, closed := strings.Cut(body, "\n}")
	_, output, marked := strings.Cut(body, "// Output:\n")
	if !found || !closed || !marked {
		return nil, fmt.Errorf("%s has no // Output: block", name)
	}
	lines := trimmedLines(output)
	for i := range lines {
		lines[i] = strings.TrimPrefix(lines[i], "// ")
	}
	return lines, nil
}

// checkExample reports how the document differs from the example source.
func checkExample(doc, source string) error {
	parts := markedParts(source)
	if len(parts) != 2 {
		return fmt.Errorf("example_test.go has %d marked parts, want 2", len(parts))
	}
	blocks := fenced(doc, "go")
	for _, part := range parts {
		code := strings.Join(trimmedLines(part), "\n")
		if !slices.ContainsFunc(blocks, func(block string) bool {
			return strings.Contains("\n"+strings.Join(trimmedLines(block), "\n")+"\n", "\n"+code+"\n")
		}) {
			return fmt.Errorf("no go block of docs/go.md holds the part:\n%s", code)
		}
	}
	var want []string
	for _, name := range []string{"ExampleFrictionFactorWith", "Example_errors"} {
		lines, err := outputLines(source, name)
		if err != nil {
			return err
		}
		want = append(want, lines...)
	}
	_, after, found := strings.Cut(doc, outputMarker+"\n")
	texts := fenced(after, "text")
	if !found || !strings.HasPrefix(after, "```text\n") || len(texts) == 0 {
		return errors.New("docs/go.md has no text block after the marker line")
	}
	got := strings.Split(strings.TrimSuffix(texts[0], "\n"), "\n")
	for i := range max(len(got), len(want)) {
		var g, w string
		if i < len(got) {
			g = got[i]
		}
		if i < len(want) {
			w = want[i]
		}
		if g != w {
			return fmt.Errorf("output line %d: docs/go.md has %q, example_test.go has %q", i+1, g, w)
		}
	}
	return nil
}

func TestDocsGoHoldsTheExample(t *testing.T) {
	doc, source := string(repoFile(t, "docs/go.md")), readText(t, "example_test.go")
	if err := checkExample(doc, source); err != nil {
		t.Fatal(err)
	}
	// A changed output line of the document must fail and be named.
	before, after, _ := strings.Cut(doc, outputMarker)
	changed := before + outputMarker + strings.Replace(after, "haaland ", "changed ", 1)
	err := checkExample(changed, source)
	if err == nil || !strings.Contains(err.Error(), `"changed `) {
		t.Fatalf("a changed output line gave %v", err)
	}
}

func TestDocsGoNamesEveryFunction(t *testing.T) {
	doc := string(repoFile(t, "docs/go.md"))
	// The values of the map of TestEveryRustFunctionHasAGoFunction.
	ports := regexp.MustCompile(`": (\w+)\[float64\]`).FindAllStringSubmatch(readText(t, "dispatch_test.go"), -1)
	if len(ports) != 38 {
		t.Fatalf("found %d functions in the map, want 38", len(ports))
	}
	for _, port := range ports {
		if !regexp.MustCompile(`\b` + port[1] + `\b`).MatchString(doc) {
			t.Errorf("docs/go.md does not name %s", port[1])
		}
	}
}

func TestGoReadmeHasTheSectionsInOrder(t *testing.T) {
	doc := readText(t, "README.md")
	pos := 0
	for _, h := range []string{
		"# fluidfriction\n",
		"[![Go Reference](https://pkg.go.dev/badge/ricemath.com/fluid-friction.svg)](https://pkg.go.dev/ricemath.com/fluid-friction)",
		"\n## Install\n", "\n## Example\n", "\n## Functions\n", "\n## Errors\n", "\n## Accuracy\n",
		"\n## Versions\n", "\n## Documentation\n", "\n## Licence\n", //nolint:misspell // It is the heading of go/README.md.
	} {
		i := strings.Index(doc[pos:], h)
		if i < 0 {
			t.Fatalf("go/README.md has no %q after byte %d", strings.TrimSpace(h), pos)
		}
		pos += i + len(h)
	}
}

func TestGoReadmeHoldsTheFirstExample(t *testing.T) {
	doc, source := readText(t, "README.md"), readText(t, "example_test.go")
	parts := markedParts(source)
	if len(parts) == 0 {
		t.Fatal("example_test.go has no marked part")
	}
	want, err := outputLines(source, "ExampleFrictionFactorWith")
	if err != nil {
		t.Fatal(err)
	}
	if err = checkReadmeExample(doc, parts[0], want); err != nil {
		t.Fatal(err)
	}
	// A changed output line must fail and be named.
	changed := strings.Replace(doc, "haaland 0.018", "changed 0.018", 1)
	err = checkReadmeExample(changed, parts[0], want)
	if err == nil || !strings.Contains(err.Error(), "output line 3") {
		t.Fatalf("a changed output line gave %v", err)
	}
}

// checkReadmeExample compares the first go block and the first text block of the Example section.
func checkReadmeExample(doc, part string, want []string) error {
	_, section, _ := strings.Cut(doc, "\n## Example\n")
	section, _, _ = strings.Cut(section, "\n## ")
	blocks, texts := fenced(section, "go"), fenced(section, "text")
	if len(blocks) == 0 || len(texts) == 0 {
		return errors.New("go/README.md has no go block and text block in Example")
	}
	var body []string
	inMain := false
	for _, l := range trimmedLines(blocks[0]) {
		if l == "func main() {" {
			inMain = true
		} else if inMain {
			body = append(body, l)
		}
	}
	if len(body) > 0 {
		body = body[:len(body)-1] // the closing brace of main
	}
	if got, w := strings.Join(body, "\n"), strings.Join(trimmedLines(part), "\n"); got != w {
		return fmt.Errorf("go/README.md example differs from example_test.go:\n%s", got)
	}
	got := trimmedLines(texts[0])
	for i := range max(len(got), len(want)) {
		var g, w string
		if i < len(got) {
			g = got[i]
		}
		if i < len(want) {
			w = want[i]
		}
		if g != w {
			return fmt.Errorf("output line %d: go/README.md has %q, example_test.go has %q", i+1, g, w)
		}
	}
	return nil
}

func TestGoDocLinksAreRelativeOrHTTPS(t *testing.T) {
	link := regexp.MustCompile(`\]\(([^)\s]+)\)`)
	for _, name := range []string{"README.md", "INSTALL.md", "CONTRIBUTING.md"} {
		text := regexp.MustCompile("(?s)```.*?```").ReplaceAllString(readText(t, name), "")
		text = regexp.MustCompile("`[^`\n]*`").ReplaceAllString(text, "")
		for _, m := range link.FindAllStringSubmatch(text, -1) {
			target := m[1]
			if strings.HasPrefix(target, "https://") || strings.HasPrefix(target, "#") {
				continue
			}
			if strings.Contains(target, "://") || strings.HasPrefix(target, "/") || strings.HasPrefix(target, "..") {
				t.Errorf("%s: link %q is not relative to go/ or https", name, target)
				continue
			}
			file, _, _ := strings.Cut(target, "#")
			if _, err := os.Stat(file); err != nil {
				t.Errorf("%s: link %q: %v", name, target, err)
			}
		}
	}
}

func TestGoChangelogTopVersionIsVersion(t *testing.T) {
	doc := readText(t, "CHANGELOG.md")
	m := regexp.MustCompile(`(?m)^## \[([^\]]+)\]`).FindStringSubmatch(doc)
	if len(m) < 2 || m[1] != Version {
		t.Fatalf("top version of CHANGELOG.md is %v, want %s", m, Version)
	}
	if !strings.Contains(doc, "go/v"+Version) {
		t.Errorf("CHANGELOG.md does not name the tag go/v%s", Version)
	}
}

func TestGoFilesHaveNoReplaceLine(t *testing.T) {
	entries, err := os.ReadDir(".")
	if err != nil {
		t.Fatal(err)
	}
	bad := regexp.MustCompile(`(?m)^\s*replace\s+ricemath\.com/fluid-friction|github\.com/ricemath/ricemath-fluid-friction-rust/go`)
	for _, e := range entries {
		name := e.Name()
		if e.IsDir() || (!strings.HasSuffix(name, ".md") && name != "doc.go") {
			continue
		}
		if bad.MatchString(readText(t, name)) {
			t.Errorf("%s has a replace line or the old module path", name)
		}
	}
}
