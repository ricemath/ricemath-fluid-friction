package fluidfriction

import (
	"errors"
	"math"
	"testing"
)

func replayExplicit1980To1983[T Float](t *testing.T) {
	t.Helper()
	for _, tc := range []struct {
		name    string
		f       func(T, T) (T, error)
		noValue int
	}{
		{"shacham_1980", Shacham1980[T], 0},
		{"barr_1981", Barr1981[T], 0},
		{"zigrang_sylvester_1", ZigrangSylvester1[T], 0},
		{"zigrang_sylvester_2", ZigrangSylvester2[T], 0},
		{"haaland", Haaland[T], 0},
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

func TestExplicit1980To1983ReplayF64(t *testing.T) { replayExplicit1980To1983[float64](t) }

func TestExplicit1980To1983ReplayF32(t *testing.T) { replayExplicit1980To1983[float32](t) }

func TestExplicit1980To1983Example(t *testing.T) {
	for _, tc := range []struct {
		name string
		f    func(float64, float64) (float64, error)
	}{
		{"shacham_1980", Shacham1980[float64]},
		{"barr_1981", Barr1981[float64]},
		{"zigrang_sylvester_1", ZigrangSylvester1[float64]},
		{"zigrang_sylvester_2", ZigrangSylvester2[float64]},
		{"haaland", Haaland[float64]},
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
