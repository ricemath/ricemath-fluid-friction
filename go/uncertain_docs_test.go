package fluidfriction

import (
	"regexp"
	"slices"
	"strings"
	"testing"
)

func TestDocsGoUncertaintySection(t *testing.T) {
	doc, source := string(repoFile(t, "docs/go.md")), readText(t, "uncertain_example_test.go")
	plainAt, uncertainAt := strings.Index(doc, "## Example"), strings.Index(doc, "## Uncertainty")
	if plainAt < 0 || uncertainAt < plainAt {
		t.Fatal("docs/go.md: the Uncertainty section must follow the Example section")
	}
	if strings.Contains(strings.ToLower(doc[:uncertainAt]), "uncertain") {
		t.Error("docs/go.md mentions uncertainty before its own section")
	}
	section := doc[uncertainAt:]
	if !strings.Contains(section, "do not change") {
		t.Error("the section does not state that plain calls do not change")
	}
	re := regexp.MustCompile(`(?m)^[ \t]*// docs:uncertain-(?:plain|u)\n((?:[^\n]*\n)*?)[ \t]*// docs:uncertain-end$`)
	parts := re.FindAllStringSubmatch(source, -1)
	if len(parts) != 2 {
		t.Fatalf("uncertain_example_test.go has %d marked parts, want 2", len(parts))
	}
	blocks := fenced(section, "go")
	for _, part := range parts {
		code := strings.Join(trimmedLines(part[1]), "\n")
		if !slices.ContainsFunc(blocks, func(b string) bool {
			return strings.Contains("\n"+strings.Join(trimmedLines(b), "\n")+"\n", "\n"+code+"\n")
		}) {
			t.Errorf("no go block of the section holds:\n%s", code)
		}
	}
}
