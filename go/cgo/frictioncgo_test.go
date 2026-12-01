//go:build cgo

package frictioncgo

import (
	"errors"
	"math"
	"reflect"
	"strings"
	"testing"

	ff "github.com/ricemath/ricemath-fluid-friction-rust/go"
	"github.com/ricemath/ricemath-fluid-friction-rust/go/internal/fixture"
)

func number(t *testing.T, s string) float64 {
	t.Helper()
	v, _, err := fixture.Float(s)
	if err != nil {
		t.Fatal(err)
	}
	return v
}

// invoke adapts fixture numbers to the exact public signature, including float32.
func invoke(fn any, args []float64) (float64, error) {
	f := reflect.ValueOf(fn)
	in := make([]reflect.Value, len(args))
	for i, x := range args {
		in[i] = reflect.ValueOf(x).Convert(f.Type().In(i))
	}
	out := f.Call(in)
	if err, ok := out[1].Interface().(error); ok {
		return out[0].Float(), err
	}
	return out[0].Float(), nil
}

func checkAgreement(t *testing.T, functions [4]any, args []float64, o, k float64, absent, narrow bool) bool {
	t.Helper()
	offset, eps := 0, 0x1p-52
	if narrow {
		offset, eps = 2, 0x1p-23
	}
	g, ge := invoke(functions[offset], args)
	c, ce := invoke(functions[offset+1], args)
	if absent {
		if !errors.Is(ge, ff.ErrNoValue) || !errors.Is(ce, ff.ErrNoValue) {
			t.Fatalf("expected NoValue: Go=%v cgo=%v", ge, ce)
		}
		return false
	}
	delta := math.Abs(g - c)
	if ge != nil || ce != nil || math.IsNaN(delta) || math.IsInf(delta, 0) || delta > 2*k*eps*math.Abs(o) {
		t.Fatalf("args=%v Go=%g (%v) cgo=%g (%v) oracle=%g k=%g", args, g, ge, c, ce, o, k)
	}
	return math.Float64bits(g) == math.Float64bits(c)
}

func agreementCases() []struct {
	name, columns string
	functions     [4]any
} {
	return []struct {
		name, columns string
		functions     [4]any
	}{
		{"laminar", "re", [4]any{ff.Laminar[float64], Laminar, ff.Laminar[float32], LaminarF32}},
		{"colebrook", "re,ed", [4]any{ff.Colebrook[float64], Colebrook, ff.Colebrook[float32], ColebrookF32}},
		{"clamond", "re,ed", [4]any{ff.Clamond[float64], Clamond, ff.Clamond[float32], ClamondF32}},
		{"blasius", "re", [4]any{ff.Blasius[float64], Blasius, ff.Blasius[float32], BlasiusF32}},
		{"prandtl_von_karman_nikuradse", "re", [4]any{ff.PrandtlVonKarmanNikuradse[float64], PrandtlVonKarmanNikuradse, ff.PrandtlVonKarmanNikuradse[float32], PrandtlVonKarmanNikuradseF32}},
		{"von_karman", "ed", [4]any{ff.VonKarman[float64], VonKarman, ff.VonKarman[float32], VonKarmanF32}},
		{"moody", "re,ed", [4]any{ff.Moody[float64], Moody, ff.Moody[float32], MoodyF32}},
		{"alshul_1952", "re,ed", [4]any{ff.Alshul1952[float64], Alshul1952, ff.Alshul1952[float32], Alshul1952F32}},
		{"wood_1966", "re,ed", [4]any{ff.Wood1966[float64], Wood1966, ff.Wood1966[float32], Wood1966F32}},
		{"churchill_1973", "re,ed", [4]any{ff.Churchill1973[float64], Churchill1973, ff.Churchill1973[float32], Churchill1973F32}},
		{"eck_1973", "re,ed", [4]any{ff.Eck1973[float64], Eck1973, ff.Eck1973[float32], Eck1973F32}},
		{"jain_1976", "re,ed", [4]any{ff.Jain1976[float64], Jain1976, ff.Jain1976[float32], Jain1976F32}},
		{"swamee_jain_1976", "re,ed", [4]any{ff.SwameeJain1976[float64], SwameeJain1976, ff.SwameeJain1976[float32], SwameeJain1976F32}},
		{"churchill_1977", "re,ed", [4]any{ff.Churchill1977[float64], Churchill1977, ff.Churchill1977[float32], Churchill1977F32}},
		{"chen_1979", "re,ed", [4]any{ff.Chen1979[float64], Chen1979, ff.Chen1979[float32], Chen1979F32}},
		{"round_1980", "re,ed", [4]any{ff.Round1980[float64], Round1980, ff.Round1980[float32], Round1980F32}},
		{"shacham_1980", "re,ed", [4]any{ff.Shacham1980[float64], Shacham1980, ff.Shacham1980[float32], Shacham1980F32}},
		{"barr_1981", "re,ed", [4]any{ff.Barr1981[float64], Barr1981, ff.Barr1981[float32], Barr1981F32}},
		{"zigrang_sylvester_1", "re,ed", [4]any{ff.ZigrangSylvester1[float64], ZigrangSylvester1, ff.ZigrangSylvester1[float32], ZigrangSylvester1F32}},
		{"zigrang_sylvester_2", "re,ed", [4]any{ff.ZigrangSylvester2[float64], ZigrangSylvester2, ff.ZigrangSylvester2[float32], ZigrangSylvester2F32}},
		{"haaland", "re,ed", [4]any{ff.Haaland[float64], Haaland, ff.Haaland[float32], HaalandF32}},
		{"serghides_1", "re,ed", [4]any{ff.Serghides1[float64], Serghides1, ff.Serghides1[float32], Serghides1F32}},
		{"serghides_2", "re,ed", [4]any{ff.Serghides2[float64], Serghides2, ff.Serghides2[float32], Serghides2F32}},
		{"tsal_1989", "re,ed", [4]any{ff.Tsal1989[float64], Tsal1989, ff.Tsal1989[float32], Tsal1989F32}},
		{"manadilli_1997", "re,ed", [4]any{ff.Manadilli1997[float64], Manadilli1997, ff.Manadilli1997[float32], Manadilli1997F32}},
		{"romeo_2002", "re,ed", [4]any{ff.Romeo2002[float64], Romeo2002, ff.Romeo2002[float32], Romeo2002F32}},
		{"sonnad_goudar_2006", "re,ed", [4]any{ff.SonnadGoudar2006[float64], SonnadGoudar2006, ff.SonnadGoudar2006[float32], SonnadGoudar2006F32}},
		{"rao_kumar_2007", "re,ed", [4]any{ff.RaoKumar2007[float64], RaoKumar2007, ff.RaoKumar2007[float32], RaoKumar2007F32}},
		{"buzzelli_2008", "re,ed", [4]any{ff.Buzzelli2008[float64], Buzzelli2008, ff.Buzzelli2008[float32], Buzzelli2008F32}},
		{"avci_karagoz_2009", "re,ed", [4]any{ff.AvciKaragoz2009[float64], AvciKaragoz2009, ff.AvciKaragoz2009[float32], AvciKaragoz2009F32}},
		{"papaevangelo_2010", "re,ed", [4]any{ff.Papaevangelo2010[float64], Papaevangelo2010, ff.Papaevangelo2010[float32], Papaevangelo2010F32}},
		{"brkic_2011_1", "re,ed", [4]any{ff.Brkic2011One[float64], Brkic2011One, ff.Brkic2011One[float32], Brkic2011OneF32}},
		{"brkic_2011_2", "re,ed", [4]any{ff.Brkic2011Two[float64], Brkic2011Two, ff.Brkic2011Two[float32], Brkic2011TwoF32}},
		{"fang_2011", "re,ed", [4]any{ff.Fang2011[float64], Fang2011, ff.Fang2011[float32], Fang2011F32}},
		{"friction_factor", "re,ed", [4]any{ff.FrictionFactor[float64], FrictionFactor, ff.FrictionFactor[float32], FrictionFactorF32}},
		{"friction_factor_with", "method,re,ed", [4]any{ff.FrictionFactorWith[float64], FrictionFactorWith, ff.FrictionFactorWith[float32], FrictionFactorWithF32}},
		{"darcy_weisbach", "fd,l,d,rho,v", [4]any{ff.DarcyWeisbach[float64], DarcyWeisbach, ff.DarcyWeisbach[float32], DarcyWeisbachF32}},
		{"one_phase_dp", "m,rho,mu,d,roughness,l", [4]any{ff.OnePhaseDp[float64], OnePhaseDp, ff.OnePhaseDp[float32], OnePhaseDpF32}},
	}
}

func TestAgreement(t *testing.T) {
	total, equal := 0, 0
	for _, file := range []string{"friction.tsv", "friction_f32.tsv", "pressure.tsv", "pressure_f32.tsv"} {
		table, err := fixture.Read("../../tests/fixtures/" + file)
		if err != nil {
			t.Fatal(err)
		}
		for _, tc := range agreementCases() {
			t.Run(file+"/"+tc.name, func(t *testing.T) {
				pressure := tc.name == "darcy_weisbach" || tc.name == "one_phase_dp"
				if pressure != strings.HasPrefix(file, "pressure") {
					t.Skip("different fixture shape")
				}
				count, bits := 0, 0
				for _, row := range table.Rows {
					name := tc.name
					if name == "friction_factor_with" {
						name = "friction_factor"
					}
					if !pressure && row[0] != name {
						continue
					}
					columns := strings.Split(tc.columns, ",")
					args := make([]float64, len(columns))
					for j, col := range columns {
						if col == "method" {
							args[j] = float64(ff.MethodClamond)
						} else {
							args[j] = number(t, row[table.Col(col)])
						}
					}
					oracle := "o"
					if pressure {
						oracle = "dp"
					}
					o, k := row[table.Col(oracle)], number(t, row[table.Col("k")])
					if checkAgreement(t, tc.functions, args, number(t, o), k, o == "-", strings.Contains(file, "_f32")) {
						bits++
					}
					if o != "-" {
						count++
					}
				}
				if count == 0 {
					t.Fatal("no value rows")
				}
				t.Logf("equal bits %d/%d", bits, count)
				total += count
				equal += bits
			})
		}
	}
	t.Logf("equal bits total %d/%d", equal, total)
}

func TestInputErrors(t *testing.T) {
	for _, tc := range []struct {
		functions [4]any
		args      []float64
		name      string
	}{
		{agreementCases()[1].functions, []float64{0, 0}, "re"},
		{agreementCases()[37].functions, []float64{10, 1000, 0, 0.1, 0, 1}, "mu"},
		{agreementCases()[35].functions, []float64{-1, 1e5, 0}, "method"},
	} {
		for _, f := range tc.functions {
			_, err := invoke(f, tc.args)
			var input *ff.InvalidInputError
			if !errors.Is(err, ff.ErrInvalidInput) || !errors.As(err, &input) || input.Name != tc.name {
				t.Fatalf("%s: %v", tc.name, err)
			}
		}
	}
}

func bench(b *testing.B, f func(float64, float64) (float64, error)) {
	for b.Loop() {
		if _, err := f(1e5, 1e-4); err != nil {
			b.Fatal(err)
		}
	}
}
func BenchmarkColebrookGo(b *testing.B)  { bench(b, ff.Colebrook[float64]) }
func BenchmarkColebrookCgo(b *testing.B) { bench(b, Colebrook) }
func BenchmarkClamondGo(b *testing.B)    { bench(b, ff.Clamond[float64]) }
func BenchmarkClamondCgo(b *testing.B)   { bench(b, Clamond) }
