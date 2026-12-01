package fluidfriction

import (
	"errors"
	"fmt"
	"math"
	"os"
	"path/filepath"
	"strings"
	"testing"

	"github.com/ricemath/ricemath-fluid-friction-rust/go/internal/fixture"
)

func TestVersion(t *testing.T) {
	text := readText(t, "../Cargo.toml")
	var cargo string
	for _, line := range strings.Split(text, "\n") {
		const prefix = "version = \""
		if strings.HasPrefix(line, prefix) && strings.HasSuffix(line, "\"") {
			cargo = strings.TrimSuffix(strings.TrimPrefix(line, prefix), "\"")
			break
		}
	}
	if cargo == "" {
		t.Fatal("Cargo.toml has no version line")
	}
	if Version != cargo {
		t.Fatalf("Version %s, Cargo.toml %s", Version, cargo)
	}
	if LaminarTransitionPipe != 2040 {
		t.Fatal(LaminarTransitionPipe)
	}
}

func TestModuleFile(t *testing.T) {
	text := readText(t, "go.mod")
	const moduleLine = "module github.com/ricemath/ricemath-fluid-friction-rust/go"
	if !strings.Contains(text, moduleLine) || !strings.Contains(text, "\ngo 1.24\n") {
		t.Fatalf("go.mod %q", text)
	}
	for _, line := range strings.Split(text, "\n") {
		if strings.HasPrefix(strings.TrimSpace(line), "require") {
			t.Fatalf("require line %q", line)
		}
	}
	if _, err := os.Stat("go.sum"); !os.IsNotExist(err) {
		t.Fatal("go.sum must not exist")
	}
}

func TestMethods(t *testing.T) {
	src := readText(t, "../src/dispatch.rs")
	rust := rustMethodNames(t, src)
	got := Methods()
	idents := []Method{
		MethodLaminar, MethodColebrook, MethodClamond, MethodBlasius,
		MethodPrandtlVonKarmanNikuradse, MethodVonKarman, MethodMoody, MethodAlshul1952,
		MethodWood1966, MethodChurchill1973, MethodEck1973, MethodJain1976,
		MethodSwameeJain1976, MethodChurchill1977, MethodChen1979, MethodRound1980,
		MethodShacham1980, MethodBarr1981, MethodZigrangSylvester1, MethodZigrangSylvester2,
		MethodHaaland, MethodSerghides1, MethodSerghides2, MethodTsal1989,
		MethodManadilli1997, MethodRomeo2002, MethodSonnadGoudar2006, MethodRaoKumar2007,
		MethodBuzzelli2008, MethodAvciKaragoz2009, MethodPapaevangelo2010, MethodBrkic2011One,
		MethodBrkic2011Two, MethodFang2011,
	}
	if len(got) != 34 || len(rust) != 34 || len(idents) != 34 {
		t.Fatalf("counts got %d rust %d idents %d", len(got), len(rust), len(idents))
	}
	for i := range got {
		if got[i] != idents[i] || int(got[i]) != i || got[i].Name() != rust[i] || got[i].String() != rust[i] {
			t.Fatalf("method %d: got %d %q rust %q", i, got[i], got[i].Name(), rust[i])
		}
		if !strings.Contains(src, `"`+rust[i]+`"`) {
			t.Fatalf("dispatch.rs missing %s", rust[i])
		}
	}
	if MethodFang2011.Name() != "fang_2011" {
		t.Fatalf("fang %q", MethodFang2011.Name())
	}
	owned := Methods()
	owned[0] = MethodFang2011
	if Methods()[0] != MethodLaminar {
		t.Fatal("Methods returned a shared slice")
	}
	if Method(-1).Name() != "" || Method(34).Name() != "" || Method(99).String() != "" {
		t.Fatal("unknown method")
	}
}

func TestChecks(t *testing.T) {
	if err := checkRe(1.0); err != nil {
		t.Fatal(err)
	}
	err := checkRe(0.0)
	assertInvalid(t, err, "re", "must be finite and greater than 0")
	if checkRe(float32(math.NaN())) == nil || checkRe(math.Inf(1)) == nil {
		t.Fatal("nonfinite re")
	}
	if err = checkEd(float32(0)); err != nil {
		t.Fatal(err)
	}
	assertInvalid(t, checkEd(-1e-9), "ed", "must be finite and at least 0")
	got, err := value(0.5)
	if err != nil || got != 0.5 {
		t.Fatalf("value %v %v", got, err)
	}
	_, err = value(0.0)
	var nv *NoValueError
	if !errors.As(err, &nv) || !errors.Is(err, ErrNoValue) || errors.Is(err, ErrInvalidInput) {
		t.Fatal(err)
	}
	const reason = "the formula gives no positive finite value for these inputs"
	if nv.Reason != reason || err.Error() != "no value: "+reason {
		t.Fatalf("novalue %q", err.Error())
	}
	if _, err = value(float32(math.NaN())); err == nil {
		t.Fatal("nan value")
	}
}

func TestLaminar(t *testing.T) {
	got64, err := Laminar(128.0)
	if err != nil || got64 != 0.5 {
		t.Fatalf("f64 %v %v", got64, err)
	}
	got32, err := Laminar(float32(128))
	if err != nil || got32 != 0.5 {
		t.Fatalf("f32 %v %v", got32, err)
	}
	_, err = Laminar(0.0)
	assertInvalid(t, err, "re", "must be finite and greater than 0")
	_, err = Laminar(float32(0))
	if !errors.Is(err, ErrInvalidInput) {
		t.Fatal(err)
	}
	if _, err = Laminar(-1.0); !errors.Is(err, ErrInvalidInput) {
		t.Fatal(err)
	}
	if _, err = Laminar(math.Float64frombits(1)); !errors.Is(err, ErrNoValue) {
		t.Fatal(err)
	}
}

func TestErrors(t *testing.T) {
	plain := &InvalidInputError{Name: "re", Reason: "x"}
	if plain.Error() != "invalid input re: x" {
		t.Fatalf("display %q", plain.Error())
	}
	if errors.Unwrap(plain) != nil {
		t.Fatal("source")
	}
	wrapped := fmt.Errorf("wrap: %w", plain)
	if !errors.Is(wrapped, ErrInvalidInput) || errors.Is(wrapped, ErrNoValue) {
		t.Fatal("wrapped Is")
	}
	var got *InvalidInputError
	if !errors.As(wrapped, &got) || got.Name != "re" {
		t.Fatal("As")
	}
	nv := &NoValueError{Reason: "why"}
	if nv.Error() != "no value: why" || !errors.Is(nv, ErrNoValue) || errors.Is(nv, ErrInvalidInput) {
		t.Fatal("NoValue sentinel")
	}
	if !errors.Is(plain, ErrInvalidInput) || errors.Is(plain, ErrNoValue) {
		t.Fatal("InvalidInput sentinel")
	}
}

func TestFixtureRows(t *testing.T) {
	checks := []struct {
		path string
		rows int
	}{
		{"../tests/fixtures/friction.tsv", 4472},
		{"../tests/fixtures/friction_f32.tsv", 4470},
		{"../tests/fixtures/pressure.tsv", 129},
		{"../tests/fixtures/pressure_f32.tsv", 129},
	}
	for _, c := range checks {
		table, err := fixture.Read(c.path)
		if err != nil {
			t.Fatal(err)
		}
		if len(table.Rows) != c.rows {
			t.Fatalf("%s: %d rows", c.path, len(table.Rows))
		}
	}
	friction, err := fixture.Read("../tests/fixtures/friction.tsv")
	if err != nil {
		t.Fatal(err)
	}
	if friction.Col("k") != 7 || friction.Col("not-a-column") != -1 {
		t.Fatalf("columns k=%d", friction.Col("k"))
	}
	if !sawDash(t, friction) {
		t.Fatal("no dash field")
	}
	k := friction.Rows[0][friction.Col("k")]
	kv, ok, err := fixture.Float(k)
	if err != nil || !ok || !(kv > 0) {
		t.Fatalf("k %q -> %v ok %v err %v", k, kv, ok, err)
	}
}

func TestFixtureRejects(t *testing.T) {
	dir := t.TempDir()
	bad := filepath.Join(dir, "bad.tsv")
	body := []byte("# comment\na\tb\n1\t2\n3\n")
	if err := os.WriteFile(bad, body, 0o600); err != nil {
		t.Fatal(err)
	}
	if _, err := fixture.Read(bad); err == nil {
		t.Fatal("want field-count error")
	}
	empty := filepath.Join(dir, "empty.tsv")
	if err := os.WriteFile(empty, []byte("# only\n\n"), 0o600); err != nil {
		t.Fatal(err)
	}
	if _, err := fixture.Read(empty); err == nil {
		t.Fatal("want missing column error")
	}
	if _, ok, err := fixture.Float("nope"); err == nil || ok {
		t.Fatal("bad float")
	}
	v, ok, err := fixture.Float("2")
	if err != nil || !ok || v != 2 {
		t.Fatalf("float %v %v %v", v, ok, err)
	}
}

func assertInvalid(t *testing.T, err error, name, reason string) {
	t.Helper()
	var ie *InvalidInputError
	if !errors.As(err, &ie) || ie.Name != name || ie.Reason != reason || !errors.Is(err, ErrInvalidInput) {
		t.Fatal(err)
	}
	if err.Error() != "invalid input "+name+": "+reason {
		t.Fatalf("display %q", err.Error())
	}
}

func sawDash(t *testing.T, table *fixture.Table) bool {
	t.Helper()
	for _, row := range table.Rows {
		for _, field := range row {
			if field != "-" {
				continue
			}
			v, ok, err := fixture.Float(field)
			if err != nil || ok || v != 0 {
				t.Fatalf("dash %v %v %v", v, ok, err)
			}
			return true
		}
	}
	return false
}

func rustMethodNames(t *testing.T, src string) []string {
	t.Helper()
	var names []string
	in := false
	for _, line := range strings.Split(src, "\n") {
		if strings.Contains(line, "fn name(") {
			in = true
			continue
		}
		if !in {
			continue
		}
		if strings.TrimSpace(line) == "}" {
			break
		}
		const mark = `=> "`
		i := strings.Index(line, mark)
		if i < 0 {
			continue
		}
		rest := line[i+len(mark):]
		end := strings.Index(rest, `"`)
		if end < 0 {
			t.Fatalf("bad name line %s", line)
		}
		names = append(names, rest[:end])
	}
	if len(names) != 34 {
		t.Fatalf("dispatch.rs names: %d", len(names))
	}
	return names
}

func readText(t *testing.T, path string) string {
	t.Helper()
	data, err := os.ReadFile(path) //nolint:gosec // Test helper reads repository paths supplied by the tests.
	if err != nil {
		t.Fatal(err)
	}
	return string(data)
}
