package fluidfriction

import (
	"errors"
	"math"
	"testing"
)

func replayExplicitA[T Float](t *testing.T) {
	t.Helper()
	for _, tc := range []struct {
		name    string
		f       func(T, T) (T, error)
		noValue int
	}{
		{"moody", Moody[T], 0},
		{"alshul_1952", Alshul1952[T], 0},
		{"wood_1966", Wood1966[T], 14},
		{"churchill_1973", Churchill1973[T], 0},
		{"eck_1973", Eck1973[T], 0},
	} {
		t.Run(tc.name, func(t *testing.T) {
			r := replay(t, tc.name, tc.f)
			if r.rows != 140 {
				t.Errorf("rows=%d, want 140", r.rows)
			}
			if tc.noValue != 0 && r.noValue != tc.noValue {
				t.Errorf("no-value=%d, want %d", r.noValue, tc.noValue)
			}
			t.Logf("largest route O error: %g eps", r.maxOErr)
		})
	}
}

func TestExplicit1947To1973ReplayF64(t *testing.T) { replayExplicitA[float64](t) }

func TestExplicit1947To1973ReplayF32(t *testing.T) { replayExplicitA[float32](t) }

func TestExplicit1947To1973Example(t *testing.T) {
	for name, f := range map[string]func(float64, float64) (float64, error){
		"moody":          Moody[float64],
		"alshul_1952":    Alshul1952[float64],
		"wood_1966":      Wood1966[float64],
		"churchill_1973": Churchill1973[float64],
		"eck_1973":       Eck1973[float64],
	} {
		v, err := f(1e5, 1e-4)
		if err != nil || !(v > 0) || math.IsInf(v, 0) {
			t.Errorf("%s(1e5, 1e-4) = %v, %v", name, v, err)
		}
		if _, err := f(0, 1e-4); !errors.Is(err, ErrInvalidInput) {
			t.Errorf("%s: re=0 gives %v", name, err)
		}
		if _, err := f(1e5, -1e-3); !errors.Is(err, ErrInvalidInput) {
			t.Errorf("%s: ed=-1e-3 gives %v", name, err)
		}
	}
}
