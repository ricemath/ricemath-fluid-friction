package fluidfriction

import (
	"errors"
	"fmt"
	"go/ast"
	"go/parser"
	"go/token"
	"path/filepath"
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
	re := regexp.MustCompile("(?ms)^```(\\w*)\n(.*?)^```$")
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
	re := regexp.MustCompile(`(?ms)^[ \t]*// docs:start\n(.*?)^[ \t]*// docs:end$`)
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
	doc, source := readText(t, "../docs/go.md"), readText(t, "example_test.go")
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

// exportedFunctions returns the exported functions, without methods, of the package.
func exportedFunctions(t *testing.T) []string {
	t.Helper()
	files, err := filepath.Glob("*.go")
	if err != nil {
		t.Fatal(err)
	}
	var names []string
	for _, file := range files {
		if strings.HasSuffix(file, "_test.go") {
			continue
		}
		parsed, err := parser.ParseFile(token.NewFileSet(), file, nil, 0)
		if err != nil {
			t.Fatal(err)
		}
		for _, decl := range parsed.Decls {
			if f, ok := decl.(*ast.FuncDecl); ok && f.Recv == nil && f.Name.IsExported() {
				names = append(names, f.Name.Name)
			}
		}
	}
	return names
}

func TestDocsGoNamesEveryFunction(t *testing.T) {
	doc := readText(t, "../docs/go.md")
	names := exportedFunctions(t)
	// The 38 ports of the Rust functions, and Methods.
	if len(names) != 39 {
		t.Fatalf("found %d exported functions, want 39", len(names))
	}
	for _, name := range names {
		if !regexp.MustCompile(`\b` + name + `\b`).MatchString(doc) {
			t.Errorf("docs/go.md does not name %s", name)
		}
	}
}
