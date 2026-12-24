package fluidfriction

import (
	"errors"
	"math"
	"strings"
	"testing"
)

func TestUncertainCorrelatedAndExact(t *testing.T) {
	g, u := []float64{2, -3}, []float64{0.5, 0.25}
	r := [][]float64{{1, 0.4}, {0.4, 1}}
	want := g[0]*g[0]*u[0]*u[0] + g[1]*g[1]*u[1]*u[1] + 2*g[0]*g[1]*u[0]*u[1]*0.4
	if got := StdOf(g, u, r); math.Abs(got-math.Sqrt(want)) > 1e-15 {
		t.Fatalf("got %v want %v", got, math.Sqrt(want))
	}
	p, err := Finish(1, []float64{1, 1}, []float64{0, 0}, nil, g, Spec{Names: []string{"a", "b"}})
	if err != nil || p.Output.StdDev != 0 {
		t.Fatalf("exact: %v %v", p, err)
	}
}

func TestUncertainInvalidStdDev(t *testing.T) {
	for _, s := range []float64{-1, math.Inf(1), math.NaN()} {
		_, err := Finish(1, []float64{1, 1}, []float64{0.1, s}, nil, []float64{1, 1}, Spec{Names: []string{"a", "b"}})
		var e *BadStdDevError
		if !errors.As(err, &e) || e.Input != "b" || !strings.Contains(err.Error(), "std_dev") || !errors.Is(err, ErrBadStdDev) {
			t.Fatalf("s=%v err=%v", s, err)
		}
		if _, err := NewMeasured(1, s); !errors.As(err, &e) {
			t.Fatal("NewMeasured accepted", s)
		}
	}
	if _, err := Finish(1, []float64{1}, []float64{0.1}, [][]float64{{2}}, []float64{1}, Spec{}); !errors.Is(err, ErrBadCorrelation) {
		t.Fatal(err)
	}
}

func TestUncertainRangeWarning(t *testing.T) {
	spec := Spec{Names: []string{"a"}, Ranges: []Range{{Name: "a", Lo: 0, LoOpen: true, Hi: math.Inf(1), HiOpen: true}}}
	p, err := Finish(1, []float64{1}, []float64{0.6}, nil, []float64{1}, spec)
	if err != nil || p.Output.Warning == nil || p.Output.Warning.Kind != "near_limit" || p.Output.Warning.Input != "a" {
		t.Fatalf("%v %v", p, err)
	}
	if s := p.Output.String(); !strings.Contains(s, "near_limit") || !strings.Contains(s, "a") {
		t.Fatal(s)
	}
	p, err = Finish(1, []float64{1}, []float64{0.1}, nil, []float64{1}, spec)
	if err != nil {
		t.Fatal(err)
	}
	if p.Output.Warning != nil {
		t.Fatal("unexpected warning")
	}
}

func TestUncertainSeams(t *testing.T) {
	u := []float64{0.1, 0.2}
	sides := func(a, b float64) []Side {
		return []Side{{Value: 1, Gradient: []float64{a, 0}}, {Value: 1.0005, Gradient: []float64{0, b}}}
	}
	spec := Spec{Names: []string{"a", "b"}, Seams: []Seam{{Name: "a", Sides: sides(1, 5)}}}
	p, err := Finish(1, []float64{1, 1}, u, nil, []float64{1, 1}, spec)
	if err != nil {
		t.Fatal(err)
	}
	if math.Abs(p.Output.StdDev-1.0005) > 1e-12 || p.Output.Warning == nil || p.Output.Warning.Input != "a" {
		t.Fatalf("%v", p.Output)
	}
	if math.Abs(StdOf(p.Gradient, u, nil)-p.Output.StdDev) > 1e-12 {
		t.Fatal("gradient not scaled consistently", p.Gradient)
	}
	two := Spec{Names: spec.Names, Seams: []Seam{spec.Seams[0], {Name: "b", Sides: sides(1, 1)}}}
	if _, ferr := Finish(1, []float64{1, 1}, u, nil, []float64{1, 1}, two); !errors.Is(ferr, ErrUnavailable) {
		t.Fatal(ferr)
	}
	n := 0
	two.Combine = func(c []int) Side {
		n++
		return Side{Value: 1, Gradient: []float64{float64(c[0]), float64(c[1]) * 10}}
	}
	p, err = Finish(1, []float64{1, 1}, u, nil, []float64{1, 1}, two)
	if err != nil || n != 4 || math.Abs(p.Output.StdDev-math.Hypot(0.1, 2)) > 1e-12 {
		t.Fatalf("%v %v %d", p, err, n)
	}
	flat := []Side{{Value: 1, Gradient: []float64{0, 0}}, {Value: 1, Gradient: []float64{0, 0}}}
	ex := Spec{Names: spec.Names, Seams: []Seam{{Name: "a", Sides: flat}}}
	p, err = Finish(1, []float64{1, 1}, u, nil, []float64{0, 0}, ex)
	if err != nil || p.Output.StdDev != 0 || p.Output.Warning == nil || math.IsNaN(p.Gradient[0]) {
		t.Fatalf("%v %v", p, err)
	}
}

func TestUncertainDiscontinuousOutputs(t *testing.T) {
	jump := Spec{Names: []string{"a"}, Seams: []Seam{{Name: "a", Sides: []Side{
		{Value: 1, Gradient: []float64{1}}, {Value: 2, Gradient: []float64{1}},
	}}}}
	bad := FinishField(1, []float64{1}, []float64{0.1}, nil, []float64{1}, jump)
	good := FinishField(3, []float64{1}, []float64{0.1}, nil, []float64{1}, Spec{Names: []string{"a"}})
	if !math.IsNaN(bad.Output.StdDev) || !errors.Is(bad.Output.Err, ErrUnavailable) || good.Output.Err != nil {
		t.Fatalf("%v %v", bad, good)
	}
	if FirstAvailable([]Result{bad.Output, good.Output}) != nil {
		t.Fatal("one output is available")
	}
	if !errors.Is(FirstAvailable([]Result{bad.Output}), ErrUnavailable) {
		t.Fatal("no available output must error")
	}
	if _, err := Finish(1, []float64{1}, []float64{0.1}, nil, []float64{1}, jump); !errors.Is(err, ErrUnavailable) {
		t.Fatal(err)
	}
}
