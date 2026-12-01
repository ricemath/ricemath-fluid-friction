package fluidfriction

import (
	"errors"
	"math"
	"testing"
)

func pressureReplay[T Float](t *testing.T) {
	t.Helper()
	if n := replayPressure(t, OnePhaseDp[T]); n != 129 {
		t.Errorf("OnePhaseDp rows=%d, want 129", n)
	}
	if n := replayDarcyWeisbach(t, DarcyWeisbach[T]); n != 129 {
		t.Errorf("DarcyWeisbach rows=%d, want 129", n)
	}
}

func TestPressureReplayF64(t *testing.T) { pressureReplay[float64](t) }

func TestPressureReplayF32(t *testing.T) { pressureReplay[float32](t) }

func requireInputName(t *testing.T, err error, name string) {
	t.Helper()
	var input *InvalidInputError
	if !errors.Is(err, ErrInvalidInput) || !errors.As(err, &input) || input.Name != name {
		t.Errorf("got %v, want InvalidInput %s", err, name)
	}
}

func pressureBadInputs[T Float](t *testing.T, names []string, nonnegative string, f func([]T) error) {
	t.Helper()
	for i, name := range names {
		for _, bad := range []float64{0, -1, math.NaN(), math.Inf(1), math.Inf(-1)} {
			if name == nonnegative && bad == 0 {
				continue
			}
			args := make([]T, len(names))
			for j := range args {
				args[j] = 1
			}
			args[i] = T(bad)
			requireInputName(t, f(args), name)
		}
	}
	// With multiple invalid inputs, the first parameter in validation order wins.
	requireInputName(t, f(make([]T, len(names))), names[0])
}

func darcyBadInputs[T Float](t *testing.T) {
	t.Helper()
	pressureBadInputs(t, []string{"fd", "l", "d", "rho", "v"}, "v", func(a []T) error {
		_, err := DarcyWeisbach(a[0], a[1], a[2], a[3], a[4])
		return err
	})
	_, err := DarcyWeisbach(T(1), T(1), T(1), T(1), T(0))
	if !errors.Is(err, ErrNoValue) {
		t.Errorf("zero velocity: got %v, want NoValue", err)
	}
}

func onePhaseBadInputs[T Float](t *testing.T) {
	t.Helper()
	pressureBadInputs(t, []string{"m", "rho", "mu", "d", "roughness", "l"}, "roughness", func(a []T) error {
		_, err := OnePhaseDp(a[0], a[1], a[2], a[3], a[4], a[5])
		return err
	})
}

func TestDarcyWeisbachRejectsBadInputsAndZeroVelocity(t *testing.T) {
	darcyBadInputs[float64](t)
	darcyBadInputs[float32](t)
}

func TestOnePhaseDpRejectsBadInputs(t *testing.T) {
	onePhaseBadInputs[float64](t)
	onePhaseBadInputs[float32](t)
}
