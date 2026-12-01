package fluidfriction

import (
	"errors"
	"math"
	"testing"
)

func replayExplicit1984To2002[T Float](t *testing.T) {
	t.Helper()
	for _, tc := range []struct {
		name    string
		f       func(T, T) (T, error)
		noValue int
	}{
		{"serghides_1", Serghides1[T], 0},
		{"serghides_2", Serghides2[T], 0},
		{"tsal_1989", Tsal1989[T], 0},
		{"manadilli_1997", Manadilli1997[T], 0},
		{"romeo_2002", Romeo2002[T], 0},
	} {
		t.Run(tc.name, func(t *testing.T) {
			r := replay(t, tc.name, tc.f)
			if r.rows != 140 {
				t.Errorf("rows=%d, want 140", r.rows)
			}
			if r.noValue != tc.noValue {
				t.Errorf("no-value=%d, want %d", r.noValue, tc.noValue)
			}
			t.Logf("largest route O error: %g eps", r.maxOErr)
		})
	}
}

func TestExplicit1984To2002ReplayF64(t *testing.T) { replayExplicit1984To2002[float64](t) }

func TestExplicit1984To2002ReplayF32(t *testing.T) { replayExplicit1984To2002[float32](t) }

func TestExplicit1984To2002Example(t *testing.T) {
	for _, tc := range []struct {
		name string
		f    func(float64, float64) (float64, error)
	}{
		{"serghides_1", Serghides1[float64]},
		{"serghides_2", Serghides2[float64]},
		{"tsal_1989", Tsal1989[float64]},
		{"manadilli_1997", Manadilli1997[float64]},
		{"romeo_2002", Romeo2002[float64]},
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
