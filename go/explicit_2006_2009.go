package fluidfriction

// SonnadGoudar2006 returns 1/s^2 with S = 0.1240 ed re + ln(0.4587 re) and s = 0.8686 ln(0.4587 re / S^(S/(S+1))).
// Stated range: 4e3 <= re <= 1e8, 1e-6 <= ed <= 5e-2 (not enforced).
// Source: fluids (MIT), fluids/friction.py, Sonnad_Goudar_2006; paper read via fluids.
// It returns an InvalidInputError (ErrInvalidInput) for nonfinite inputs, re <= 0
// or ed < 0, and a NoValueError (ErrNoValue) if no positive finite value results.
func SonnadGoudar2006[T Float](re, ed T) (T, error) {
	if err := checkRe(re); err != nil {
		return 0, err
	}
	if err := checkEd(ed); err != nil {
		return 0, err
	}
	scaledRe := fromF64[T](0.4587) * re
	s := T(fromF64[T](0.1240)*ed*re) + ln(scaledRe)
	inverseSqrt := fromF64[T](0.8686) * ln(scaledRe/powf(s, s/(s+fromF64[T](1))))
	return value(fromF64[T](1) / (inverseSqrt * inverseSqrt))
}

// RaoKumar2007 returns 1/s^2 with beta = 1 - 0.55 exp(-0.33 ln(re/6.5)^2) and s = 2 log10((2 ed)^(-1) / (((0.444 + 0.135 re)/re) beta)).
// No validity range is specified. This fit to experimental data needs appropriate
// consideration before use. At ed = 0 it returns NoValueError.
// Source: fluids (MIT), fluids/friction.py, Rao_Kumar_2007; paper read via fluids.
// It returns an InvalidInputError (ErrInvalidInput) for nonfinite inputs, re <= 0
// or ed < 0, and a NoValueError (ErrNoValue) if no positive finite value results.
func RaoKumar2007[T Float](re, ed T) (T, error) {
	if err := checkRe(re); err != nil {
		return 0, err
	}
	if err := checkEd(ed); err != nil {
		return 0, err
	}
	logRe := ln(re / fromF64[T](6.5))
	beta := fromF64[T](1) - T(fromF64[T](0.55)*exp(-fromF64[T](0.33)*logRe*logRe))
	denominator := (fromF64[T](0.444) + T(fromF64[T](0.135)*re)) / re * beta
	inverseSqrt := fromF64[T](2.0) * log10((fromF64[T](1)/(fromF64[T](2.0)*ed))/denominator)
	return value(fromF64[T](1) / (inverseSqrt * inverseSqrt))
}

// Buzzelli2008 returns 1/s^2 with B1 = (0.774 ln(re)-1.41)/(1+1.32 sqrt(ed)), B2 = ed re/3.7 + 2.51 B1, and s = B1 - (B1+2 log10(B2/re))/(1+2.18/B2).
// No validity range is specified.
// Source: fluids (MIT), fluids/friction.py, Buzzelli_2008; paper read via fluids.
// It returns an InvalidInputError (ErrInvalidInput) for nonfinite inputs, re <= 0
// or ed < 0, and a NoValueError (ErrNoValue) if no positive finite value results.
func Buzzelli2008[T Float](re, ed T) (T, error) {
	if err := checkRe(re); err != nil {
		return 0, err
	}
	if err := checkEd(ed); err != nil {
		return 0, err
	}
	b1 := (T(fromF64[T](0.774)*ln(re)) - fromF64[T](1.41)) / (fromF64[T](1) + T(fromF64[T](1.32)*sqrt(ed)))
	b2 := T(ed/fromF64[T](3.7)*re) + T(fromF64[T](2.51)*b1)
	inverseSqrt := b1 - (b1+T(fromF64[T](2.0)*log10(b2/re)))/(fromF64[T](1)+fromF64[T](2.18)/b2)
	return value(fromF64[T](1) / (inverseSqrt * inverseSqrt))
}

// AvciKaragoz2009 returns 6.4 / (ln(re) - ln(1 + 0.01 re ed (1 + 10 sqrt(ed))))^2.4.
// No validity range is specified.
// Source: fluids (MIT), fluids/friction.py, Avci_Karagoz_2009; paper read via fluids.
// It returns an InvalidInputError (ErrInvalidInput) for nonfinite inputs, re <= 0
// or ed < 0, and a NoValueError (ErrNoValue) if no positive finite value results.
func AvciKaragoz2009[T Float](re, ed T) (T, error) {
	if err := checkRe(re); err != nil {
		return 0, err
	}
	if err := checkEd(ed); err != nil {
		return 0, err
	}
	roughness := fromF64[T](1) + T(fromF64[T](0.01)*re*ed*(fromF64[T](1)+T(fromF64[T](10.0)*sqrt(ed))))
	fd := fromF64[T](6.4) / powf(ln(re)-ln(roughness), fromF64[T](2.4))
	return value(fd)
}
