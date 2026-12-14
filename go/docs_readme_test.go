package fluidfriction

import (
	"fmt"
	"os"
	"os/exec"
	"path/filepath"
	"reflect"
	"regexp"
	"strconv"
	"strings"
	"testing"
)

// readmeFunctions maps each Go function name of go/README.md to the function.
func readmeFunctions() map[string]any {
	return map[string]any{
		"Laminar": Laminar[float64], "Colebrook": Colebrook[float64],
		"Clamond": Clamond[float64], "Blasius": Blasius[float64],
		"PrandtlVonKarmanNikuradse": PrandtlVonKarmanNikuradse[float64], "VonKarman": VonKarman[float64],
		"Moody": Moody[float64], "Alshul1952": Alshul1952[float64], "Wood1966": Wood1966[float64],
		"Churchill1973": Churchill1973[float64], "Eck1973": Eck1973[float64],
		"Jain1976": Jain1976[float64], "SwameeJain1976": SwameeJain1976[float64],
		"Churchill1977": Churchill1977[float64], "Chen1979": Chen1979[float64], "Round1980": Round1980[float64],
		"Shacham1980": Shacham1980[float64], "Barr1981": Barr1981[float64],
		"ZigrangSylvester1": ZigrangSylvester1[float64], "ZigrangSylvester2": ZigrangSylvester2[float64],
		"Haaland": Haaland[float64], "Serghides1": Serghides1[float64], "Serghides2": Serghides2[float64],
		"Tsal1989": Tsal1989[float64], "Manadilli1997": Manadilli1997[float64], "Romeo2002": Romeo2002[float64],
		"SonnadGoudar2006": SonnadGoudar2006[float64], "RaoKumar2007": RaoKumar2007[float64],
		"Buzzelli2008": Buzzelli2008[float64], "AvciKaragoz2009": AvciKaragoz2009[float64],
		"Papaevangelo2010": Papaevangelo2010[float64], "Brkic2011One": Brkic2011One[float64],
		"Brkic2011Two": Brkic2011Two[float64], "Fang2011": Fang2011[float64],
		"FrictionFactor": FrictionFactor[float64], "FrictionFactorWith": FrictionFactorWith[float64],
		"DarcyWeisbach": DarcyWeisbach[float64], "OnePhaseDp": OnePhaseDp[float64],
	}
}

// readmeMethod returns the Method that a README constant such as MethodHaaland names.
func readmeMethod(t *testing.T, constant string) Method {
	t.Helper()
	want := strings.TrimPrefix(constant, "Method")
	for _, m := range Methods() {
		if strings.EqualFold(strings.ReplaceAll(m.Name(), "_", ""), want) {
			return m
		}
	}
	t.Fatalf("README names the unknown method constant %s", constant)
	return 0
}

// readmeCall runs the first call of an example block and returns the text that the block prints.
func readmeCall(t *testing.T, code string) string {
	t.Helper()
	if m := regexp.MustCompile(`ff\.Method(\w+)\.Name\(\)`).FindStringSubmatch(code); m != nil {
		return readmeMethod(t, "Method"+m[1]).Name() + "\n"
	}
	m := regexp.MustCompile(`ff\.(\w+)\(([^)]*)\)`).FindStringSubmatch(code)
	if m == nil {
		t.Fatalf("no call in the example:\n%s", code)
	}
	fn, ok := readmeFunctions()[m[1]]
	if !ok {
		t.Fatalf("the README calls %s, which is not a function", m[1])
	}
	var args []reflect.Value
	for _, text := range strings.Split(m[2], ",") {
		text = strings.TrimSpace(strings.TrimPrefix(strings.TrimSpace(text), "ff."))
		if strings.HasPrefix(text, "Method") {
			args = append(args, reflect.ValueOf(readmeMethod(t, text)))
			continue
		}
		x, err := strconv.ParseFloat(text, 64)
		if err != nil {
			t.Fatalf("argument %q of %s: %v", text, m[1], err)
		}
		args = append(args, reflect.ValueOf(x))
	}
	out := reflect.ValueOf(fn).Call(args)
	if err, _ := out[1].Interface().(error); err != nil {
		t.Fatalf("%s gave %v", m[1], err)
	}
	return fmt.Sprintf("%.10g\n", out[0].Float())
}

func TestReadmeFunctionExamples(t *testing.T) {
	doc := readText(t, "README.md")
	blocks := regexp.MustCompile("(?s)```go\n([^`]*)```\n\nPrinted:\n\n```text\n([^`]*)```").FindAllStringSubmatch(doc, -1)
	if len(blocks) != 38 {
		t.Fatalf("README.md has %d example blocks, want 38 (37 functions and Name)", len(blocks))
	}
	for _, block := range blocks {
		if got := readmeCall(t, block[1]); got != block[2] {
			t.Errorf("example\n%s prints %q, the README shows %q", block[1], got, block[2])
		}
	}
}

func TestReadmeHasOneSectionForEachFunction(t *testing.T) {
	doc := readText(t, "README.md")
	for name := range readmeFunctions() {
		if !strings.Contains(doc, "### `"+name+"`") && !strings.Contains(doc, "(Go: `"+name+"`)") {
			t.Errorf("README.md has no section for %s", name)
		}
	}
	for _, field := range []string{"**In plain words:**", "**Call:**", "**Inputs:**", "**Result:**", "**Errors:**", "**Example:**", "**Method:**"} {
		if n := strings.Count(doc, field); n != 38 {
			t.Errorf("README.md has %d times %s, want 38", n, field)
		}
	}
}

func TestReadmePrograms(t *testing.T) {
	if testing.Short() {
		t.Skip("runs go run")
	}
	goTool, err := exec.LookPath("go")
	if err != nil {
		t.Skip("no go tool")
	}
	root, err := filepath.Abs(".")
	if err != nil {
		t.Fatal(err)
	}
	doc := readText(t, "README.md")
	programs := regexp.MustCompile("(?s)```go\n(package main[^`]*)```\n\nOutput:\n\n```text\n([^`]*)```").FindAllStringSubmatch(doc, -1)
	if len(programs) != 2 {
		t.Fatalf("README.md has %d programs, want 2", len(programs))
	}
	for i, program := range programs {
		dir := t.TempDir()
		files := map[string]string{
			"main.go": program[1],
			"go.mod":  "module m\n\ngo 1.24\n\nrequire github.com/ricemath/ricemath-fluid-friction-rust/go v0.0.0\n\nreplace github.com/ricemath/ricemath-fluid-friction-rust/go => " + root + "\n",
		}
		for name, text := range files {
			if err := os.WriteFile(filepath.Join(dir, name), []byte(text), 0o600); err != nil {
				t.Fatal(err)
			}
		}
		cmd := exec.Command(goTool, "run", ".") //nolint:gosec // The tool is the Go tool of this test run.
		cmd.Dir = dir
		cmd.Env = append(os.Environ(), "GOFLAGS=-mod=mod", "GOPROXY=off")
		out, err := cmd.CombinedOutput()
		if err != nil {
			t.Fatalf("program %d: %v\n%s", i+1, err, out)
		}
		if string(out) != program[2] {
			t.Errorf("program %d prints %q, the README shows %q", i+1, out, program[2])
		}
	}
}
