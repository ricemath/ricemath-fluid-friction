package fluidfriction

import (
	"errors"
	"math"
	"testing"
)

func replayExplicit2010To2011[T Float](t *testing.T) {
	t.Helper()
	for _, tc := range []struct {
		name    string
		f       func(T, T) (T, error)
		noValue int
	}{
		{"papaevangelo_2010", Papaevangelo2010[T], 0},
		{"brkic_2011_1", Brkic2011One[T], 0},
		{"brkic_2011_2", Brkic2011Two[T], 0},
		{"fang_2011", Fang2011[T], 0},
	} {
		t.Run(tc.name, func(t *testing.T) {
			r := replay(t, tc.name, tc.f)
			if r.rows != 140 {
				t.Errorf("rows=%d, want 140", r.rows)
			}
			if r.noValue != tc.noValue {
				t.Errorf("no-value=%d, want %d", r.noValue, tc.noValue)
			}
			t.Logf("largest route O error: %g eps * |o|", r.maxOErr)
		})
	}
}

func TestExplicit2010To2011ReplayF64(t *testing.T) { replayExplicit2010To2011[float64](t) }

func TestExplicit2010To2011ReplayF32(t *testing.T) { replayExplicit2010To2011[float32](t) }

func TestExplicit2010To2011Example(t *testing.T) {
	for _, tc := range []struct {
		name string
		f    func(float64, float64) (float64, error)
	}{
		{"papaevangelo_2010", Papaevangelo2010[float64]},
		{"brkic_2011_1", Brkic2011One[float64]},
		{"brkic_2011_2", Brkic2011Two[float64]},
		{"fang_2011", Fang2011[float64]},
	} {
		v, err := tc.f(1e5, 1e-4)
		if err != nil || !(v > 0 && v < 0.1) || math.IsInf(v, 0) {
			t.Errorf("%s(1e5, 1e-4) = %v, %v", tc.name, v, err)
		}
		_, err = tc.f(0, 1e-4)
		var input *InvalidInputError
		if !errors.Is(err, ErrInvalidInput) || !errors.As(err, &input) || input.Name != "re" {
			t.Errorf("%s: re=0 gives %v", tc.name, err)
		}
		_, err = tc.f(1e5, -1e-3)
		if !errors.Is(err, ErrInvalidInput) || !errors.As(err, &input) || input.Name != "ed" {
			t.Errorf("%s: ed=-1e-3 gives %v", tc.name, err)
		}
	}
}

func TestBrkic2011OneTinyRe(t *testing.T) {
	if _, err := Brkic2011One(math.SmallestNonzeroFloat64*0+2.225073858507201e-308, 0.000237); err == nil {
		t.Fatal("f64: want NoValue at the largest subnormal re")
	}
	if _, err := Brkic2011One(float32(1.1754942106924411e-38), float32(0.000237)); err == nil {
		t.Fatal("f32: want NoValue at the largest subnormal re")
	}
}
