package fluidfriction

import (
	"errors"
	"math"
	"testing"
)

func replayExplicit2006To2009[T Float](t *testing.T) {
	t.Helper()
	for _, tc := range []struct {
		name    string
		f       func(T, T) (T, error)
		noValue int
	}{
		{"sonnad_goudar_2006", SonnadGoudar2006[T], 0},
		{"rao_kumar_2007", RaoKumar2007[T], 14},
		{"buzzelli_2008", Buzzelli2008[T], 0},
		{"avci_karagoz_2009", AvciKaragoz2009[T], 0},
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

func TestExplicit2006To2009ReplayF64(t *testing.T) { replayExplicit2006To2009[float64](t) }

func TestExplicit2006To2009ReplayF32(t *testing.T) { replayExplicit2006To2009[float32](t) }

func TestExplicit2006To2009Example(t *testing.T) {
	for _, tc := range []struct {
		name string
		f    func(float64, float64) (float64, error)
	}{
		{"sonnad_goudar_2006", SonnadGoudar2006[float64]},
		{"rao_kumar_2007", RaoKumar2007[float64]},
		{"buzzelli_2008", Buzzelli2008[float64]},
		{"avci_karagoz_2009", AvciKaragoz2009[float64]},
	} {
		v, err := tc.f(1e5, 1e-4)
		if err != nil || !(v > 0) || math.IsInf(v, 0) {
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
