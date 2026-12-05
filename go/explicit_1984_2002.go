package fluidfriction

// Serghides1 returns [A - (B-A)^2/(C-2B+A)]^-2, where A = -2 log10(ed/3.7 + 12/re), B = -2 log10(ed/3.7 + 2.51 A/re), and C = -2 log10(ed/3.7 + 2.51 B/re).
// No validity range is specified.
// Source: fluids/friction.py, Serghides_1; Serghides (1984), paper read via fluids.
// It returns an InvalidInputError (ErrInvalidInput) for a nonfinite input, re <= 0
// or ed < 0, and a NoValueError (ErrNoValue) when the formula gives no positive finite value.
func Serghides1[T Float](re, ed T) (T, error) {
	if err := checkRe(re); err != nil {
		return 0, err
	}
	if err := checkEd(ed); err != nil {
		return 0, err
	}
	two := fromF64[T](2.0)
	roughness := ed / fromF64[T](3.7)
	a := -two * log10(roughness+fromF64[T](12.0)/re)
	b := -two * log10(roughness+T(T(fromF64[T](2.51)*a)/re))
	c := -two * log10(roughness+T(T(fromF64[T](2.51)*b)/re))
	difference := b - a
	inverseSqrt := a - T(difference*difference)/(c-T(two*b)+a)
	return value(fromF64[T](1) / (inverseSqrt * inverseSqrt))
}

// Serghides2 returns [4.781 - (A-4.781)^2/(B-2A+4.781)]^-2, where A = -2 log10(ed/3.7 + 12/re) and B = -2 log10(ed/3.7 + 2.51 A/re).
// No validity range is specified.
// Source: fluids/friction.py, Serghides_2; Serghides (1984), paper read via fluids.
// It returns an InvalidInputError (ErrInvalidInput) for a nonfinite input, re <= 0
// or ed < 0, and a NoValueError (ErrNoValue) when the formula gives no positive finite value.
func Serghides2[T Float](re, ed T) (T, error) {
	if err := checkRe(re); err != nil {
		return 0, err
	}
	if err := checkEd(ed); err != nil {
		return 0, err
	}
	two := fromF64[T](2.0)
	roughness := ed / fromF64[T](3.7)
	a := -two * log10(roughness+fromF64[T](12.0)/re)
	b := -two * log10(roughness+T(T(fromF64[T](2.51)*a)/re))
	initial := fromF64[T](4.781)
	difference := a - initial
	inverseSqrt := initial - T(difference*difference)/(b-T(two*a)+initial)
	return value(fromF64[T](1) / (inverseSqrt * inverseSqrt))
}

// Tsal1989 returns A when A >= 0.018, otherwise 0.0028 + 0.85 A, with A = 0.11 (68/re + ed)^0.25.
// Stated range: 4e3 <= re <= 1e8, 0 <= ed <= 0.05 (not enforced).
// Source: fluids/friction.py, Tsal_1989; Tsal (1989), paper read via fluids.
// It returns an InvalidInputError (ErrInvalidInput) for a nonfinite input, re <= 0
// or ed < 0, and a NoValueError (ErrNoValue) when the formula gives no positive finite value.
func Tsal1989[T Float](re, ed T) (T, error) {
	if err := checkRe(re); err != nil {
		return 0, err
	}
	if err := checkEd(ed); err != nil {
		return 0, err
	}
	a := fromF64[T](0.11) * powf(fromF64[T](68.0)/re+ed, fromF64[T](0.25))
	var fd T
	if a >= fromF64[T](0.018) {
		fd = a
	} else {
		fd = fromF64[T](0.0028) + T(fromF64[T](0.85)*a)
	}
	return value(fd)
}

// Manadilli1997 returns 1/s^2 with s = -2 log10(ed/3.7 + 95/re^0.983 - 96.82/re).
// Stated range: 5.245e3 <= re <= 1e8, 0 <= ed <= 0.05 (not enforced).
// Source: fluids/friction.py, Manadilli_1997; Manadilli (1997), paper read via fluids.
// It returns an InvalidInputError (ErrInvalidInput) for a nonfinite input, re <= 0
// or ed < 0, and a NoValueError (ErrNoValue) when the formula gives no positive finite value.
func Manadilli1997[T Float](re, ed T) (T, error) {
	if err := checkRe(re); err != nil {
		return 0, err
	}
	if err := checkEd(ed); err != nil {
		return 0, err
	}
	argument := ed/fromF64[T](3.7) + fromF64[T](95.0)/powf(re, fromF64[T](0.983)) - fromF64[T](96.82)/re
	inverseSqrt := -fromF64[T](2.0) * log10(argument)
	return value(fromF64[T](1) / (inverseSqrt * inverseSqrt))
}

// Romeo2002 returns 1/s^2 with I = (ed/7.7918)^0.9924 + (5.3326/(208.815+re))^0.9345, M = ed/3.827 - (4.567/re) log10(I), and s = -2 log10(ed/3.7065 - (5.0272/re) log10(M)).
// Stated range: 3e3 <= re <= 1.5e8, 0 <= ed <= 0.05 (not enforced).
// Source: fluids/friction.py, Romeo_2002; Romeo, Royo and Monzon (2002), paper read via fluids.
// It returns an InvalidInputError (ErrInvalidInput) for a nonfinite input, re <= 0
// or ed < 0, and a NoValueError (ErrNoValue) when the formula gives no positive finite value.
func Romeo2002[T Float](re, ed T) (T, error) {
	if err := checkRe(re); err != nil {
		return 0, err
	}
	if err := checkEd(ed); err != nil {
		return 0, err
	}
	inner := powf(ed/fromF64[T](7.7918), fromF64[T](0.9924)) + powf(fromF64[T](5.3326)/(fromF64[T](208.815)+re), fromF64[T](0.9345))
	middle := ed/fromF64[T](3.827) - T(T(fromF64[T](4.567)/re)*log10(inner))
	outer := ed/fromF64[T](3.7065) - T(T(fromF64[T](5.0272)/re)*log10(middle))
	inverseSqrt := -fromF64[T](2.0) * log10(outer)
	return value(fromF64[T](1) / (inverseSqrt * inverseSqrt))
}
