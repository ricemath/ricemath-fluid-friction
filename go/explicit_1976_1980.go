package fluidfriction

// Jain1976 returns 4/s^2 with s = 2.28 - 4 log10(ed + (29.843/re)^0.9).
// Stated range: 5e3 <= re <= 1e7, 4e-5 <= ed <= 5e-2.
// Source: fluids (MIT), fluids/friction.py, Jain_1976; paper read via fluids, locator missing.
// It returns an InvalidInputError (ErrInvalidInput) for a nonfinite input, re <= 0
// or ed < 0, and a NoValueError (ErrNoValue) if the result is not positive and
// finite.
func Jain1976[T Float](re, ed T) (T, error) {
	if err := checkRe(re); err != nil {
		return 0, err
	}
	if err := checkEd(ed); err != nil {
		return 0, err
	}
	term := fromF64[T](2.28) - T(fromF64[T](4)*log10(ed+powf(fromF64[T](29.843)/re, fromF64[T](0.9))))
	return value(fromF64[T](4) / (term * term))
}

// SwameeJain1976 returns 4/s^2 with s = -4 log10((6.97/re)^0.9 + ed/3.7).
// Stated range: 5e3 <= re <= 1e8, 1e-6 <= ed <= 5e-2.
// Source: fluids (MIT), fluids/friction.py, Swamee_Jain_1976; paper read via fluids, locator missing.
// It returns an InvalidInputError (ErrInvalidInput) for a nonfinite input, re <= 0
// or ed < 0, and a NoValueError (ErrNoValue) if the result is not positive and
// finite.
func SwameeJain1976[T Float](re, ed T) (T, error) {
	if err := checkRe(re); err != nil {
		return 0, err
	}
	if err := checkEd(ed); err != nil {
		return 0, err
	}
	term := fromF64[T](-4) * log10(powf(fromF64[T](6.97)/re, fromF64[T](0.9))+ed/fromF64[T](3.7))
	return value(fromF64[T](4) / (term * term))
}

// Churchill1977 returns fd = 8 ((8/re)^12 + (A2 + A3)^-1.5)^(1/12),
// A2 = (2.457 ln((7/re)^0.9 + 0.27 ed))^16 and A3 = (37530/re)^16.
// No range of validity is specified.
// Source: fluids (MIT), fluids/friction.py, Churchill_1977; paper read via fluids, locator missing.
// It returns an InvalidInputError (ErrInvalidInput) for a nonfinite input, re <= 0
// or ed < 0, and a NoValueError (ErrNoValue) if the result is not positive and
// finite.
func Churchill1977[T Float](re, ed T) (T, error) {
	if err := checkRe(re); err != nil {
		return 0, err
	}
	if err := checkEd(ed); err != nil {
		return 0, err
	}
	inner := powf(fromF64[T](7)/re, fromF64[T](0.9)) + T(fromF64[T](0.27)*ed)
	a2 := powf(T(fromF64[T](2.457)*ln(inner)), fromF64[T](16))
	a3 := powf(fromF64[T](37530)/re, fromF64[T](16))
	fd := fromF64[T](8) * powf(powf(fromF64[T](8)/re, fromF64[T](12))+powf(a2+a3, fromF64[T](-1.5)), fromF64[T](1.0/12.0))
	return value(fd)
}

// Chen1979 returns 4/s^2 with s = -4 log10(ed/3.7065 - (5.0452/re) log10(A4)),
// A4 = ed^1.1098/2.8257 + (7.149/re)^0.8981.
// Stated range: 4e3 <= re <= 4e8, 1e-7 <= ed <= 5e-2.
// Source: fluids (MIT), fluids/friction.py, Chen_1979; paper read via fluids, locator missing.
// It returns an InvalidInputError (ErrInvalidInput) for a nonfinite input, re <= 0
// or ed < 0, and a NoValueError (ErrNoValue) if the result is not positive and
// finite.
func Chen1979[T Float](re, ed T) (T, error) {
	if err := checkRe(re); err != nil {
		return 0, err
	}
	if err := checkEd(ed); err != nil {
		return 0, err
	}
	a4 := powf(ed, fromF64[T](1.1098))/fromF64[T](2.8257) + powf(fromF64[T](7.149)/re, fromF64[T](0.8981))
	inner := ed/fromF64[T](3.7065) - T(T(fromF64[T](5.0452)/re)*log10(a4))
	term := fromF64[T](-4) * log10(inner)
	return value(fromF64[T](4) / (term * term))
}

// Round1980 returns 4/s^2 with s = -3.6 log10(re/(0.135 re ed + 6.5)).
// Stated range: 4e3 <= re <= 4e8, 0 <= ed <= 5e-2.
// Source: fluids (MIT), fluids/friction.py, Round_1980; paper read via fluids, locator missing.
// It returns an InvalidInputError (ErrInvalidInput) for a nonfinite input, re <= 0
// or ed < 0, and a NoValueError (ErrNoValue) if the result is not positive and
// finite.
func Round1980[T Float](re, ed T) (T, error) {
	if err := checkRe(re); err != nil {
		return 0, err
	}
	if err := checkEd(ed); err != nil {
		return 0, err
	}
	term := fromF64[T](-3.6) * log10(re/(T(T(fromF64[T](0.135)*re)*ed)+fromF64[T](6.5)))
	return value(fromF64[T](4) / (term * term))
}
