package fluidfriction

import (
	"errors"
	"math"
	"testing"
)

// Given pressure fixtures, when the full pipe is evaluated, then its pressure matches the oracle.
func TestPipePressureDropReplay(t *testing.T) {
	pipePressureReplay[float64](t)
	pipePressureReplay[float32](t)
}

func pipePressureReplay[T Float](t *testing.T) {
	t.Helper()
	for _, row := range readPressure[T](t) {
		if row.roughness >= row.d {
			continue
		} // The full pipe requires roughness below diameter.
		q := T(row.m) / T(row.rho)
		r, err := PipePressureDrop(q, T(row.rho), T(row.mu), T(row.d), T(row.roughness), T(row.l), T(1))
		if failures := checkDP("pipe_pressure_drop", r.PressureDrop, err, &row); len(failures) != 0 {
			t.Fatal(failures)
		}
		if err == nil {
			fd, e := FrictionFactor(r.Reynolds, r.RelativeRoughness)
			dp, dpErr := DarcyWeisbach(fd, T(row.l), T(row.d), T(row.rho), r.Velocity)
			if dpErr != nil || dp != r.PressureDrop || e != nil || fd != r.FrictionFactor || r.HeadLoss != r.PressureDrop/T(row.rho) ||
				r.PressureGradient != r.PressureDrop/T(row.l) || r.PumpingPower != r.PressureDrop*q {
				t.Fatal("inconsistent pipe result")
			}
		}
	}
}

// Given both precisions and invalid inputs, when called, then regime and input errors agree.
func TestPipePressureDropDomains(t *testing.T) {
	r, err := PipePressureDrop(float32(1e-6), 1000, 1, 0.01, 0, 1, 1)
	if err != nil || !r.Laminar {
		t.Fatalf("%+v %v", r, err)
	}
	a := []float64{0.005, 1000, 0.001, 0.1, 0, 10, 1}
	names := []string{"volume_flow", "density", "viscosity", "diameter", "roughness", "length", "gravity"}
	for i, name := range names {
		for _, bad := range []float64{-1, math.NaN(), math.Inf(1), 0} {
			if i == 4 && bad == 0 {
				continue
			}
			b := append([]float64(nil), a...)
			b[i] = bad
			_, e := PipePressureDrop(b[0], b[1], b[2], b[3], b[4], b[5], b[6])
			requireInputName(t, e, name)
		}
	}
	_, err = PipePressureDrop(1.0, 1, 1, 1, 1, -1, 1)
	requireInputName(t, err, "roughness")
	_, err = PipePressureDrop(math.SmallestNonzeroFloat64, 1, 1, 1, 0, 1, 1)
	if !errors.Is(err, ErrNoValue) {
		t.Fatalf("underflow: %v", err)
	}
}
