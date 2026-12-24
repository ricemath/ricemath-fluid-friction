package fluidfriction

import "math"

// The U form of a function takes one Measured per input in the order of the
// plain call. The Propagate form takes the values x and the standard
// deviations sd as slices (same order and units as the plain call) and an
// optional correlation matrix (nil is the identity); its gradient holds one
// partial derivative per input. Standard deviations use the unit of their
// input. Both forms return the plain value unchanged. An unavailable output
// is an error (*UnavailableError); a bad standard deviation is a
// *BadStdDevError and a bad matrix a *BadCorrelationError.

func one() dual { return dc(1) }

var (
	moodyP = formulaProp(Moody[float64], func(re, ed dual) dual {
		return one().add(ed.by(20000).add(dc(1e6).div(re)).cbrt()).by(0.0055)
	})
	alshulP = formulaProp(Alshul1952[float64], func(re, ed dual) dual {
		return dc(68).div(re).add(ed).powf(0.25).by(0.11)
	})
	woodP = formulaProp(Wood1966[float64], func(re, ed dual) dual {
		a := ed.powf(0.134).by(1.62)
		e := dc(0).sub(a.mul(re.ln())).exp()
		return ed.powf(0.225).by(0.094).add(ed.by(0.53)).add(ed.powf(0.4).by(88).mul(e))
	})
	churchill1973P = formulaProp(Churchill1973[float64], func(re, ed dual) dual {
		l := ed.div(dc(3.7)).add(dc(7).div(re).powf(0.9)).log10()
		return dc(0.25).div(l.mul(l))
	})
	eckP = formulaProp(Eck1973[float64], func(re, ed dual) dual {
		l := ed.div(dc(3.715)).add(dc(15).div(re)).log10()
		return dc(0.25).div(l.mul(l))
	})
	jainP = formulaProp(Jain1976[float64], func(re, ed dual) dual {
		t := dc(2.28).sub(ed.add(dc(29.843).div(re).powf(0.9)).log10().by(4))
		return dc(4).div(t.mul(t))
	})
	swameeP = formulaProp(SwameeJain1976[float64], func(re, ed dual) dual {
		t := dc(6.97).div(re).powf(0.9).add(ed.div(dc(3.7))).log10().by(-4)
		return dc(4).div(t.mul(t))
	})
	churchill1977P = formulaProp(Churchill1977[float64], func(re, ed dual) dual {
		a2 := dc(7).div(re).powf(0.9).add(ed.by(0.27)).ln().by(2.457).powf(16)
		a3 := dc(37530).div(re).powf(16)
		return dc(8).div(re).powf(12).add(a2.add(a3).powf(-1.5)).powf(1.0 / 12.0).by(8)
	})
	chenP = formulaProp(Chen1979[float64], func(re, ed dual) dual {
		a4 := ed.powf(1.1098).div(dc(2.8257)).add(dc(7.149).div(re).powf(0.8981))
		t := ed.div(dc(3.7065)).sub(dc(5.0452).div(re).mul(a4.log10())).log10().by(-4)
		return dc(4).div(t.mul(t))
	})
	roundP = formulaProp(Round1980[float64], func(re, ed dual) dual {
		t := re.div(re.by(0.135).mul(ed).add(dc(6.5))).log10().by(-3.6)
		return dc(4).div(t.mul(t))
	})
	shachamP = formulaProp(Shacham1980[float64], func(re, ed dual) dual {
		a := ed.div(dc(3.7))
		inner := a.add(dc(14.5).div(re))
		t := a.sub(dc(5.02).div(re).mul(inner.log10())).log10().by(-4)
		return dc(4).div(t.mul(t))
	})
	barrP = formulaProp(Barr1981[float64], func(re, ed dual) dual {
		corr := one().add(re.powf(0.52).div(dc(29)).mul(ed.powf(0.7)))
		a := ed.div(dc(3.7)).add(re.div(dc(7)).log10().by(4.518).div(re.mul(corr)))
		t := a.log10().by(-2)
		return one().div(t.mul(t))
	})
	zs1P = formulaProp(ZigrangSylvester1[float64], func(re, ed dual) dual {
		a := ed.div(dc(3.7))
		a5 := a.add(dc(13).div(re))
		t := a.sub(dc(5.02).div(re).mul(a5.log10())).log10().by(-4)
		return dc(4).div(t.mul(t))
	})
	zs2P = formulaProp(ZigrangSylvester2[float64], func(re, ed dual) dual {
		a := ed.div(dc(3.7))
		b := dc(5.02).div(re)
		a5 := a.add(dc(13).div(re))
		a6 := a.sub(b.mul(a5.log10()))
		t := a.sub(b.mul(a6.log10())).log10().by(-4)
		return dc(4).div(t.mul(t))
	})
	haalandP = formulaProp(Haaland[float64], func(re, ed dual) dual {
		a := ed.div(dc(3.7)).powf(1.11).add(dc(6.9).div(re))
		t := a.log10().by(-3.6)
		return dc(4).div(t.mul(t))
	})
	serghides1P = formulaProp(Serghides1[float64], func(re, ed dual) dual {
		r := ed.div(dc(3.7))
		a := r.add(dc(12).div(re)).log10().by(-2)
		b := r.add(a.by(2.51).div(re)).log10().by(-2)
		c := r.add(b.by(2.51).div(re)).log10().by(-2)
		d := b.sub(a)
		inv := a.sub(d.mul(d).div(c.sub(b.by(2)).add(a)))
		return one().div(inv.mul(inv))
	})
	serghides2P = formulaProp(Serghides2[float64], func(re, ed dual) dual {
		r := ed.div(dc(3.7))
		a := r.add(dc(12).div(re)).log10().by(-2)
		b := r.add(a.by(2.51).div(re)).log10().by(-2)
		init := dc(4.781)
		d := a.sub(init)
		inv := init.sub(d.mul(d).div(b.sub(a.by(2)).add(init)))
		return one().div(inv.mul(inv))
	})
	manadilliP = formulaProp(Manadilli1997[float64], func(re, ed dual) dual {
		arg := ed.div(dc(3.7)).add(dc(95).div(re.powf(0.983))).sub(dc(96.82).div(re))
		inv := arg.log10().by(-2)
		return one().div(inv.mul(inv))
	})
	romeoP = formulaProp(Romeo2002[float64], func(re, ed dual) dual {
		inner := ed.div(dc(7.7918)).powf(0.9924).add(dc(5.3326).div(dc(208.815).add(re)).powf(0.9345))
		middle := ed.div(dc(3.827)).sub(dc(4.567).div(re).mul(inner.log10()))
		outer := ed.div(dc(3.7065)).sub(dc(5.0272).div(re).mul(middle.log10()))
		inv := outer.log10().by(-2)
		return one().div(inv.mul(inv))
	})
	sonnadP = formulaProp(SonnadGoudar2006[float64], func(re, ed dual) dual {
		scaled := re.by(0.4587)
		s := ed.by(0.1240).mul(re).add(scaled.ln())
		power := s.div(s.add(one())).mul(s.ln()).exp()
		inv := scaled.div(power).ln().by(0.8686)
		return one().div(inv.mul(inv))
	})
	raoKumarP = reEdProp(RaoKumar2007[float64], math.Inf(1), true, gradOf(func(re, ed dual) dual {
		lr := re.div(dc(6.5)).ln()
		beta := one().sub(lr.by(-0.33).mul(lr).exp().by(0.55))
		den := dc(0.444).add(re.by(0.135)).div(re).mul(beta)
		inv := one().div(ed.by(2)).div(den).log10().by(2)
		return one().div(inv.mul(inv))
	}))
	buzzelliP = formulaProp(Buzzelli2008[float64], func(re, ed dual) dual {
		b1 := re.ln().by(0.774).sub(dc(1.41)).div(one().add(ed.sqrt().by(1.32)))
		b2 := ed.div(dc(3.7)).mul(re).add(b1.by(2.51))
		inv := b1.sub(b1.add(b2.div(re).log10().by(2)).div(one().add(dc(2.18).div(b2))))
		return one().div(inv.mul(inv))
	})
	avciP = formulaProp(AvciKaragoz2009[float64], func(re, ed dual) dual {
		rough := one().add(re.by(0.01).mul(ed.add(ed.powf(1.5).by(10))))
		return dc(6.4).div(re.ln().sub(rough.ln()).powf(2.4))
	})
	papaevangeloP = formulaProp(Papaevangelo2010[float64], func(re, ed dual) dual {
		q := dc(7).sub(re.log10())
		q2 := q.mul(q)
		a := ed.div(dc(3.615)).add(dc(7.366).div(re.powf(0.9142))).log10()
		return dc(0.2479).sub(q2.by(0.0000947).mul(q2)).div(a.mul(a))
	})
	brkic1P = formulaProp(Brkic2011One[float64], func(re, ed dual) dual {
		tenPower := dc(0).sub(brkicBetaD(re).by(4343.0 / 10000.0)).mul(dc(math.Ln10)).exp()
		a := tenPower.add(ed.div(dc(3.71))).log10().by(-2)
		return one().div(a.mul(a))
	})
	brkic2P = formulaProp(Brkic2011Two[float64], func(re, ed dual) dual {
		a := brkicBetaD(re).by(2.18).div(re).add(ed.div(dc(3.71))).log10().by(-2)
		return one().div(a.mul(a))
	})
	fangP = formulaProp(Fang2011[float64], func(re, ed dual) dual {
		a := ed.powf(1.1007).by(0.234).sub(dc(60.525).mul(one()).div(re.powf(1.1105))).
			add(dc(56.291).mul(one()).div(re.powf(1.0712))).ln()
		return dc(1.613).div(a.mul(a))
	})
)

func brkicBetaD(re dual) dual {
	scaled := re.by(1.1)
	return re.div(scaled.div(one().add(scaled).ln()).ln().by(1.816)).ln()
}

// colebrookGradient is the implicit derivative of the Colebrook equation. With
// x = 1/sqrt(fd) the equation is F = x + 2 log10(u) = 0, u = ed/3.7 + 2.51 x/re.
func colebrookGradient(re, ed float64) ([]float64, *seam2) {
	fd, err := Colebrook(re, ed)
	if err != nil {
		return []float64{math.NaN(), math.NaN()}, nil
	}
	root := 1 / math.Sqrt(fd)
	u := ed/3.7 + 2.51*root/re
	k := 2 / math.Ln10 / u
	fx := 1 + k*2.51/re
	fre := -k * 2.51 * root / (re * re)
	fed := k / 3.7
	df := func(fp float64) float64 { return -2 / (root * root * root) * (-fp / fx) }
	return []float64{df(fre), df(fed)}, nil
}

func tsalDeriv(re, ed float64) ([]float64, *seam2) {
	a := dc(68).div(dvar(re, 0)).add(dvar(ed, 1)).powf(0.25).by(0.11)
	low := dc(0.0028).add(a.by(0.85))
	g := low.g
	if a.v >= 0.018 {
		g = a.g
	}
	return g[:2], &seam2{
		decision: a.v, threshold: 0.018, grad: a.g[:2],
		sides: [2]Side{{Value: a.v, Gradient: a.g[:2]}, {Value: low.v, Gradient: low.g[:2]}},
	}
}

var (
	colebrookP = reEdProp(Colebrook[float64], 3.7, false, colebrookGradient)
	clamondP   = reEdProp(Clamond[float64], math.Inf(1), false, colebrookGradient)
	tsalP      = reEdProp(Tsal1989[float64], math.Inf(1), false, tsalDeriv)

	laminarP = oneProp(Laminar[float64], reRange(), func(re float64) float64 { return -64 / (re * re) })
	blasiusP = oneProp(Blasius[float64], reRange(), func(re float64) float64 {
		return -0.25 * 0.3164 * math.Pow(re, -1.25)
	})
	// Implicit slope: w + ln(w) = ln(re) + ln(c/2.51) gives dw/dre = w/((1+w) re).
	pknP = oneProp(PrandtlVonKarmanNikuradse[float64], reRange(), func(re float64) float64 {
		c := math.Ln10 / 2
		w := w0Exp(math.Log(re) + math.Log(c/2.51))
		return -2 * c * c / (w * w * (1 + w) * re)
	})
	vonKarmanP = oneProp(VonKarman[float64], Range{Name: "ed", Lo: 0, LoOpen: true, Hi: math.Inf(1), HiOpen: true},
		func(ed float64) float64 {
			den := dvar(ed, 0).div(dc(3.7)).log10().by(-2)
			return one().div(den.mul(den)).g[0]
		})
)

// Each variable below is the U form or the Propagate form of the plain
// function of the same name. U forms take one Measured per input; Propagate
// forms take slices and a correlation matrix.
var (
	// ColebrookU is the U form of Colebrook; ed must stay below 3.7.
	ColebrookU = u2(colebrookP)
	// ColebrookPropagate is the Propagate form of Colebrook.
	ColebrookPropagate = propagate(colebrookP)
	// ClamondU is the U form of Clamond.
	ClamondU = u2(clamondP)
	// ClamondPropagate is the Propagate form of Clamond.
	ClamondPropagate = propagate(clamondP)
	// MoodyU is the U form of Moody.
	MoodyU = u2(moodyP)
	// MoodyPropagate is the Propagate form of Moody.
	MoodyPropagate = propagate(moodyP)
	// Alshul1952U is the U form of Alshul1952.
	Alshul1952U = u2(alshulP)
	// Alshul1952Propagate is the Propagate form of Alshul1952.
	Alshul1952Propagate = propagate(alshulP)
	// Wood1966U is the U form of Wood1966.
	Wood1966U = u2(woodP)
	// Wood1966Propagate is the Propagate form of Wood1966.
	Wood1966Propagate = propagate(woodP)
	// Churchill1973U is the U form of Churchill1973.
	Churchill1973U = u2(churchill1973P)
	// Churchill1973Propagate is the Propagate form of Churchill1973.
	Churchill1973Propagate = propagate(churchill1973P)
	// Eck1973U is the U form of Eck1973.
	Eck1973U = u2(eckP)
	// Eck1973Propagate is the Propagate form of Eck1973.
	Eck1973Propagate = propagate(eckP)
	// Jain1976U is the U form of Jain1976.
	Jain1976U = u2(jainP)
	// Jain1976Propagate is the Propagate form of Jain1976.
	Jain1976Propagate = propagate(jainP)
	// SwameeJain1976U is the U form of SwameeJain1976.
	SwameeJain1976U = u2(swameeP)
	// SwameeJain1976Propagate is the Propagate form of SwameeJain1976.
	SwameeJain1976Propagate = propagate(swameeP)
	// Churchill1977U is the U form of Churchill1977.
	Churchill1977U = u2(churchill1977P)
	// Churchill1977Propagate is the Propagate form of Churchill1977.
	Churchill1977Propagate = propagate(churchill1977P)
	// Chen1979U is the U form of Chen1979.
	Chen1979U = u2(chenP)
	// Chen1979Propagate is the Propagate form of Chen1979.
	Chen1979Propagate = propagate(chenP)
	// Round1980U is the U form of Round1980.
	Round1980U = u2(roundP)
	// Round1980Propagate is the Propagate form of Round1980.
	Round1980Propagate = propagate(roundP)
	// Shacham1980U is the U form of Shacham1980.
	Shacham1980U = u2(shachamP)
	// Shacham1980Propagate is the Propagate form of Shacham1980.
	Shacham1980Propagate = propagate(shachamP)
	// Barr1981U is the U form of Barr1981.
	Barr1981U = u2(barrP)
	// Barr1981Propagate is the Propagate form of Barr1981.
	Barr1981Propagate = propagate(barrP)
	// ZigrangSylvester1U is the U form of ZigrangSylvester1.
	ZigrangSylvester1U = u2(zs1P)
	// ZigrangSylvester1Propagate is the Propagate form of ZigrangSylvester1.
	ZigrangSylvester1Propagate = propagate(zs1P)
	// ZigrangSylvester2U is the U form of ZigrangSylvester2.
	ZigrangSylvester2U = u2(zs2P)
	// ZigrangSylvester2Propagate is the Propagate form of ZigrangSylvester2.
	ZigrangSylvester2Propagate = propagate(zs2P)
	// HaalandU is the U form of Haaland.
	HaalandU = u2(haalandP)
	// HaalandPropagate is the Propagate form of Haaland.
	HaalandPropagate = propagate(haalandP)
	// Serghides1U is the U form of Serghides1.
	Serghides1U = u2(serghides1P)
	// Serghides1Propagate is the Propagate form of Serghides1.
	Serghides1Propagate = propagate(serghides1P)
	// Serghides2U is the U form of Serghides2.
	Serghides2U = u2(serghides2P)
	// Serghides2Propagate is the Propagate form of Serghides2.
	Serghides2Propagate = propagate(serghides2P)
	// Tsal1989U is the U form of Tsal1989; the seam is at A = 0.018.
	Tsal1989U = u2(tsalP)
	// Tsal1989Propagate is the Propagate form of Tsal1989.
	Tsal1989Propagate = propagate(tsalP)
	// Manadilli1997U is the U form of Manadilli1997.
	Manadilli1997U = u2(manadilliP)
	// Manadilli1997Propagate is the Propagate form of Manadilli1997.
	Manadilli1997Propagate = propagate(manadilliP)
	// Romeo2002U is the U form of Romeo2002.
	Romeo2002U = u2(romeoP)
	// Romeo2002Propagate is the Propagate form of Romeo2002.
	Romeo2002Propagate = propagate(romeoP)
	// SonnadGoudar2006U is the U form of SonnadGoudar2006.
	SonnadGoudar2006U = u2(sonnadP)
	// SonnadGoudar2006Propagate is the Propagate form of SonnadGoudar2006.
	SonnadGoudar2006Propagate = propagate(sonnadP)
	// RaoKumar2007U is the U form of RaoKumar2007; ed = 0 is outside its range.
	RaoKumar2007U = u2(raoKumarP)
	// RaoKumar2007Propagate is the Propagate form of RaoKumar2007.
	RaoKumar2007Propagate = propagate(raoKumarP)
	// Buzzelli2008U is the U form of Buzzelli2008.
	Buzzelli2008U = u2(buzzelliP)
	// Buzzelli2008Propagate is the Propagate form of Buzzelli2008.
	Buzzelli2008Propagate = propagate(buzzelliP)
	// AvciKaragoz2009U is the U form of AvciKaragoz2009.
	AvciKaragoz2009U = u2(avciP)
	// AvciKaragoz2009Propagate is the Propagate form of AvciKaragoz2009.
	AvciKaragoz2009Propagate = propagate(avciP)
	// Papaevangelo2010U is the U form of Papaevangelo2010.
	Papaevangelo2010U = u2(papaevangeloP)
	// Papaevangelo2010Propagate is the Propagate form of Papaevangelo2010.
	Papaevangelo2010Propagate = propagate(papaevangeloP)
	// Brkic2011OneU is the U form of Brkic2011One.
	Brkic2011OneU = u2(brkic1P)
	// Brkic2011OnePropagate is the Propagate form of Brkic2011One.
	Brkic2011OnePropagate = propagate(brkic1P)
	// Brkic2011TwoU is the U form of Brkic2011Two.
	Brkic2011TwoU = u2(brkic2P)
	// Brkic2011TwoPropagate is the Propagate form of Brkic2011Two.
	Brkic2011TwoPropagate = propagate(brkic2P)
	// Fang2011U is the U form of Fang2011.
	Fang2011U = u2(fangP)
	// Fang2011Propagate is the Propagate form of Fang2011.
	Fang2011Propagate = propagate(fangP)
	// LaminarU is the U form of Laminar.
	LaminarU = u1(laminarP)
	// LaminarPropagate is the Propagate form of Laminar.
	LaminarPropagate = propagate(laminarP)
	// BlasiusU is the U form of Blasius.
	BlasiusU = u1(blasiusP)
	// BlasiusPropagate is the Propagate form of Blasius.
	BlasiusPropagate = propagate(blasiusP)
	// PrandtlVonKarmanNikuradseU is the U form of PrandtlVonKarmanNikuradse.
	PrandtlVonKarmanNikuradseU = u1(pknP)
	// PrandtlVonKarmanNikuradsePropagate is the Propagate form of PrandtlVonKarmanNikuradse.
	PrandtlVonKarmanNikuradsePropagate = propagate(pknP)
	// VonKarmanU is the U form of VonKarman (input ed).
	VonKarmanU = u1(vonKarmanP)
	// VonKarmanPropagate is the Propagate form of VonKarman (input ed).
	VonKarmanPropagate = propagate(vonKarmanP)
)
