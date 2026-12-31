package fluidfriction

import (
	"errors"
	"math"
	"regexp"
	"strings"
	"testing"
)

func dispatchReplay[T Float](t *testing.T) {
	t.Helper()
	if r := replay(t, "friction_factor", FrictionFactor[T]); r.rows != 27 {
		t.Errorf("default rows=%d, want 27", r.rows)
	}
	rows := readFriction(t, fixtureFile[T]("friction"))
	for _, m := range Methods() {
		t.Run(m.Name(), func(t *testing.T) {
			if m > MethodVonKarman {
				r := replay(t, m.Name(), func(re, ed T) (T, error) { return FrictionFactorWith(m, re, ed) })
				if r.rows != 140 {
					t.Errorf("rows=%d, want 140", r.rows)
				}
				return
			}
			checked := 0
			for _, row := range rows {
				re := orDefault(row.re, 1e5)
				if row.function != m.Name() || re < LaminarTransitionPipe || row.o == nil {
					continue
				}
				y, err := FrictionFactorWith(m, T(re), T(orDefault(row.ed, 0)))
				var r report
				reportFailures(t, m.Name(), checkFrictionRow(row, y, err, &r))
				checked++
			}
			if checked == 0 {
				t.Fatal("no fixture rows checked")
			}
		})
	}
}

func TestDispatchReplayF64(t *testing.T) { dispatchReplay[float64](t) }

func TestDispatchReplayF32(t *testing.T) { dispatchReplay[float32](t) }

func TestDispatchAllMethodsHaveDistinctFixtureNames(t *testing.T) {
	names := make(map[string]bool)
	for _, row := range readFriction(t, "friction.tsv") {
		names[row.function] = true
	}
	seen := make(map[string]bool)
	for _, m := range Methods() {
		if seen[m.Name()] || !names[m.Name()] {
			t.Errorf("duplicate or missing fixture name %q", m.Name())
		}
		seen[m.Name()] = true
	}
	if len(seen) != 34 {
		t.Errorf("distinct names=%d, want 34", len(seen))
	}
}

func dispatchInputs[T Float](t *testing.T) {
	t.Helper()
	for _, m := range Methods() {
		f := func(re, ed T) (T, error) { return FrictionFactorWith(m, re, ed) }
		reportFailures(t, m.Name(), checkInvalid(f, true, true))
		for _, re := range []float64{1000, 2000, LaminarTransitionPipe - 1} {
			want, werr := Laminar(T(re))
			if werr != nil {
				t.Fatal(werr)
			}
			got, err := f(T(re), T(1e-4))
			def, derr := FrictionFactor(T(re), T(1e-4))
			if err != nil || derr != nil || got != want || def != want {
				t.Errorf("%s re=%g: got %g/%g, %v/%v; want %g", m, re, got, def, err, derr, want)
			}
		}
		for _, re := range []float64{1000, LaminarTransitionPipe} {
			for _, ed := range []float64{-1, math.NaN(), math.Inf(1), math.Inf(-1)} {
				_, err := f(T(re), T(ed))
				requireInputName(t, err, "ed")
				_, err = FrictionFactor(T(re), T(ed))
				requireInputName(t, err, "ed")
			}
		}
	}
	for _, re := range []float64{LaminarTransitionPipe, LaminarTransitionPipe + 1, 1e5} {
		want, werr := Clamond(T(re), T(1e-4))
		if werr != nil {
			t.Fatal(werr)
		}
		got, err := FrictionFactor(T(re), T(1e-4))
		explicit, eerr := FrictionFactorWith(MethodClamond, T(re), T(1e-4))
		lam, lerr := FrictionFactorWith(MethodLaminar, T(re), T(1e-4))
		lwant, werr := Laminar(T(re))
		if werr != nil {
			t.Fatal(werr)
		}
		if err != nil || eerr != nil || lerr != nil || got != want || explicit != want || lam != lwant {
			t.Errorf("transition re=%g: default=%g explicit=%g laminar=%g errors=%v/%v/%v", re, got, explicit, lam, err, eerr, lerr)
		}
	}
}

func TestFrictionFactorInputsAndTransition(t *testing.T) {
	dispatchInputs[float64](t)
	dispatchInputs[float32](t)
}

func TestFrictionFactorUnknownMethod(t *testing.T) {
	for _, m := range []Method{-1, 34, Method(math.MaxInt32)} {
		_, err := FrictionFactorWith(m, 1e5, 1e-4)
		requireInputName(t, err, "method")
		var input *InvalidInputError
		if errors.As(err, &input) && input.Reason != "unknown method" {
			t.Errorf("reason=%q, want unknown method", input.Reason)
		}
	}
}

// pendingGo lists the Rust uncertain forms (_u, _propagate) that Go does not have yet.
// The Go row for uncertain numbers empties it.
var pendingGo = map[string]bool{
	"alshul_1952_propagate":                  true,
	"alshul_1952_u":                          true,
	"avci_karagoz_2009_propagate":            true,
	"avci_karagoz_2009_u":                    true,
	"barr_1981_propagate":                    true,
	"barr_1981_u":                            true,
	"blasius_propagate":                      true,
	"blasius_u":                              true,
	"brkic_2011_1_propagate":                 true,
	"brkic_2011_1_u":                         true,
	"brkic_2011_2_propagate":                 true,
	"brkic_2011_2_u":                         true,
	"buzzelli_2008_propagate":                true,
	"buzzelli_2008_u":                        true,
	"chen_1979_propagate":                    true,
	"chen_1979_u":                            true,
	"churchill_1973_propagate":               true,
	"churchill_1973_u":                       true,
	"churchill_1977_propagate":               true,
	"churchill_1977_u":                       true,
	"clamond_propagate":                      true,
	"clamond_u":                              true,
	"colebrook_propagate":                    true,
	"colebrook_u":                            true,
	"darcy_weisbach_propagate":               true,
	"darcy_weisbach_u":                       true,
	"eck_1973_propagate":                     true,
	"eck_1973_u":                             true,
	"fang_2011_propagate":                    true,
	"fang_2011_u":                            true,
	"friction_factor_propagate":              true,
	"friction_factor_u":                      true,
	"friction_factor_with_propagate":         true,
	"friction_factor_with_u":                 true,
	"haaland_propagate":                      true,
	"haaland_u":                              true,
	"jain_1976_propagate":                    true,
	"jain_1976_u":                            true,
	"laminar_propagate":                      true,
	"laminar_u":                              true,
	"manadilli_1997_propagate":               true,
	"manadilli_1997_u":                       true,
	"moody_propagate":                        true,
	"moody_u":                                true,
	"one_phase_dp_propagate":                 true,
	"one_phase_dp_u":                         true,
	"papaevangelo_2010_propagate":            true,
	"papaevangelo_2010_u":                    true,
	"prandtl_von_karman_nikuradse_propagate": true,
	"prandtl_von_karman_nikuradse_u":         true,
	"rao_kumar_2007_propagate":               true,
	"rao_kumar_2007_u":                       true,
	"romeo_2002_propagate":                   true,
	"romeo_2002_u":                           true,
	"round_1980_propagate":                   true,
	"round_1980_u":                           true,
	"serghides_1_propagate":                  true,
	"serghides_1_u":                          true,
	"serghides_2_propagate":                  true,
	"serghides_2_u":                          true,
	"shacham_1980_propagate":                 true,
	"shacham_1980_u":                         true,
	"sonnad_goudar_2006_propagate":           true,
	"sonnad_goudar_2006_u":                   true,
	"swamee_jain_1976_propagate":             true,
	"swamee_jain_1976_u":                     true,
	"tsal_1989_propagate":                    true,
	"tsal_1989_u":                            true,
	"von_karman_propagate":                   true,
	"von_karman_u":                           true,
	"wood_1966_propagate":                    true,
	"wood_1966_u":                            true,
	"zigrang_sylvester_1_propagate":          true,
	"zigrang_sylvester_1_u":                  true,
	"zigrang_sylvester_2_propagate":          true,
	"zigrang_sylvester_2_u":                  true,
}

func TestEveryRustFunctionHasAGoFunction(t *testing.T) {
	ports := map[string]any{
		"laminar": Laminar[float64], "colebrook": Colebrook[float64],
		"clamond": Clamond[float64], "blasius": Blasius[float64],
		"prandtl_von_karman_nikuradse": PrandtlVonKarmanNikuradse[float64], "von_karman": VonKarman[float64],
		"moody": Moody[float64], "alshul_1952": Alshul1952[float64], "wood_1966": Wood1966[float64],
		"churchill_1973": Churchill1973[float64], "eck_1973": Eck1973[float64],
		"jain_1976": Jain1976[float64], "swamee_jain_1976": SwameeJain1976[float64],
		"churchill_1977": Churchill1977[float64], "chen_1979": Chen1979[float64], "round_1980": Round1980[float64],
		"shacham_1980": Shacham1980[float64], "barr_1981": Barr1981[float64],
		"zigrang_sylvester_1": ZigrangSylvester1[float64], "zigrang_sylvester_2": ZigrangSylvester2[float64],
		"haaland": Haaland[float64], "serghides_1": Serghides1[float64], "serghides_2": Serghides2[float64],
		"tsal_1989": Tsal1989[float64], "manadilli_1997": Manadilli1997[float64], "romeo_2002": Romeo2002[float64],
		"sonnad_goudar_2006": SonnadGoudar2006[float64], "rao_kumar_2007": RaoKumar2007[float64],
		"buzzelli_2008": Buzzelli2008[float64], "avci_karagoz_2009": AvciKaragoz2009[float64],
		"papaevangelo_2010": Papaevangelo2010[float64], "brkic_2011_1": Brkic2011One[float64],
		"brkic_2011_2": Brkic2011Two[float64], "fang_2011": Fang2011[float64],
		"friction_factor": FrictionFactor[float64], "friction_factor_with": FrictionFactorWith[float64],
		"darcy_weisbach": DarcyWeisbach[float64], "one_phase_dp": OnePhaseDp[float64],
	}
	source := repoFile(t, "src/lib.rs")
	exports := regexp.MustCompile(`(?m)^pub use [^;]+;`).FindAllString(string(source), -1)
	seen := make(map[string]bool)
	for _, export := range exports {
		_, names, ok := strings.Cut(export, "::{")
		if !ok {
			names = export[strings.LastIndex(export, "::")+2:]
		}
		for _, name := range strings.FieldsFunc(names, func(r rune) bool { return r == ',' || r == '}' || r == ';' }) {
			name = strings.TrimSpace(name)
			if name == "" || name == "Float" || name == "Error" || name == "Method" || name == "LAMINAR_TRANSITION_PIPE" || name == "ExactNumber" || name == "Fraction" {
				continue
			}
			seen[name] = true
			if pendingGo[name] {
				continue
			}
			if ports[name] == nil {
				t.Errorf("Rust function %s has no Go port", name)
			}
		}
	}
	for name := range pendingGo {
		if !seen[name] {
			t.Errorf("pendingGo name %s is no longer in Rust", name)
		}
		if ports[name] != nil {
			t.Errorf("pendingGo name %s has a Go function", name)
		}
	}
	for name := range ports {
		if !seen[name] {
			t.Errorf("Go port %s has no Rust export", name)
		}
	}
}
