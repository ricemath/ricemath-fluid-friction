package fluidfriction

import "math"

// Clamond returns the Darcy friction factor from Clamond (2009): two
// corrections solve 1/sqrt(fd) = -2 log10(ed/3.7 + 2.51/(re sqrt(fd))),
// giving fd = (ln(10)/2)^2/F^2. This is a turbulent-flow formula.
// Source: fluids (MIT), fluids/friction.py, Clamond with fast=False.
// Paper read via fluids; locator missing. Inputs require finite re > 0 and
// ed >= 0; the result must be positive and finite.
func Clamond[T Float](re, ed T) (T, error) {
	if err := checkRe(re); err != nil {
		return 0, err
	}
	if err := checkEd(ed); err != nil {
		return 0, err
	}
	one, half := fromF64[T](1), fromF64[T](0.5)
	third, fifth := one/fromF64[T](3), fromF64[T](0.2)
	x1 := ed * re * fromF64[T](0.12396818633541755)
	x2 := ln(re) - fromF64[T](0.7793974884556819)
	f := x2 - fifth
	sum := x1 + f
	shifted := one + sum
	e := (ln(sum) - fifth) / shifted
	f -= (shifted + T(half*e)) * e * sum / (shifted + T(e*(one+T(third*e))))
	sum = x1 + f
	shifted = one + sum
	e = (ln(sum) + f - x2) / shifted
	b := shifted + T(e*(one+T(third*e)))
	inverse := b / (T(b*f) - T((shifted+T(half*e))*e*sum))
	return value(fromF64[T](cSquared) * (inverse * inverse))
}

// Blasius returns fd = 0.3164/re^0.25, developed for 3000 < re < 200000.
// Source: fluids (MIT), fluids/friction.py, Blasius; Blasius (1913) and
// Hager (2003), papers read via fluids; locators missing.
// re must be finite and positive; the result must be positive and finite.
func Blasius[T Float](re T) (T, error) {
	if err := checkRe(re); err != nil {
		return 0, err
	}
	return value(fromF64[T](0.3164) / sqrt(sqrt(re)))
}

// PrandtlVonKarmanNikuradse returns the smooth-pipe Darcy friction factor:
// fd = c^2/W0(c re/2.51)^2, c = ln(10)/2. The spec states no numerical range.
// Source: fluids (MIT), fluids/friction.py, Prandtl_von_Karman_Nikuradse;
// Rennels and Hudson (2012), McGovern (2011), read via fluids; locators missing.
// re must be finite and positive; the result must be positive and finite.
func PrandtlVonKarmanNikuradse[T Float](re T) (T, error) {
	if err := checkRe(re); err != nil {
		return 0, err
	}
	c := fromF64[T](math.Ln10 / 2)
	w := w0Exp(ln(re) + ln(c/fromF64[T](2.51)))
	return value((c * c) / (w * w))
}

// VonKarman returns the rough-pipe limit fd = 1/(-2 log10(ed/3.7))^2,
// at infinite Reynolds number. The spec states no numerical range.
// Source: fluids (MIT), fluids/friction.py, von_Karman; Rennels and Hudson
// (2012), McGovern (2011), read via fluids; locators missing.
// ed must be finite and nonnegative. It returns ErrNoValue when the result
// is not positive and finite, including ed = 0.
func VonKarman[T Float](ed T) (T, error) {
	if err := checkEd(ed); err != nil {
		return 0, err
	}
	den := fromF64[T](-2) * log10(ed/fromF64[T](3.7))
	return value(fromF64[T](1) / (den * den))
}
