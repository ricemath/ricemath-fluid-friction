package fluidfriction

// w0Exp returns W0(exp(l)), the positive w with w + ln(w) = l.
// It uses the Winitzki start for l <= 1, an asymptotic start otherwise,
// and at most eight Fritsch, Shafer and Crowley (1973) corrections.
// Very negative arguments can underflow; callers validate their results.
func w0Exp[T Float](l T) T {
	one, two := fromF64[T](1), fromF64[T](2)
	var w T
	if l <= one {
		ly := ln1p(exp(l))
		w = T(ly * (one - ln1p(ly)/(two+ly)))
	} else {
		ll := ln(l)
		w = l - ll + ll/l
	}
	twoThirds := fromF64[T](2.0 / 3.0)
	for range 8 {
		if w <= 0 || !isFinite(w) {
			break
		}
		z := l - w - ln(w)
		q := T(two*(one+w)) * (one + w + T(twoThirds*z))
		next := w * (one + T(z/(one+w)*(q-z)/(q-T(two*z))))
		done := fabs(next-w) <= epsilon[T]()*fabs(next)
		w = next
		if done {
			break
		}
	}
	return w
}
