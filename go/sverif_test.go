package fluidfriction

import (
	"math"
	"os"
	"strconv"
	"strings"
	"testing"
)

func sverifNumbers(t *testing.T, text string) []float64 {
	t.Helper()
	out := make([]float64, 0, strings.Count(text, ",")+1)
	for _, s := range strings.Split(text, ",") {
		v, err := strconv.ParseFloat(s, 64)
		if err != nil {
			t.Fatal(err)
		}
		out = append(out, v)
	}
	return out
}

func sverifMethod(t *testing.T, name string) Method {
	t.Helper()
	for _, m := range Methods() {
		if m.Name() == name {
			return m
		}
	}
	t.Fatalf("unknown method %s", name)
	return MethodLaminar
}

func sverifScalar[T Float](t *testing.T, f []string) (T, error) {
	t.Helper()
	name := f[0]
	if strings.Contains(f[2], ",") || strings.HasPrefix(name, "rectangular_") || strings.HasPrefix(name, "annular_") {
		x := sverifNumbers(t, f[2])
		switch name {
		case "rectangular_laminar_product":
			return RectangularLaminarProduct(T(x[0]))
		case "annular_laminar_product":
			return AnnularLaminarProduct(T(x[0]))
		case "rectangular_hydraulic_diameter":
			return RectangularHydraulicDiameter(T(x[0]), T(x[1]))
		case "annular_hydraulic_diameter":
			return AnnularHydraulicDiameter(T(x[0]), T(x[1]))
		case "one_phase_dp":
			return OnePhaseDp(T(x[0]), T(x[1]), T(x[2]), T(x[3]), T(x[4]), T(x[5]))
		case "darcy_weisbach":
			return DarcyWeisbach(T(x[0]), T(x[1]), T(x[2]), T(x[3]), T(x[4]))
		}
	}
	re, ed := 1e5, 0.0
	if f[2] != "-" {
		re = sverifNumbers(t, f[2])[0]
	}
	if f[3] != "-" {
		ed = sverifNumbers(t, f[3])[0]
	}
	if name == "friction_factor" || name == "friction_factor_with" {
		return FrictionFactor(T(re), T(ed))
	}
	functions := [34]func(T, T) (T, error){
		func(re, _ T) (T, error) { return Laminar(re) }, Colebrook[T], Clamond[T],
		func(re, _ T) (T, error) { return Blasius(re) },
		func(re, _ T) (T, error) { return PrandtlVonKarmanNikuradse(re) },
		func(_, ed T) (T, error) { return VonKarman(ed) },
		Moody[T], Alshul1952[T], Wood1966[T], Churchill1973[T], Eck1973[T],
		Jain1976[T], SwameeJain1976[T], Churchill1977[T], Chen1979[T], Round1980[T],
		Shacham1980[T], Barr1981[T], ZigrangSylvester1[T], ZigrangSylvester2[T], Haaland[T],
		Serghides1[T], Serghides2[T], Tsal1989[T], Manadilli1997[T], Romeo2002[T],
		SonnadGoudar2006[T], RaoKumar2007[T], Buzzelli2008[T], AvciKaragoz2009[T],
		Papaevangelo2010[T], Brkic2011One[T], Brkic2011Two[T], Fang2011[T],
	}
	return functions[int(sverifMethod(t, name))](T(re), T(ed))
}

func sverifUncertain(t *testing.T, f []string) {
	t.Helper()
	family, method, _ := strings.Cut(f[0], "@")
	name := strings.TrimSuffix(family, "_u")
	x, sd, want := sverifNumbers(t, f[2]), sverifNumbers(t, f[3]), sverifNumbers(t, f[4])
	call := refPropagators()[name].prop
	switch name {
	case "friction_factor_with":
		call = func(x, s []float64, c [][]float64) (Propagated, error) {
			return FrictionFactorWithPropagate(sverifMethod(t, method), x, s, c)
		}
	case "darcy_weisbach":
		call = DarcyWeisbachPropagate
	case "one_phase_dp":
		call = OnePhaseDpPropagate
	}
	if call == nil {
		t.Fatalf("missing fresh propagator %s", name)
	}
	got, err := call(x, sd, nil)
	if err != nil {
		t.Fatalf("%s: %v", name, err)
	}
	values := append([]float64{got.Output.Value, got.Output.StdDev}, got.Gradient...)
	for i, v := range values {
		if math.Abs(v-want[i]) > 1e-9*math.Abs(want[i]) {
			t.Fatalf("%s component %d: %g vs %g", f[0], i, v, want[i])
		}
	}
}

func sverifFresh[T Float](t *testing.T, kind string) {
	t.Helper()
	data, err := os.ReadFile("../tests/sverif/generated/fresh_points.tsv")
	if err != nil {
		t.Fatal(err)
	}
	ks := map[string]float64{}
	for _, row := range readFriction(t, fixtureFile[T]("friction")) {
		ks[row.function] = row.k
	}
	for _, row := range readPressure[T](t) {
		ks["one_phase_dp"], ks["darcy_weisbach"] = row.k, row.k
	}
	count := 0
	for _, line := range strings.Split(strings.TrimSpace(string(data)), "\n")[2:] {
		if strings.HasPrefix(line, "#") {
			continue
		}
		f := strings.Split(line, "\t")
		if f[1] != kind {
			continue
		}
		if strings.HasSuffix(strings.Split(f[0], "@")[0], "_u") {
			if kind == "f64" {
				sverifUncertain(t, f)
			}
			continue
		}
		sverifCheckScalar[T](t, f, kind, ks, line)
		count++
	}
	if count < 226 {
		t.Fatalf("fresh calls: %d", count)
	}
}

func TestSverifFresh(t *testing.T) {
	sverifFresh[float64](t, "f64")
	sverifFresh[float32](t, "f32")
}

func sverifCheckScalar[T Float](t *testing.T, f []string, kind string, ks map[string]float64, line string) {
	t.Helper()
	v, err := sverifScalar[T](t, f)
	if err != nil {
		t.Fatalf("%s: %v", line, err)
	}
	o := sverifNumbers(t, f[4])[0]
	k := ks[f[0]]
	if f[0] == "friction_factor_with" {
		k = ks["friction_factor"]
	}
	if strings.HasPrefix(f[0], "rectangular_") || strings.HasPrefix(f[0], "annular_") {
		k = 64
		if kind == "f32" {
			k = 4
		}
	}
	bound := k * float64(epsilon[T]()) * math.Abs(o)
	if k == 0 || math.Abs(float64(v)-o) > bound {
		t.Fatalf("%s: %g, bound %g", line, v, bound)
	}
	if f[5] != "-" {
		x := sverifNumbers(t, f[5])[0]
		if math.Abs(float64(v)-x) > k*float64(epsilon[T]())*math.Abs(x)+math.Abs(x-o) {
			t.Fatalf("X: %s", line)
		}
	}
}
