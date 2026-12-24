package fluidfriction

import (
	"errors"
	"math"
)

// ---- duct_laminar ----

func rectangularSeries(a dual) dual {
	pi := math.Pi
	sum := dc(0)
	for j := 0; j < 128; j++ {
		n := float64(2*j + 1)
		// exp(-n pi / a) is flat at a = 0: the series has the limit 1.
		e := dc(0)
		if a.v != 0 {
			e = dc(-n * pi).div(a).exp()
		}
		sum = sum.add(one().sub(e).div(one().add(e).mul(dc(n * n * n * n * n))))
	}
	x := 256.0
	tail := (1.0/8.0 - 5.0/(12.0*x*x)) / (x * x * x * x)
	bracket := one().sub(a.by(192).mul(sum.add(dc(tail))).div(dc(pi * pi * pi * pi * pi)))
	oneA := one().add(a)
	return dc(96).div(oneA.mul(oneA).mul(bracket))
}

func annularSeries(k dual) dual {
	q := one().sub(k).div(one().add(k))
	a, b, power := dc(0), dc(0), one()
	for j := 0; j < 40; j++ {
		n := float64(2*j + 1)
		a = a.add(power.div(dc(n)))
		b = b.add(power.mul(dc(1/n + 1/(n+2))))
		power = power.mul(q).mul(q)
	}
	return a.by(128).div(b)
}

func annularClosed(k dual) dual {
	o := one()
	return o.sub(k).by(64).mul(o.sub(k)).div(o.add(k.mul(k)).add(o.sub(k.mul(k)).div(k.ln())))
}

func oneRealProp(plain func(float64) (float64, error), rg Range, sides func(float64) ([2]Side, float64)) *prop {
	return &prop{
		names:  []string{rg.Name},
		ranges: []Range{rg},
		plain:  func(x []float64) (float64, error) { return plain(x[0]) },
		grad: func(x, u []float64, _ [][]float64) ([]float64, []Seam, error) {
			pair, half := sides(x[0])
			var seams []Seam
			if half >= 0 && half <= 2*u[0] {
				seams = []Seam{{Name: rg.Name, Sides: pair[:]}}
			}
			return pair[0].Gradient, seams, nil
		},
	}
}

func dualSide(d dual) Side { return Side{Value: d.v, Gradient: d.g[:1]} }

var (
	rectangularProductP = oneRealProp(RectangularLaminarProduct[float64],
		Range{Name: "aspect_ratio", Lo: 0, Hi: 1},
		func(a float64) ([2]Side, float64) {
			s := dualSide(rectangularSeries(dvar(a, 0)))
			return [2]Side{s, s}, -1
		})
	annularProductP = oneRealProp(AnnularLaminarProduct[float64],
		Range{Name: "radius_ratio", Lo: 0, Hi: 1, HiOpen: true},
		func(k float64) ([2]Side, float64) {
			v := dvar(k, 0)
			s, c := annularSeries(v), annularClosed(v)
			primary, other := c, s
			if (1-k)/(1+k) <= 0.5 {
				primary, other = s, c
			}
			// The seam is at q = 1/2, that is k = 1/3; dq/dk = -2/(1+k)^2 turns a width of q into one of k.
			dq := 2 / ((1 + k) * (1 + k))
			return [2]Side{dualSide(primary), dualSide(other)}, math.Abs(k-1.0/3.0) * dq
		})
)

func rectangularGrad(w, h float64) []float64 {
	small, large := w, h
	if w > h {
		small, large = h, w
	}
	d := dvar(small, 0).mul(dc(2).div(one().add(dvar(small, 0).div(dvar(large, 1))))).g
	if w <= h {
		return d[:2]
	}
	return []float64{d[1], d[0]}
}

func twoDuctProp(plain func(a, b float64) (float64, error), names []string, ranges []Range,
	grad func(a, b float64) []float64, seam bool,
) *prop {
	return &prop{
		names:  names,
		ranges: ranges,
		plain:  func(x []float64) (float64, error) { return plain(x[0], x[1]) },
		grad: func(x, u []float64, r [][]float64) ([]float64, []Seam, error) {
			a, b := x[0], x[1]
			g := grad(a, b)
			v, perr := plain(a, b)
			if perr != nil {
				return nil, nil, perr
			}
			sw := grad(b, a)
			sides := []Side{{Value: v, Gradient: g}, {Value: v, Gradient: []float64{sw[1], sw[0]}}}
			r01 := 0.0
			if r != nil {
				r01 = r[0][1]
			}
			varDiff := u[0]*u[0] + u[1]*u[1] - 2*r01*u[0]*u[1]
			sd := 0.0
			if varDiff > 0 {
				sd = math.Sqrt(varDiff)
			}
			if seam && math.Abs(a-b) <= 2*sd {
				return g, []Seam{{Name: names[0], Sides: sides}}, nil
			}
			return g, nil, nil
		},
	}
}

var (
	rectangularDiameterP = twoDuctProp(RectangularHydraulicDiameter[float64], []string{"width", "height"},
		[]Range{
			{Name: "width", Lo: 0, LoOpen: true, Hi: math.Inf(1), HiOpen: true},
			{Name: "height", Lo: 0, LoOpen: true, Hi: math.Inf(1), HiOpen: true},
		}, rectangularGrad, true)
	annularDiameterP = withAnnularWarning(twoDuctProp(AnnularHydraulicDiameter[float64], []string{"inner_radius", "outer_radius"},
		[]Range{
			{Name: "inner_radius", Lo: 0, Hi: math.Inf(1), HiOpen: true},
			{Name: "outer_radius", Lo: 0, LoOpen: true, Hi: math.Inf(1), HiOpen: true},
		}, func(_, _ float64) []float64 { return []float64{-2, 2} }, false))
)

// withAnnularWarning adds the warning for an inner radius that may reach the
// outer one: that is a limit of the difference of the radii.
func withAnnularWarning(p *prop) *prop {
	p.post = func(x, u []float64, r [][]float64, out *Propagated) {
		if out.Output.Warning != nil {
			return
		}
		r01 := 0.0
		if r != nil {
			r01 = r[0][1]
		}
		v := u[0]*u[0] + u[1]*u[1] - 2*r01*u[0]*u[1]
		if v > 0 && x[1]-x[0]-2*math.Sqrt(v) <= 0 {
			out.Output.Warning = &Warning{Kind: WarningKindNearLimit, Input: "inner_radius"}
		}
	}
	return p
}

var (
	// RectangularLaminarProductU is the U form of RectangularLaminarProduct.
	RectangularLaminarProductU = u1(rectangularProductP)
	// RectangularLaminarProductPropagate is the Propagate form of RectangularLaminarProduct.
	RectangularLaminarProductPropagate = propagate(rectangularProductP)
	// AnnularLaminarProductU is the U form of AnnularLaminarProduct.
	AnnularLaminarProductU = u1(annularProductP)
	// AnnularLaminarProductPropagate is the Propagate form of AnnularLaminarProduct.
	AnnularLaminarProductPropagate = propagate(annularProductP)
	// RectangularHydraulicDiameterU is the U form of RectangularHydraulicDiameter.
	// The standard deviations use the length unit of the sides.
	RectangularHydraulicDiameterU = u2(rectangularDiameterP)
	// RectangularHydraulicDiameterPropagate is the Propagate form of RectangularHydraulicDiameter.
	RectangularHydraulicDiameterPropagate = propagate(rectangularDiameterP)
	// AnnularHydraulicDiameterU is the U form of AnnularHydraulicDiameter.
	// The standard deviations use the length unit of the radii.
	AnnularHydraulicDiameterU = u2(annularDiameterP)
	// AnnularHydraulicDiameterPropagate is the Propagate form of AnnularHydraulicDiameter.
	AnnularHydraulicDiameterPropagate = propagate(annularDiameterP)
)

// ---- pressure ----

func dpDual(fd, l, d, rho, v dual) dual {
	return fd.mul(l).div(d).mul(rho).mul(v).mul(v).div(dc(2))
}

var darcyP = &prop{
	names: []string{"fd", "l", "d", "rho", "v"},
	ranges: []Range{
		{Name: "fd", Lo: 0, LoOpen: true, Hi: math.Inf(1), HiOpen: true},
		{Name: "l", Lo: 0, LoOpen: true, Hi: math.Inf(1), HiOpen: true},
		{Name: "d", Lo: 0, LoOpen: true, Hi: math.Inf(1), HiOpen: true},
		{Name: "rho", Lo: 0, LoOpen: true, Hi: math.Inf(1), HiOpen: true},
		{Name: "v", Lo: 0, Hi: math.Inf(1), HiOpen: true},
	},
	plain: func(x []float64) (float64, error) { return DarcyWeisbach(x[0], x[1], x[2], x[3], x[4]) },
	grad: func(x, _ []float64, _ [][]float64) ([]float64, []Seam, error) {
		v := make([]dual, 5)
		for i := range v {
			v[i] = dvar(x[i], i)
		}
		out := dpDual(v[0], v[1], v[2], v[3], v[4])
		return out.g[:5], nil, nil
	},
}

var onePhaseP = &prop{
	names: []string{"m", "rho", "mu", "d", "roughness", "l"},
	ranges: []Range{
		{Name: "m", Lo: 0, LoOpen: true, Hi: math.Inf(1), HiOpen: true},
		{Name: "rho", Lo: 0, LoOpen: true, Hi: math.Inf(1), HiOpen: true},
		{Name: "mu", Lo: 0, LoOpen: true, Hi: math.Inf(1), HiOpen: true},
		{Name: "d", Lo: 0, LoOpen: true, Hi: math.Inf(1), HiOpen: true},
		{Name: "roughness", Lo: 0, Hi: math.Inf(1), HiOpen: true},
		{Name: "l", Lo: 0, LoOpen: true, Hi: math.Inf(1), HiOpen: true},
	},
	plain: func(x []float64) (float64, error) { return OnePhaseDp(x[0], x[1], x[2], x[3], x[4], x[5]) },
	grad:  onePhaseGrad,
}

func onePhaseGrad(x, u []float64, r [][]float64) ([]float64, []Seam, error) {
	v := make([]dual, 6)
	for i := range v {
		v[i] = dvar(x[i], i)
	}
	m, rho, mu, d, rough, l := v[0], v[1], v[2], v[3], v[4], v[5]
	vel := m.div(dc(math.Pi / 4).mul(d).mul(d).mul(rho))
	re := rho.mul(vel).mul(d).div(mu)
	ed := rough.div(d)
	lam := dpDual(dc(64).div(re), l, d, rho, vel)
	var turb *dual
	if fd, err := Clamond(re.v, ed.v); err == nil {
		g, _ := colebrookGradient(re.v, ed.v)
		t := dual{v: fd}
		for i := range t.g {
			t.g[i] = float64(g[0]*re.g[i]) + float64(g[1]*ed.g[i])
		}
		out := dpDual(t, l, d, rho, vel)
		turb = &out
	}
	near := math.Abs(re.v-LaminarTransitionPipe) <= 2*StdOf(re.g[:], u, r)
	active := turb
	if re.v < LaminarTransitionPipe {
		active = &lam
	}
	jump := &UnavailableError{Reason: "the method has no value on the other side of Re = 2040"}
	if active == nil {
		return nil, nil, jump
	}
	var seams []Seam
	if near {
		if turb == nil {
			return nil, nil, jump
		}
		seams = []Seam{{Name: "m", Sides: []Side{
			{Value: turb.v, Gradient: turb.g[:]}, {Value: lam.v, Gradient: lam.g[:]},
		}}}
	}
	return active.g[:], seams, nil
}

var (
	// DarcyWeisbachU is the U form of DarcyWeisbach; inputs are fd, l, d, rho, v.
	DarcyWeisbachU = u5(darcyP)
	// DarcyWeisbachPropagate is the Propagate form of DarcyWeisbach.
	DarcyWeisbachPropagate = propagate(darcyP)
	// OnePhaseDpU is the U form of OnePhaseDp; inputs are m, rho, mu, d, roughness, l.
	OnePhaseDpU = u6(onePhaseP)
	// OnePhaseDpPropagate is the Propagate form of OnePhaseDp.
	OnePhaseDpPropagate = propagate(onePhaseP)
)

// ---- dispatch ----

// methodEntry is the propagation of one method: a two-input function, or a
// one-input function of the input at index in.
type methodEntry struct {
	p  *prop
	in int
}

var methodTable = [34]methodEntry{
	{laminarP, 0},
	{colebrookP, -1},
	{clamondP, -1},
	{blasiusP, 0},
	{pknP, 0},
	{vonKarmanP, 1},
	{moodyP, -1},
	{alshulP, -1},
	{woodP, -1},
	{churchill1973P, -1},
	{eckP, -1},
	{jainP, -1},
	{swameeP, -1},
	{churchill1977P, -1},
	{chenP, -1},
	{roundP, -1},
	{shachamP, -1},
	{barrP, -1},
	{zs1P, -1},
	{zs2P, -1},
	{haalandP, -1},
	{serghides1P, -1},
	{serghides2P, -1},
	{tsalP, -1},
	{manadilliP, -1},
	{romeoP, -1},
	{sonnadP, -1},
	{raoKumarP, -1},
	{buzzelliP, -1},
	{avciP, -1},
	{papaevangeloP, -1},
	{brkic1P, -1},
	{brkic2P, -1},
	{fangP, -1},
}

// run propagates the method; a one-input method puts its slope at its input.
func (e methodEntry) run(x, sd []float64, corr [][]float64, strict bool) (Propagated, error) {
	if e.in < 0 {
		return e.p.run(x, sd, corr, strict)
	}
	p, err := e.p.run(x[e.in:e.in+1], sd[e.in:e.in+1], nil, strict)
	if err != nil {
		return Propagated{}, err
	}
	g := []float64{0, 0}
	g[e.in] = p.Gradient[0]
	p.Gradient = g
	return p, nil
}

func runDispatch(m Method, x, sd []float64, corr [][]float64, strict bool) (Propagated, error) {
	names := []string{"re", "ed"}
	if len(x) != 2 {
		return Propagated{}, wrongLength("x", 2)
	}
	if len(sd) != 2 {
		return Propagated{}, wrongLength("std_dev", 2)
	}
	if err := CheckStdDev(sd, names); err != nil {
		return Propagated{}, err
	}
	if err := CheckCorrelation(corr, 2); err != nil {
		return Propagated{}, err
	}
	val, err := FrictionFactorWith(m, x[0], x[1])
	if err != nil {
		return Propagated{}, err
	}
	re := x[0]
	near := math.Abs(re-LaminarTransitionPipe) <= 2*sd[0]
	entry := methodTable[m]
	if re >= LaminarTransitionPipe && !near && !strict {
		p, runErr := entry.run(x, sd, corr, false)
		p.Gradient = []float64{0, 0}
		return p, runErr
	}
	ranges := []Range{reRange(), {Name: "ed", Lo: 0, Hi: math.Inf(1), HiOpen: true}}
	lam, err := laminarP.run(x[:1], sd[:1], nil, true)
	if err != nil {
		return Propagated{}, err
	}
	lamG := []float64{lam.Gradient[0], 0}
	if !near {
		if re < LaminarTransitionPipe {
			return Finish(val, x, sd, corr, lamG, Spec{Names: names, Ranges: ranges, Strict: strict})
		}
		return entry.run(x, sd, corr, true)
	}
	// Near the seam both sides need a value and the full gradient.
	turb, err := entry.run(x, sd, corr, true)
	if err != nil {
		var in *InvalidInputError
		var nv *NoValueError
		if errors.As(err, &in) || errors.As(err, &nv) {
			err = &UnavailableError{Reason: "the method has no value on the other side of Re = 2040"}
		}
		return Propagated{}, err
	}
	g := turb.Gradient
	if re < LaminarTransitionPipe {
		g = lamG
	}
	spec := Spec{Names: names, Ranges: ranges, Strict: strict, Seams: []Seam{{Name: "re", Sides: []Side{
		{Value: turb.Output.Value, Gradient: turb.Gradient}, {Value: lam.Output.Value, Gradient: lamG},
	}}}}
	return Finish(val, x, sd, corr, g, spec)
}

// FrictionFactorWithU is the U form of FrictionFactorWith. Within two
// standard deviations of Re = 2040 the formula changes: at a corner the result
// has the warning near_limit naming re; at a jump the call returns an
// *UnavailableError.
func FrictionFactorWithU(m Method, re, ed Measured) (Result, error) {
	p, err := runDispatch(m, []float64{re.Value, ed.Value}, []float64{re.StdDev, ed.StdDev}, nil, false)
	return p.Output, err
}

// FrictionFactorWithPropagate is the Propagate form of FrictionFactorWith;
// x and sd hold re and ed, and the gradient holds both partial derivatives.
func FrictionFactorWithPropagate(m Method, x, sd []float64, corr [][]float64) (Propagated, error) {
	return runDispatch(m, x, sd, corr, true)
}

// FrictionFactorU is the U form of FrictionFactor (the method is Clamond).
func FrictionFactorU(re, ed Measured) (Result, error) {
	return FrictionFactorWithU(MethodClamond, re, ed)
}

// FrictionFactorPropagate is the Propagate form of FrictionFactor.
func FrictionFactorPropagate(x, sd []float64, corr [][]float64) (Propagated, error) {
	return FrictionFactorWithPropagate(MethodClamond, x, sd, corr)
}
