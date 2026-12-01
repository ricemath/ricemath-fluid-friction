//go:build cgo

package frictioncgo

import (
	"errors"
	"math"
	"strconv"
	"testing"

	ff "github.com/ricemath/ricemath-fluid-friction-rust/go"
	"github.com/ricemath/ricemath-fluid-friction-rust/go/internal/fixture"
)

type pairFn[T ff.Float] func(T, T) (T, error)

func single[T ff.Float](f func(T) (T, error), ed bool) pairFn[T] {
	return func(re, rough T) (T, error) {
		if ed {
			return f(rough)
		}
		return f(re)
	}
}

func number(t *testing.T, s string) float64 {
	t.Helper()
	v, _, err := fixture.Float(s)
	if err != nil {
		t.Fatal(err)
	}
	return v
}

func compare[T ff.Float](t *testing.T, o, k, eps float64, missing bool, g, c T, ge, ce error) bool {
	t.Helper()
	if missing {
		if !errors.Is(ge, ff.ErrNoValue) || !errors.Is(ce, ff.ErrNoValue) {
			t.Fatalf("expected NoValue: Go=%v cgo=%v", ge, ce)
		}
		return false
	}
	if ge != nil || ce != nil {
		t.Fatalf("Go=%v cgo=%v", ge, ce)
	}
	delta := math.Abs(float64(g) - float64(c))
	if math.IsNaN(delta) || math.IsInf(delta, 0) || delta > 2*k*eps*math.Abs(o) {
		t.Fatalf("Go=%g cgo=%g oracle=%g k=%g", g, c, o, k)
	}
	return math.Float64bits(float64(g)) == math.Float64bits(float64(c))
}

func TestAgreement(t *testing.T) {
	cases := []struct {
		name     string
		g64, c64 pairFn[float64]
		g32, c32 pairFn[float32]
	}{
		{"laminar", single(ff.Laminar[float64], false), single(Laminar, false), single(ff.Laminar[float32], false), single(LaminarF32, false)},
		{"colebrook", ff.Colebrook[float64], Colebrook, ff.Colebrook[float32], ColebrookF32},
		{"clamond", ff.Clamond[float64], Clamond, ff.Clamond[float32], ClamondF32},
		{"blasius", single(ff.Blasius[float64], false), single(Blasius, false), single(ff.Blasius[float32], false), single(BlasiusF32, false)},
		{"prandtl_von_karman_nikuradse", single(ff.PrandtlVonKarmanNikuradse[float64], false), single(PrandtlVonKarmanNikuradse, false), single(ff.PrandtlVonKarmanNikuradse[float32], false), single(PrandtlVonKarmanNikuradseF32, false)},
		{"von_karman", single(ff.VonKarman[float64], true), single(VonKarman, true), single(ff.VonKarman[float32], true), single(VonKarmanF32, true)},
		{"moody", ff.Moody[float64], Moody, ff.Moody[float32], MoodyF32},
		{"alshul_1952", ff.Alshul1952[float64], Alshul1952, ff.Alshul1952[float32], Alshul1952F32},
		{"wood_1966", ff.Wood1966[float64], Wood1966, ff.Wood1966[float32], Wood1966F32},
		{"churchill_1973", ff.Churchill1973[float64], Churchill1973, ff.Churchill1973[float32], Churchill1973F32},
		{"eck_1973", ff.Eck1973[float64], Eck1973, ff.Eck1973[float32], Eck1973F32},
		{"jain_1976", ff.Jain1976[float64], Jain1976, ff.Jain1976[float32], Jain1976F32},
		{"swamee_jain_1976", ff.SwameeJain1976[float64], SwameeJain1976, ff.SwameeJain1976[float32], SwameeJain1976F32},
		{"churchill_1977", ff.Churchill1977[float64], Churchill1977, ff.Churchill1977[float32], Churchill1977F32},
		{"chen_1979", ff.Chen1979[float64], Chen1979, ff.Chen1979[float32], Chen1979F32},
		{"round_1980", ff.Round1980[float64], Round1980, ff.Round1980[float32], Round1980F32},
		{"shacham_1980", ff.Shacham1980[float64], Shacham1980, ff.Shacham1980[float32], Shacham1980F32},
		{"barr_1981", ff.Barr1981[float64], Barr1981, ff.Barr1981[float32], Barr1981F32},
		{"zigrang_sylvester_1", ff.ZigrangSylvester1[float64], ZigrangSylvester1, ff.ZigrangSylvester1[float32], ZigrangSylvester1F32},
		{"zigrang_sylvester_2", ff.ZigrangSylvester2[float64], ZigrangSylvester2, ff.ZigrangSylvester2[float32], ZigrangSylvester2F32},
		{"haaland", ff.Haaland[float64], Haaland, ff.Haaland[float32], HaalandF32},
		{"serghides_1", ff.Serghides1[float64], Serghides1, ff.Serghides1[float32], Serghides1F32},
		{"serghides_2", ff.Serghides2[float64], Serghides2, ff.Serghides2[float32], Serghides2F32},
		{"tsal_1989", ff.Tsal1989[float64], Tsal1989, ff.Tsal1989[float32], Tsal1989F32},
		{"manadilli_1997", ff.Manadilli1997[float64], Manadilli1997, ff.Manadilli1997[float32], Manadilli1997F32},
		{"romeo_2002", ff.Romeo2002[float64], Romeo2002, ff.Romeo2002[float32], Romeo2002F32},
		{"sonnad_goudar_2006", ff.SonnadGoudar2006[float64], SonnadGoudar2006, ff.SonnadGoudar2006[float32], SonnadGoudar2006F32},
		{"rao_kumar_2007", ff.RaoKumar2007[float64], RaoKumar2007, ff.RaoKumar2007[float32], RaoKumar2007F32},
		{"buzzelli_2008", ff.Buzzelli2008[float64], Buzzelli2008, ff.Buzzelli2008[float32], Buzzelli2008F32},
		{"avci_karagoz_2009", ff.AvciKaragoz2009[float64], AvciKaragoz2009, ff.AvciKaragoz2009[float32], AvciKaragoz2009F32},
		{"papaevangelo_2010", ff.Papaevangelo2010[float64], Papaevangelo2010, ff.Papaevangelo2010[float32], Papaevangelo2010F32},
		{"brkic_2011_1", ff.Brkic2011One[float64], Brkic2011One, ff.Brkic2011One[float32], Brkic2011OneF32},
		{"brkic_2011_2", ff.Brkic2011Two[float64], Brkic2011Two, ff.Brkic2011Two[float32], Brkic2011TwoF32},
		{"fang_2011", ff.Fang2011[float64], Fang2011, ff.Fang2011[float32], Fang2011F32},
		{"friction_factor", ff.FrictionFactor[float64], FrictionFactor, ff.FrictionFactor[float32], FrictionFactorF32},
	}
	total, equal := 0, 0
	for _, file := range []string{"friction.tsv", "friction_f32.tsv"} {
		table, err := fixture.Read("../../tests/fixtures/" + file)
		if err != nil {
			t.Fatal(err)
		}
		for _, tc := range cases {
			t.Run(file+"/"+tc.name, func(t *testing.T) {
				count, bits := 0, 0
				for i, row := range table.Rows {
					if row[0] != tc.name {
						continue
					}
					re, ed, o, k := number(t, row[1]), number(t, row[2]), number(t, row[4]), number(t, row[7])
					same := false
					t.Run(strconv.Itoa(i), func(t *testing.T) {
						if file == "friction.tsv" {
							g, ge := tc.g64(re, ed)
							c, ce := tc.c64(re, ed)
							same = compare(t, o, k, 0x1p-52, row[4] == "-", g, c, ge, ce)
						} else {
							g, ge := tc.g32(float32(re), float32(ed))
							c, ce := tc.c32(float32(re), float32(ed))
							same = compare(t, o, k, 0x1p-23, row[4] == "-", g, c, ge, ce)
						}
					})
					if row[4] != "-" {
						count++
						if same {
							bits++
						}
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
	t.Logf("friction equal bits total %d/%d", equal, total)
}

func TestPressureAgreement(t *testing.T) {
	for _, file := range []string{"pressure.tsv", "pressure_f32.tsv"} {
		table, err := fixture.Read("../../tests/fixtures/" + file)
		if err != nil {
			t.Fatal(err)
		}
		for _, darcy := range []bool{false, true} {
			t.Run(file+"/"+map[bool]string{true: "DarcyWeisbach", false: "OnePhaseDp"}[darcy], func(t *testing.T) {
				bits := 0
				for i, row := range table.Rows {
					t.Run(strconv.Itoa(i), func(t *testing.T) {
						var a [13]float64
						for j, s := range row {
							a[j] = number(t, s)
						}
						var g, c float64
						var ge, ce error
						eps := 0x1p-52
						if file == "pressure.tsv" {
							if darcy {
								g, ge = ff.DarcyWeisbach(a[8], a[5], a[3], a[1], a[6])
								c, ce = DarcyWeisbach(a[8], a[5], a[3], a[1], a[6])
							} else {
								g, ge = ff.OnePhaseDp(a[0], a[1], a[2], a[3], a[4], a[5])
								c, ce = OnePhaseDp(a[0], a[1], a[2], a[3], a[4], a[5])
							}
						} else {
							var b [13]float32
							for j, v := range a {
								b[j] = float32(v)
							}
							var x, y float32
							if darcy {
								x, ge = ff.DarcyWeisbach(b[8], b[5], b[3], b[1], b[6])
								y, ce = DarcyWeisbachF32(b[8], b[5], b[3], b[1], b[6])
							} else {
								x, ge = ff.OnePhaseDp(b[0], b[1], b[2], b[3], b[4], b[5])
								y, ce = OnePhaseDpF32(b[0], b[1], b[2], b[3], b[4], b[5])
							}
							g, c, eps = float64(x), float64(y), 0x1p-23
						}
						if compare(t, a[9], a[12], eps, false, g, c, ge, ce) {
							bits++
						}
					})
				}
				t.Logf("equal bits %d/%d", bits, len(table.Rows))
			})
		}
	}
}

func TestInputErrors(t *testing.T) {
	for _, call := range []struct {
		name string
		f    func() (float64, error)
	}{
		{"re", func() (float64, error) { return ff.Colebrook(0.0, 0.0) }},
		{"re", func() (float64, error) { return Colebrook(0, 0) }},
		{"mu", func() (float64, error) { return ff.OnePhaseDp(10.0, 1000, 0, 0.1, 0, 1) }},
		{"mu", func() (float64, error) { return OnePhaseDp(10, 1000, 0, 0.1, 0, 1) }},
	} {
		_, err := call.f()
		var input *ff.InvalidInputError
		if !errors.Is(err, ff.ErrInvalidInput) || !errors.As(err, &input) || input.Name != call.name {
			t.Fatalf("%s: %v", call.name, err)
		}
	}
}

func BenchmarkColebrookGo(b *testing.B) {
	for b.Loop() {
		if _, err := ff.Colebrook(1e5, 1e-4); err != nil {
			b.Fatal(err)
		}
	}
}

func BenchmarkColebrookCgo(b *testing.B) {
	for b.Loop() {
		if _, err := Colebrook(1e5, 1e-4); err != nil {
			b.Fatal(err)
		}
	}
}

func BenchmarkClamondGo(b *testing.B) {
	for b.Loop() {
		if _, err := ff.Clamond(1e5, 1e-4); err != nil {
			b.Fatal(err)
		}
	}
}

func BenchmarkClamondCgo(b *testing.B) {
	for b.Loop() {
		if _, err := Clamond(1e5, 1e-4); err != nil {
			b.Fatal(err)
		}
	}
}
