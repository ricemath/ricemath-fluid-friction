package fluidfriction

// Papaevangelo2010 returns (0.2479 - 0.0000947 q^4)/a^2 with q = 7 - log10(re) and a = log10(ed/3.615 + 7.366/re^0.9142).
// Stated range: 1e4 <= re <= 1e7, 1e-5 <= ed <= 1e-3 (not enforced).
// Source: fluids (MIT), fluids/friction.py, Papaevangelo_2010; paper read via fluids (locator: missing).
// It returns an InvalidInputError (ErrInvalidInput) for nonfinite inputs, re <= 0
// or ed < 0, and a NoValueError (ErrNoValue) if no positive finite value results.
func Papaevangelo2010[T Float](re, ed T) (T, error) {
	if err := checkRe(re); err != nil {
		return 0, err
	}
	if err := checkEd(ed); err != nil {
		return 0, err
	}
	q := fromF64[T](7.0) - log10(re)
	q2 := q * q
	a := log10(ed/fromF64[T](3.615) + fromF64[T](7.366)/powf(re, fromF64[T](0.9142)))
	fd := (fromF64[T](0.2479) - T(fromF64[T](0.0000947)*q2*q2)) / (a * a)
	return value(fd)
}

// Shared term: beta = ln(re / (1.816 ln(1.1 re / ln(1 + 1.1 re)))).
func brkicBeta[T Float](re T) T {
	scaledRe := fromF64[T](1.1) * re
	return ln(re / (fromF64[T](1.816) * ln(scaledRe/ln1p(scaledRe))))
}

// Brkic2011One returns [-2 log10(10^(-0.4343 beta) + ed/3.71)]^-2 with beta = ln(re / (1.816 ln(1.1 re / ln(1 + 1.1 re)))).
// No validity range is specified.
// Source: fluids (MIT), fluids/friction.py, Brkic_2011_1; paper read via fluids (locator: missing).
// It returns an InvalidInputError (ErrInvalidInput) for nonfinite inputs, re <= 0
// or ed < 0, and a NoValueError (ErrNoValue) if no positive finite value results,
// also when re is so small that beta is lost in rounding (the largest subnormal re).
func Brkic2011One[T Float](re, ed T) (T, error) {
	if err := checkRe(re); err != nil {
		return 0, err
	}
	if err := checkEd(ed); err != nil {
		return 0, err
	}
	beta := brkicBeta(re)
	// At a tiny re the inner logarithm rounds to zero and beta is lost: no value, not a wrong one.
	if !isFinite(beta) {
		var zero T
		return zero, &NoValueError{Reason: "the formula gives no positive finite value for these inputs"}
	}
	// The specified decimal coefficient is not the exact constant log10(e).
	coefficient := fromF64[T](4343.0 / 10000.0)
	a := -fromF64[T](2.0) * log10(powf(fromF64[T](10.0), -coefficient*beta)+ed/fromF64[T](3.71))
	return value(fromF64[T](1) / (a * a))
}

// Brkic2011Two returns [-2 log10(2.18 beta/re + ed/3.71)]^-2 with beta = ln(re / (1.816 ln(1.1 re / ln(1 + 1.1 re)))).
// No validity range is specified.
// Source: fluids (MIT), fluids/friction.py, Brkic_2011_2; paper read via fluids (locator: missing).
// It returns an InvalidInputError (ErrInvalidInput) for nonfinite inputs, re <= 0
// or ed < 0, and a NoValueError (ErrNoValue) if no positive finite value results.
func Brkic2011Two[T Float](re, ed T) (T, error) {
	if err := checkRe(re); err != nil {
		return 0, err
	}
	if err := checkEd(ed); err != nil {
		return 0, err
	}
	beta := brkicBeta(re)
	a := -fromF64[T](2.0) * log10(T(T(fromF64[T](2.18)*beta)/re)+ed/fromF64[T](3.71))
	return value(fromF64[T](1) / (a * a))
}

// Fang2011 returns 1.613/ln(a)^2 with a = 0.234 ed^1.1007 - 60.525/re^1.1105 + 56.291/re^1.0712.
// Stated range: 3e3 <= re <= 1e8, 0 <= ed <= 5e-2 (not enforced).
// Source: fluids (MIT), fluids/friction.py, Fang_2011; paper read via fluids (locator: missing).
// It returns an InvalidInputError (ErrInvalidInput) for nonfinite inputs, re <= 0
// or ed < 0, and a NoValueError (ErrNoValue) if no positive finite value results.
func Fang2011[T Float](re, ed T) (T, error) {
	if err := checkRe(re); err != nil {
		return 0, err
	}
	if err := checkEd(ed); err != nil {
		return 0, err
	}
	a := ln(T(fromF64[T](0.234)*powf(ed, fromF64[T](1.1007))) - fromF64[T](60.525)/powf(re, fromF64[T](1.1105)) + fromF64[T](56.291)/powf(re, fromF64[T](1.0712)))
	return value(fromF64[T](1.613) / (a * a))
}
