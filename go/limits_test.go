package fluidfriction

import (
	"errors"
	"math"
	"testing"
)

func TestW0KnownValuesF64(t *testing.T) {
	for _, tc := range [][2]float64{
		{0, 0.5671432904097838},
		{1, 1},
		{math.Log(10), 1.745528002740699},
		{math.Log(1e-3), 0.0009990014973385309},
		{1000, 993.0991694723891},
	} {
		if got := w0Exp(tc[0]); math.Abs(got-tc[1]) > 4*0x1p-52*math.Abs(tc[1]) {
			t.Errorf("W0(exp(%g)) = %.17g, want %.17g", tc[0], got, tc[1])
		}
	}
}

func TestW0IdentityHoldsOverAWideRange(t *testing.T) {
	for l := -600.0; l < 1e12; {
		w := w0Exp(l)
		if r := w + math.Log(w) - l; math.IsNaN(r) || math.Abs(r) > 8*0x1p-52*math.Max(math.Abs(l), 1) {
			t.Fatalf("l=%g, w=%g, residual=%g", l, w, r)
		}
		if l < 1 {
			l += 0.37
		} else {
			l *= 1.7
		}
	}
}

func TestW0F32Values(t *testing.T) {
	for _, tc := range [][2]float32{{0, 0.5671433}, {1, 1}} {
		if got := w0Exp(tc[0]); math.Abs(float64(got-tc[1])) > 4*0x1p-23 {
			t.Errorf("W0(exp(%g)) = %g, want %g", tc[0], got, tc[1])
		}
	}
}

func TestColebrookDocstringExampleOfFluids(t *testing.T) {
	fd, err := Colebrook(1e5, 1e-4)
	if err != nil || math.Abs(fd-0.018513866077471648) > 4*0x1p-52*fd {
		t.Fatalf("Colebrook f64 = %.17g, %v", fd, err)
	}
	fd32, err := Colebrook(float32(1e5), 1e-4)
	if err != nil || math.Abs(float64(fd32-0.018513866)) > 16*0x1p-23*float64(fd32) {
		t.Fatalf("Colebrook f32 = %g, %v", fd32, err)
	}
}

func TestColebrookErrors(t *testing.T) {
	for _, tc := range []struct {
		re, ed float64
		name   string
	}{
		{0, 1e-4, "re"},
		{1e5, -1e-4, "ed"},
		{1e5, math.NaN(), "ed"},
		{math.Inf(1), 0, "re"},
		{1e5, math.Inf(1), "ed"},
	} {
		_, err := Colebrook(tc.re, tc.ed)
		var input *InvalidInputError
		if !errors.Is(err, ErrInvalidInput) || !errors.As(err, &input) || input.Name != tc.name {
			t.Errorf("Colebrook(%g, %g): %v, want invalid %s", tc.re, tc.ed, err, tc.name)
		}
	}
	for _, tc := range [][2]float64{{1e5, 4}, {math.MaxFloat64, 30}} {
		if _, err := Colebrook(tc[0], tc[1]); !errors.Is(err, ErrNoValue) {
			t.Errorf("Colebrook(%g, %g): %v, want no value", tc[0], tc[1], err)
		}
	}
	_, err := Colebrook(math.MaxFloat64, 30.0)
	var noValue *NoValueError
	if !errors.As(err, &noValue) || noValue.Reason != "ed * re overflows" {
		t.Fatalf("overflow: %v", err)
	}
}

func TestClamondBlasiusPrandtlVonKarmanExamples(t *testing.T) {
	for _, tc := range []struct {
		name   string
		fn     func() (float64, error)
		lo, hi float64
	}{
		{"Clamond", func() (float64, error) { return Clamond(1e5, 1e-4) }, 0.018, 0.019},
		{"Blasius", func() (float64, error) { return Blasius(1e5) }, 0.017, 0.018},
		{"Prandtl", func() (float64, error) { return PrandtlVonKarmanNikuradse(1e5) }, 0.017, 0.019},
		{"VonKarman", func() (float64, error) { return VonKarman(1e-4) }, 0.011, 0.013},
	} {
		got, err := tc.fn()
		if err != nil || !(got > tc.lo && got < tc.hi) {
			t.Errorf("%s = %g, %v", tc.name, got, err)
		}
	}
	if _, err := VonKarman(0.0); !errors.Is(err, ErrNoValue) {
		t.Errorf("VonKarman(0): %v", err)
	}
	_, err := Blasius(-1.0)
	var input *InvalidInputError
	if !errors.Is(err, ErrInvalidInput) || !errors.As(err, &input) || input.Name != "re" {
		t.Errorf("Blasius(-1): %v", err)
	}
}

func TestW0MathHelpers(t *testing.T) {
	type named32 float32
	if !is32[named32]() || is32[float64]() || epsilon[named32]() != 0x1p-23 || epsilon[float64]() != 0x1p-52 {
		t.Fatal("precision detection")
	}
	if fromF64[float32](0.1) != float32(0.1) || isFinite(math.Inf(1)) || isFinite(math.NaN()) || !isFinite(1.0) {
		t.Fatal("conversion or finite check")
	}
	if fabs(math.Copysign(0, -1)) != 0 || math.Signbit(fabs(math.Copysign(0, -1))) {
		t.Fatal("negative zero abs")
	}
	if sqrt(4.0) != 2 || cbrt(float32(27)) != 3 || ln(1.0) != 0 || ln1p(0.0) != 0 || log10(1000.0) != 3 || exp(0.0) != 1 || powf(float32(2), 10) != 1024 {
		t.Fatal("math helpers")
	}
}
