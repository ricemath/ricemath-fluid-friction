package fluidfriction

// Shacham1980 returns 4/t^2 with a = ed/3.7 and t = -4 log10(a - (5.02/re) log10(a + 14.5/re)).
// Stated range: 4e3 <= re <= 4e8.
// Source: fluids (MIT), fluids/friction.py, Shacham_1980, as recorded in spec/shacham_1980.yaml.
// Shacham's paper: read via fluids.
// It returns an InvalidInputError (ErrInvalidInput) for a nonfinite input, re <= 0
// or ed < 0, and a NoValueError (ErrNoValue) when the formula gives no positive finite value.
func Shacham1980[T Float](re, ed T) (T, error) {
	if err := checkRe(re); err != nil {
		return 0, err
	}
	if err := checkEd(ed); err != nil {
		return 0, err
	}
	a := ed / fromF64[T](3.7)
	inner := a + fromF64[T](14.5)/re
	term := -fromF64[T](4.0) * log10(a-T(T(fromF64[T](5.02)/re)*log10(inner)))
	return value(fromF64[T](4.0) / (term * term))
}

// Barr1981 returns 1/(-2 log10(a))^2 with
// a = ed/3.7 + 4.518 log10(re/7)/(re (1 + re^0.52/29 ed^0.7)).
// No validity range is specified.
// Source: fluids (MIT), fluids/friction.py, Barr_1981, as recorded in spec/barr_1981.yaml.
// Barr's paper: read via fluids.
// It returns an InvalidInputError (ErrInvalidInput) for a nonfinite input, re <= 0
// or ed < 0, and a NoValueError (ErrNoValue) when the formula gives no positive finite value.
func Barr1981[T Float](re, ed T) (T, error) {
	if err := checkRe(re); err != nil {
		return 0, err
	}
	if err := checkEd(ed); err != nil {
		return 0, err
	}
	correction := fromF64[T](1) + T(T(powf(re, fromF64[T](0.52))/fromF64[T](29.0))*powf(ed, fromF64[T](0.7)))
	a := ed/fromF64[T](3.7) + T(fromF64[T](4.518)*log10(re/fromF64[T](7.0)))/(re*correction)
	term := -fromF64[T](2.0) * log10(a)
	return value(fromF64[T](1) / (term * term))
}

// ZigrangSylvester1 returns 4/t^2 with a = ed/3.7, A5 = a + 13/re, and t = -4 log10(a - (5.02/re) log10(A5)).
// Stated range: 4e3 <= re <= 1e8, 4e-5 <= ed <= 5e-2.
// Source: fluids (MIT), fluids/friction.py, Zigrang_Sylvester_1, as recorded in spec/zigrang_sylvester_1.yaml.
// A5 is defined in spec/zigrang_sylvester_2.yaml. Zigrang and Sylvester's paper: read via fluids.
// It returns an InvalidInputError (ErrInvalidInput) for a nonfinite input, re <= 0
// or ed < 0, and a NoValueError (ErrNoValue) when the formula gives no positive finite value.
func ZigrangSylvester1[T Float](re, ed T) (T, error) {
	if err := checkRe(re); err != nil {
		return 0, err
	}
	if err := checkEd(ed); err != nil {
		return 0, err
	}
	a := ed / fromF64[T](3.7)
	a5 := a + fromF64[T](13.0)/re
	term := -fromF64[T](4.0) * log10(a-T(T(fromF64[T](5.02)/re)*log10(a5)))
	return value(fromF64[T](4.0) / (term * term))
}

// ZigrangSylvester2 returns 4/t^2 with a = ed/3.7, A5 = a + 13/re, A6 = a - (5.02/re) log10(A5), and t = -4 log10(a - (5.02/re) log10(A6)).
// Stated range: 4e3 <= re <= 1e8, 4e-5 <= ed <= 5e-2.
// Source: fluids (MIT), fluids/friction.py, Zigrang_Sylvester_2, as recorded in spec/zigrang_sylvester_2.yaml.
// Zigrang and Sylvester's paper: read via fluids.
// It returns an InvalidInputError (ErrInvalidInput) for a nonfinite input, re <= 0
// or ed < 0, and a NoValueError (ErrNoValue) when the formula gives no positive finite value.
func ZigrangSylvester2[T Float](re, ed T) (T, error) {
	if err := checkRe(re); err != nil {
		return 0, err
	}
	if err := checkEd(ed); err != nil {
		return 0, err
	}
	a := ed / fromF64[T](3.7)
	b := fromF64[T](5.02) / re
	a5 := a + fromF64[T](13.0)/re
	a6 := a - T(b*log10(a5))
	term := -fromF64[T](4.0) * log10(a-T(b*log10(a6)))
	return value(fromF64[T](4.0) / (term * term))
}

// Haaland returns 4/(-3.6 log10(a))^2 with a = (ed/3.7)^1.11 + 6.9/re, the fluids form of 1/(-1.8 log10(a))^2.
// Stated range: 4e3 <= re <= 1e8, 1e-6 <= ed <= 5e-2.
// Source: fluids (MIT), fluids/friction.py, Haaland, as recorded in spec/haaland.yaml.
// Haaland's paper: read via fluids.
// It returns an InvalidInputError (ErrInvalidInput) for a nonfinite input, re <= 0
// or ed < 0, and a NoValueError (ErrNoValue) when the formula gives no positive finite value.
func Haaland[T Float](re, ed T) (T, error) {
	if err := checkRe(re); err != nil {
		return 0, err
	}
	if err := checkEd(ed); err != nil {
		return 0, err
	}
	a := powf(ed/fromF64[T](3.7), fromF64[T](1.11)) + fromF64[T](6.9)/re
	term := -fromF64[T](3.6) * log10(a)
	return value(fromF64[T](4.0) / (term * term))
}
