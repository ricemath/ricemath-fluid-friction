package fluidfriction

// Moody returns the Darcy friction factor fd = 0.0055 (1 + (20000 ed + 1e6/re)^(1/3)).
// Stated range: 4000 <= re <= 1e8, 0 <= ed < 0.01.
// Source: fluids (MIT), fluids/friction.py, Moody; paper read via fluids, locator missing.
// It returns an InvalidInputError (ErrInvalidInput) for a nonfinite input, re <= 0
// or ed < 0, and a NoValueError (ErrNoValue) if the result is not positive and
// finite.
func Moody[T Float](re, ed T) (T, error) {
	if err := checkRe(re); err != nil {
		return 0, err
	}
	if err := checkEd(ed); err != nil {
		return 0, err
	}
	fd := fromF64[T](0.0055) * (fromF64[T](1) + cbrt(T(fromF64[T](20000)*ed)+fromF64[T](1e6)/re))
	return value(fd)
}

// Alshul1952 returns the Darcy friction factor fd = 0.11 (68/re + ed)^0.25.
// No range of validity is specified.
// Source: fluids (MIT), fluids/friction.py, Alshul_1952; paper read via fluids, locator missing.
// It returns an InvalidInputError (ErrInvalidInput) for a nonfinite input, re <= 0
// or ed < 0, and a NoValueError (ErrNoValue) if the result is not positive and
// finite.
func Alshul1952[T Float](re, ed T) (T, error) {
	if err := checkRe(re); err != nil {
		return 0, err
	}
	if err := checkEd(ed); err != nil {
		return 0, err
	}
	fd := fromF64[T](0.11) * powf(fromF64[T](68)/re+ed, fromF64[T](0.25))
	return value(fd)
}

// Wood1966 returns fd = 0.094 ed^0.225 + 0.53 ed + 88 ed^0.4 re^(-a), a = 1.62 ed^0.134.
// Stated range: 4000 <= re <= 5e7, 1e-5 <= ed <= 0.04.
// Source: fluids (MIT), fluids/friction.py, Wood_1966; paper read via fluids, locator missing.
// It returns an InvalidInputError (ErrInvalidInput) for a nonfinite input, re <= 0
// or ed < 0, and a NoValueError (ErrNoValue) if the result is not positive and
// finite (including ed = 0).
func Wood1966[T Float](re, ed T) (T, error) {
	if err := checkRe(re); err != nil {
		return 0, err
	}
	if err := checkEd(ed); err != nil {
		return 0, err
	}
	a := fromF64[T](1.62) * powf(ed, fromF64[T](0.134))
	t1 := T(fromF64[T](0.094) * powf(ed, fromF64[T](0.225)))
	t2 := T(fromF64[T](0.53) * ed)
	t3 := T(T(fromF64[T](88)*powf(ed, fromF64[T](0.4))) * powf(re, -a))
	return value(t1 + t2 + t3)
}

// Churchill1973 returns fd = 0.25/L^2, L = log10(ed/3.7 + (7/re)^0.9), so 1/sqrt(fd) = -2 L.
// No range of validity is specified.
// Source: fluids (MIT), fluids/friction.py, Churchill_1973; paper read via fluids, locator missing.
// It returns an InvalidInputError (ErrInvalidInput) for a nonfinite input, re <= 0
// or ed < 0, and a NoValueError (ErrNoValue) if the result is not positive and
// finite.
func Churchill1973[T Float](re, ed T) (T, error) {
	if err := checkRe(re); err != nil {
		return 0, err
	}
	if err := checkEd(ed); err != nil {
		return 0, err
	}
	log := log10(ed/fromF64[T](3.7) + powf(fromF64[T](7)/re, fromF64[T](0.9)))
	return value(fromF64[T](0.25) / (log * log))
}

// Eck1973 returns fd = 0.25/L^2, L = log10(ed/3.715 + 15/re), so 1/sqrt(fd) = -2 L.
// No range of validity is specified.
// Source: fluids (MIT), fluids/friction.py, Eck_1973; paper read via fluids, locator missing.
// It returns an InvalidInputError (ErrInvalidInput) for a nonfinite input, re <= 0
// or ed < 0, and a NoValueError (ErrNoValue) if the result is not positive and
// finite.
func Eck1973[T Float](re, ed T) (T, error) {
	if err := checkRe(re); err != nil {
		return 0, err
	}
	if err := checkEd(ed); err != nil {
		return 0, err
	}
	log := log10(ed/fromF64[T](3.715) + fromF64[T](15)/re)
	return value(fromF64[T](0.25) / (log * log))
}
