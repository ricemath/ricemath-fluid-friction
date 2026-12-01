package fluidfriction

import "math"

const (
	lnCOver251    = -0.779397488455682  // ln(ln(10)/2/2.51).
	ln10Over18574 = 0.12396818633541756 // ln(10)/18.574.
	cSquared      = 1.3254745276195996  // (ln(10)/2)^2.
)

// Colebrook returns the Darcy friction factor solving the Colebrook equation:
// 1/sqrt(fd) = -2 log10(ed/3.7 + 2.51/(re sqrt(fd))).
// Source: Colebrook (1939), via fluids (MIT), fluids/friction.py, Colebrook.
// The Lambert W solution uses its log argument to avoid exponential overflow.
// Inputs require finite re > 0 and ed >= 0. It returns ErrNoValue when the
// equation has no solution (ed >= 3.7), the scaled ed * re overflows, or the
// computed factor is not positive and finite, including tiny re.
func Colebrook[T Float](re, ed T) (T, error) {
	if err := checkRe(re); err != nil {
		return 0, err
	}
	if err := checkEd(ed); err != nil {
		return 0, err
	}
	lnX := ln(re) + fromF64[T](lnCOver251)
	a := fromF64[T](ln10Over18574) * ed * re
	if !isFinite(a) {
		return 0, &NoValueError{Reason: "ed * re overflows"}
	}
	w := w0Exp(lnX + a)
	var den T
	if a < fromF64[T](0.5)*w {
		den = a - w
	} else {
		den = ln(w) - lnX
	}
	if den >= 0 || math.IsNaN(float64(den)) {
		return 0, &NoValueError{Reason: "the Colebrook equation has no solution (ed >= 3.7)"}
	}
	return value(fromF64[T](cSquared) / (den * den))
}
