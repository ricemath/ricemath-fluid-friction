package fluidfriction

import (
	"errors"
	"math"
	"testing"
)

func replayExplicitB[T Float](t *testing.T) {
	t.Helper()
	for _, tc := range []struct {
		name    string
		f       func(T, T) (T, error)
		noValue int
	}{
		{"jain_1976", Jain1976[T], 0},
		{"swamee_jain_1976", SwameeJain1976[T], 0},
		{"churchill_1977", Churchill1977[T], 0},
		{"chen_1979", Chen1979[T], 0},
		{"round_1980", Round1980[T], 0},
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

func TestExplicit1976To1980ReplayF64(t *testing.T) { replayExplicitB[float64](t) }

func TestExplicit1976To1980ReplayF32(t *testing.T) { replayExplicitB[float32](t) }

func TestExplicit1976To1980Example(t *testing.T) {
	for name, f := range map[string]func(float64, float64) (float64, error){
		"jain_1976":        Jain1976[float64],
		"swamee_jain_1976": SwameeJain1976[float64],
		"churchill_1977":   Churchill1977[float64],
		"chen_1979":        Chen1979[float64],
		"round_1980":       Round1980[float64],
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
