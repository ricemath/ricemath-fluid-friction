package fluidfriction

// FrictionFactor returns laminar flow below LaminarTransitionPipe, else Clamond.
// Both re and ed are validated, even below the transition.
func FrictionFactor[T Float](re, ed T) (T, error) {
	return FrictionFactorWith(MethodClamond, re, ed)
}

// FrictionFactorWith uses m at or above LaminarTransitionPipe, else laminar flow.
// Invalid inputs or an unknown method return ErrInvalidInput. A formula without
// a positive finite result returns ErrNoValue.
func FrictionFactorWith[T Float](m Method, re, ed T) (T, error) {
	if err := checkRe(re); err != nil {
		return 0, err
	}
	if err := checkEd(ed); err != nil {
		return 0, err
	}
	methods := [34]func(T, T) (T, error){
		func(re, _ T) (T, error) { return Laminar(re) },
		Colebrook[T], Clamond[T],
		func(re, _ T) (T, error) { return Blasius(re) },
		func(re, _ T) (T, error) { return PrandtlVonKarmanNikuradse(re) },
		func(_, ed T) (T, error) { return VonKarman(ed) },
		Moody[T], Alshul1952[T], Wood1966[T], Churchill1973[T], Eck1973[T],
		Jain1976[T], SwameeJain1976[T], Churchill1977[T], Chen1979[T], Round1980[T],
		Shacham1980[T], Barr1981[T], ZigrangSylvester1[T], ZigrangSylvester2[T], Haaland[T],
		Serghides1[T], Serghides2[T], Tsal1989[T], Manadilli1997[T], Romeo2002[T],
		SonnadGoudar2006[T], RaoKumar2007[T], Buzzelli2008[T], AvciKaragoz2009[T],
		Papaevangelo2010[T], Brkic2011One[T], Brkic2011Two[T], Fang2011[T],
	}
	if m < 0 || int(m) >= len(methods) {
		return 0, &InvalidInputError{Name: "method", Reason: "unknown method"}
	}
	transition := float64(LaminarTransitionPipe)
	if re < T(transition) {
		return Laminar(re)
	}
	return methods[m](re, ed)
}
