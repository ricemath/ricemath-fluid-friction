package fluidfriction

import (
	"errors"
	"math"
	"strings"
	"testing"
)

type twoCase struct {
	name  string
	plain func(re, ed float64) (float64, error)
	u     func(a, b Measured) (Result, error)
	prop  func(x, sd []float64, corr [][]float64) (Propagated, error)
}

func twoCases() []twoCase {
	return []twoCase{
		{"Colebrook", Colebrook[float64], ColebrookU, ColebrookPropagate},
		{"Clamond", Clamond[float64], ClamondU, ClamondPropagate},
		{"Moody", Moody[float64], MoodyU, MoodyPropagate},
		{"Alshul1952", Alshul1952[float64], Alshul1952U, Alshul1952Propagate},
		{"Wood1966", Wood1966[float64], Wood1966U, Wood1966Propagate},
		{"Churchill1973", Churchill1973[float64], Churchill1973U, Churchill1973Propagate},
		{"Eck1973", Eck1973[float64], Eck1973U, Eck1973Propagate},
		{"Jain1976", Jain1976[float64], Jain1976U, Jain1976Propagate},
		{"SwameeJain1976", SwameeJain1976[float64], SwameeJain1976U, SwameeJain1976Propagate},
		{"Churchill1977", Churchill1977[float64], Churchill1977U, Churchill1977Propagate},
		{"Chen1979", Chen1979[float64], Chen1979U, Chen1979Propagate},
		{"Round1980", Round1980[float64], Round1980U, Round1980Propagate},
		{"Shacham1980", Shacham1980[float64], Shacham1980U, Shacham1980Propagate},
		{"Barr1981", Barr1981[float64], Barr1981U, Barr1981Propagate},
		{"ZigrangSylvester1", ZigrangSylvester1[float64], ZigrangSylvester1U, ZigrangSylvester1Propagate},
		{"ZigrangSylvester2", ZigrangSylvester2[float64], ZigrangSylvester2U, ZigrangSylvester2Propagate},
		{"Haaland", Haaland[float64], HaalandU, HaalandPropagate},
		{"Serghides1", Serghides1[float64], Serghides1U, Serghides1Propagate},
		{"Serghides2", Serghides2[float64], Serghides2U, Serghides2Propagate},
		{"Tsal1989", Tsal1989[float64], Tsal1989U, Tsal1989Propagate},
		{"Manadilli1997", Manadilli1997[float64], Manadilli1997U, Manadilli1997Propagate},
		{"Romeo2002", Romeo2002[float64], Romeo2002U, Romeo2002Propagate},
		{"SonnadGoudar2006", SonnadGoudar2006[float64], SonnadGoudar2006U, SonnadGoudar2006Propagate},
		{"RaoKumar2007", RaoKumar2007[float64], RaoKumar2007U, RaoKumar2007Propagate},
		{"Buzzelli2008", Buzzelli2008[float64], Buzzelli2008U, Buzzelli2008Propagate},
		{"AvciKaragoz2009", AvciKaragoz2009[float64], AvciKaragoz2009U, AvciKaragoz2009Propagate},
		{"Papaevangelo2010", Papaevangelo2010[float64], Papaevangelo2010U, Papaevangelo2010Propagate},
		{"Brkic2011One", Brkic2011One[float64], Brkic2011OneU, Brkic2011OnePropagate},
		{"Brkic2011Two", Brkic2011Two[float64], Brkic2011TwoU, Brkic2011TwoPropagate},
		{"Fang2011", Fang2011[float64], Fang2011U, Fang2011Propagate},
		{"RectangularHydraulicDiameter", RectangularHydraulicDiameter[float64], RectangularHydraulicDiameterU, RectangularHydraulicDiameterPropagate},
		{"AnnularHydraulicDiameter", AnnularHydraulicDiameter[float64], AnnularHydraulicDiameterU, AnnularHydraulicDiameterPropagate},
	}
}

func relClose(a, b, tol float64) bool {
	return math.Abs(a-b) <= tol*math.Max(math.Abs(a), math.Abs(b))+1e-300
}

// fdGrad is a central difference, an independent check of the native derivative.
func fdGrad(f func(x []float64) float64, x []float64) []float64 {
	g := make([]float64, len(x))
	for i := range x {
		h := 1e-6 * math.Abs(x[i])
		xp, xm := append([]float64(nil), x...), append([]float64(nil), x...)
		xp[i] += h
		xm[i] -= h
		g[i] = (f(xp) - f(xm)) / (2 * h)
	}
	return g
}

func pointFor(name string) []float64 {
	switch name {
	case "RectangularHydraulicDiameter":
		return []float64{0.2, 0.1}
	case "AnnularHydraulicDiameter":
		return []float64{0.05, 0.1}
	}
	return []float64{1e5, 1e-4}
}

func TestGoUncertainTwoInputParity(t *testing.T) {
	for _, c := range twoCases() {
		x := pointFor(c.name)
		want, err := c.plain(x[0], x[1])
		if err != nil {
			t.Fatalf("%s plain: %v", c.name, err)
		}
		// Nominal value has the bits of the plain output; exact inputs give 0.
		ex, err := c.u(Exact(x[0]), Exact(x[1]))
		if err != nil || math.Float64bits(ex.Value) != math.Float64bits(want) || ex.StdDev != 0 {
			t.Errorf("%s exact: %v %v", c.name, ex, err)
		}
		sd := []float64{x[0] * 0.01, x[1] * 0.01}
		corr := [][]float64{{1, 0.5}, {0.5, 1}}
		p, err := c.prop(x, sd, corr)
		if err != nil {
			t.Errorf("%s propagate: %v", c.name, err)
			continue
		}
		if math.Float64bits(p.Output.Value) != math.Float64bits(want) || len(p.Gradient) != 2 {
			t.Errorf("%s value or gradient size: %v", c.name, p)
		}
		fd := fdGrad(func(v []float64) float64 { y, e := c.plain(v[0], v[1]); return valueOrFatal(t, y, e) }, x)
		for i := range fd {
			if !relClose(fd[i], p.Gradient[i], 2e-4) {
				t.Errorf("%s gradient[%d] = %v, finite difference %v", c.name, i, p.Gradient[i], fd[i])
			}
		}
		std := StdOf(p.Gradient, sd, corr)
		if !relClose(std, p.Output.StdDev, 1e-12) {
			t.Errorf("%s correlated std %v want %v", c.name, p.Output.StdDev, std)
		}
		um, err := c.u(Measured{x[0], sd[0]}, Measured{x[1], sd[1]})
		ind, err2 := c.prop(x, sd, nil)
		if err != nil || err2 != nil || !relClose(um.StdDev, ind.Output.StdDev, 1e-12) {
			t.Errorf("%s U vs independent Propagate: %v %v %v", c.name, um, ind.Output, err)
		}
	}
}

// valueOrFatal returns y, and stops the test when the evaluation failed.
func valueOrFatal(t *testing.T, y float64, err error) float64 {
	t.Helper()
	if err != nil {
		t.Fatal(err)
	}
	return y
}

func TestGoUncertainOneInputAndPressure(t *testing.T) {
	one := []struct {
		name  string
		plain func(float64) (float64, error)
		u     func(Measured) (Result, error)
		prop  func(x, sd []float64, corr [][]float64) (Propagated, error)
		x     float64
	}{
		{"Laminar", Laminar[float64], LaminarU, LaminarPropagate, 1000},
		{"Blasius", Blasius[float64], BlasiusU, BlasiusPropagate, 1e5},
		{"PrandtlVonKarmanNikuradse", PrandtlVonKarmanNikuradse[float64], PrandtlVonKarmanNikuradseU, PrandtlVonKarmanNikuradsePropagate, 1e5},
		{"VonKarman", VonKarman[float64], VonKarmanU, VonKarmanPropagate, 1e-4},
		{"RectangularLaminarProduct", RectangularLaminarProduct[float64], RectangularLaminarProductU, RectangularLaminarProductPropagate, 0.5},
		{"AnnularLaminarProduct", AnnularLaminarProduct[float64], AnnularLaminarProductU, AnnularLaminarProductPropagate, 0.7},
		{"AnnularLaminarProductSeries", AnnularLaminarProduct[float64], AnnularLaminarProductU, AnnularLaminarProductPropagate, 0.1},
	}
	for _, c := range one {
		want, err := c.plain(c.x)
		if err != nil {
			t.Fatal(c.name, err)
		}
		p, err := c.prop([]float64{c.x}, []float64{c.x * 1e-3}, nil)
		if err != nil || math.Float64bits(p.Output.Value) != math.Float64bits(want) {
			t.Errorf("%s: %v %v", c.name, p, err)
			continue
		}
		fd := fdGrad(func(v []float64) float64 { y, e := c.plain(v[0]); return valueOrFatal(t, y, e) }, []float64{c.x})
		if !relClose(fd[0], p.Gradient[0], 1e-4) {
			t.Errorf("%s gradient %v fd %v", c.name, p.Gradient[0], fd[0])
		}
		if r, err := c.u(Exact(c.x)); err != nil || r.StdDev != 0 || r.Value != want {
			t.Errorf("%s exact: %v %v", c.name, r, err)
		}
	}
}

func TestGoUncertainDarcyWeisbach(t *testing.T) {
	x := []float64{0.02, 100, 0.1, 1000, 2}
	sd := []float64{1e-4, 1, 1e-3, 5, 0.01}
	p, err := DarcyWeisbachPropagate(x, sd, nil)
	want, werr := DarcyWeisbach(x[0], x[1], x[2], x[3], x[4])
	if werr != nil || err != nil || p.Output.Value != want {
		t.Fatal(p, err, werr)
	}
	fd := fdGrad(func(v []float64) float64 {
		y, e := DarcyWeisbach(v[0], v[1], v[2], v[3], v[4])
		return valueOrFatal(t, y, e)
	}, x)
	for i := range fd {
		if !relClose(fd[i], p.Gradient[i], 1e-5) {
			t.Errorf("darcy gradient[%d] %v fd %v", i, p.Gradient[i], fd[i])
		}
	}
	if r, err := DarcyWeisbachU(Exact(x[0]), Exact(x[1]), Exact(x[2]), Exact(x[3]), Exact(x[4])); err != nil || r.StdDev != 0 {
		t.Fatal(r, err)
	}
}

func TestGoUncertainOnePhaseDp(t *testing.T) {
	// Turbulent and laminar flow in OnePhaseDp.
	for _, y := range [][]float64{{5, 1000, 0.001, 0.1, 1e-5, 10}, {0.001, 1000, 0.001, 0.1, 1e-5, 10}} {
		s := make([]float64, 6)
		for i := range s {
			s[i] = y[i] * 1e-3
		}
		p, err := OnePhaseDpPropagate(y, s, nil)
		want, werr := OnePhaseDp(y[0], y[1], y[2], y[3], y[4], y[5])
		if werr != nil || err != nil || p.Output.Value != want {
			t.Fatal(p, err, werr)
		}
		fd := fdGrad(func(v []float64) float64 {
			r, e := OnePhaseDp(v[0], v[1], v[2], v[3], v[4], v[5])
			return valueOrFatal(t, r, e)
		}, y)
		for i := range fd {
			if !relClose(fd[i], p.Gradient[i], 1e-3) {
				t.Errorf("one phase %v gradient[%d] %v fd %v", y, i, p.Gradient[i], fd[i])
			}
		}
		r, err := OnePhaseDpU(Measured{y[0], s[0]}, Measured{y[1], s[1]}, Measured{y[2], s[2]},
			Measured{y[3], s[3]}, Measured{y[4], s[4]}, Measured{y[5], s[5]})
		if err != nil || r.Value != want {
			t.Fatal(r, err)
		}
	}
}

func TestGoUncertainDispatch(t *testing.T) {
	for m := Method(0); m < 34; m++ {
		for _, re := range []float64{300, 1e5} {
			x, sd := []float64{re, 1e-4}, []float64{re * 1e-3, 1e-6}
			want, err := FrictionFactorWith(m, re, 1e-4)
			if err != nil {
				t.Fatal(m, err)
			}
			p, err := FrictionFactorWithPropagate(m, x, sd, nil)
			if err != nil || p.Output.Value != want {
				t.Errorf("method %d re %v: %v %v", m, re, p, err)
				continue
			}
			fd := fdGrad(func(v []float64) float64 { y, e := FrictionFactorWith(m, v[0], v[1]); return valueOrFatal(t, y, e) }, x)
			for i := range fd {
				tol := 1e-3
				if !relClose(fd[i], p.Gradient[i], tol) && math.Abs(fd[i]-p.Gradient[i]) > 1e-9 {
					t.Errorf("method %d re %v gradient[%d] %v fd %v", m, re, i, p.Gradient[i], fd[i])
				}
			}
			r, err := FrictionFactorWithU(m, Measured{re, sd[0]}, Measured{1e-4, sd[1]})
			if err != nil || r.Value != want || !relClose(r.StdDev, p.Output.StdDev, 1e-9) {
				t.Errorf("method %d re %v U %v %v vs %v", m, re, r, err, p.Output)
			}
		}
	}
}

func TestGoUncertainDispatchForms(t *testing.T) {
	if r, err := FrictionFactorU(Exact(1e5), Exact(1e-4)); err != nil || r.StdDev != 0 {
		t.Fatal(r, err)
	}
	if _, err := FrictionFactorPropagate([]float64{1e5, 1e-4}, []float64{1, 1e-6}, nil); err != nil {
		t.Fatal(err)
	}
}

func TestGoUncertainDispatchSeam(t *testing.T) {
	// Near Re = 2040 the formula changes: a warning, or an unavailable output.
	sawSeam := 0
	for m := Method(0); m < 34; m++ {
		r, err := FrictionFactorWithU(m, Measured{2040, 20}, Measured{1e-4, 1e-6})
		var un *UnavailableError
		switch {
		case errors.As(err, &un) && errors.Is(err, ErrUnavailable):
			sawSeam++
		case err == nil && r.Warning != nil && r.Warning.Kind == WarningKindNearLimit && r.Warning.Input == "re":
			sawSeam++
			if !strings.Contains(r.String(), "warning: near_limit: re") {
				t.Error(r.String())
			}
		default:
			t.Errorf("method %d near seam: %v %v", m, r, err)
		}
	}
	if sawSeam != 34 {
		t.Fatal(sawSeam)
	}
	if _, err := FrictionFactorWithU(Method(99), Exact(1e5), Exact(1e-4)); !errors.Is(err, ErrInvalidInput) {
		t.Fatal(err)
	}
}

func TestGoUncertainDiagnostics(t *testing.T) {
	x, sd := []float64{1e5, 1e-4}, []float64{1, 1e-6}
	var bs *BadStdDevError
	_, err := MoodyPropagate(x, []float64{1, -1}, nil)
	if !errors.As(err, &bs) || bs.Input != "ed" || !errors.Is(err, ErrBadStdDev) {
		t.Errorf("bad std dev: %v", err)
	}
	_, err = MoodyU(Measured{1e5, math.NaN()}, Exact(1e-4))
	if !errors.As(err, &bs) || bs.Input != "re" {
		t.Errorf("bad std dev U: %v", err)
	}
	var bc *BadCorrelationError
	for _, c := range [][][]float64{{{1, 0.5}, {0.4, 1}}, {{2, 0}, {0, 1}}, {{1, 1.5}, {1.5, 1}}, {{1}}} {
		if _, err := MoodyPropagate(x, sd, c); !errors.As(err, &bc) || !errors.Is(err, ErrBadCorrelation) {
			t.Errorf("bad correlation %v: %v", c, err)
		}
	}
	if _, err := MoodyPropagate(x, sd, [][]float64{{1, 1}, {1, 1}}); err != nil {
		t.Errorf("semidefinite matrix: %v", err)
	}
}

func TestGoUncertainDiagnosticsInputs(t *testing.T) {
	sd := []float64{1, 1e-6}
	var in *InvalidInputError
	if _, err := MoodyPropagate([]float64{-1, 1e-4}, sd, nil); !errors.As(err, &in) || in.Name != "re" {
		t.Errorf("plain input error: %v", err)
	}
	if _, err := MoodyPropagate([]float64{1e5}, sd, nil); !errors.As(err, &in) {
		t.Errorf("length: %v", err)
	}
	var nv *NoValueError
	if _, err := Wood1966Propagate([]float64{1e5, 0}, sd, nil); !errors.As(err, &nv) {
		t.Errorf("no value: %v", err)
	}
	if _, err := ColebrookU(Exact(1e5), Exact(3.8)); !errors.As(err, &nv) && !errors.As(err, &in) {
		t.Errorf("colebrook ed >= 3.7: %v", err)
	}
}

func TestGoUncertainDiagnosticsUnavailable(t *testing.T) {
	// A slope that is not finite makes the output unavailable: always for
	// Propagate, and for U only when the input has a standard deviation.
	var un *UnavailableError
	if _, err := Barr1981Propagate([]float64{1e5, 0}, []float64{0, 0}, nil); !errors.As(err, &un) || !strings.Contains(err.Error(), "is not finite") {
		t.Errorf("strict slope: %v", err)
	}
	if r, err := Barr1981U(Exact(1e5), Exact(0)); err != nil || r.StdDev != 0 {
		t.Errorf("exact U: %v %v", r, err)
	}
	if _, err := Barr1981U(Measured{1e5, 1}, Measured{0, 1e-6}); !errors.As(err, &un) {
		t.Errorf("U slope: %v", err)
	}
}

func TestGoUncertainDiagnosticsWarnings(t *testing.T) {
	var in *InvalidInputError
	var un *UnavailableError
	// Warnings: near a range limit and near a seam.
	r, err := MoodyU(Measured{1e5, 1}, Measured{1e-7, 1e-6})
	if err != nil || r.Warning == nil || r.Warning.Input != "ed" || !strings.Contains(r.String(), "near_limit: ed") {
		t.Errorf("range warning: %v %v", r, err)
	}
	r, err = RectangularHydraulicDiameterU(Measured{0.1, 0.001}, Measured{0.1, 0.001})
	if err != nil || r.Warning == nil || r.Warning.Input != "width" {
		t.Errorf("rectangular seam: %v %v", r, err)
	}
	r, err = AnnularHydraulicDiameterU(Measured{0.099, 0.001}, Measured{0.1, 0.001})
	if err != nil || r.Warning == nil || r.Warning.Input != "inner_radius" {
		t.Errorf("annular warning: %v %v", r, err)
	}
	r, err = Tsal1989U(Measured{1e5, 1}, Measured{0, 1e-6})
	if err != nil && !errors.As(err, &un) {
		t.Errorf("tsal: %v", err)
	}
	// Annular product at the seam q = 1/2, k = 1/3.
	r, err = AnnularLaminarProductU(Measured{1.0 / 3.0, 0.01})
	if err != nil && !errors.As(err, &un) {
		t.Errorf("annular product seam: %v", err)
	}
	if err == nil && r.Warning == nil {
		t.Errorf("annular product seam has no warning: %v", r)
	}
	// Unavailable output at the end of the Colebrook range gives an error from OnePhaseDp as well.
	if _, err := OnePhaseDpU(Exact(5), Exact(1000), Exact(0.001), Exact(0.1), Exact(-1), Exact(10)); !errors.As(err, &in) {
		t.Errorf("one phase input: %v", err)
	}
}

func TestGoUncertainExactIsZeroAndTemperatureFree(t *testing.T) {
	// All-exact inputs give zero standard deviation for every continuous output.
	for _, c := range twoCases() {
		x := pointFor(c.name)
		p, err := c.prop(x, []float64{0, 0}, nil)
		if err != nil || p.Output.StdDev != 0 {
			t.Errorf("%s: %v %v", c.name, p, err)
		}
	}
}
