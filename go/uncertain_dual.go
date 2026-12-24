package fluidfriction

import (
	"math"
	"strconv"
)

// maxVars is the largest number of inputs of one function (one_phase_dp has six).
const maxVars = 6

// dual is a value with its gradient (forward-mode derivative). Entries of g
// past the number of inputs stay unused.
type dual struct {
	v float64
	g [maxVars]float64
}

func dvar(v float64, i int) dual { d := dual{v: v}; d.g[i] = 1; return d }
func dc(v float64) dual          { return dual{v: v} }

func (a dual) add(b dual) dual {
	a.v += b.v
	for i := range a.g {
		a.g[i] += b.g[i]
	}
	return a
}

func (a dual) sub(b dual) dual {
	a.v -= b.v
	for i := range a.g {
		a.g[i] -= b.g[i]
	}
	return a
}

func (a dual) mul(b dual) dual {
	r := dual{v: a.v * b.v}
	for i := range r.g {
		r.g[i] = float64(a.g[i]*b.v) + float64(a.v*b.g[i])
	}
	return r
}

func (a dual) div(b dual) dual {
	q := a.v / b.v
	r := dual{v: q}
	for i := range r.g {
		r.g[i] = (a.g[i] - float64(q*b.g[i])) / b.v
	}
	return r
}

// by is c*a, with c a constant.
func (a dual) by(c float64) dual { return dc(c).mul(a) }

func (a dual) chain(v, d float64) dual {
	r := dual{v: v}
	for i := range r.g {
		r.g[i] = a.g[i] * d
	}
	return r
}

func (a dual) ln() dual    { return a.chain(math.Log(a.v), 1/a.v) }
func (a dual) log10() dual { return a.chain(math.Log10(a.v), 1/(a.v*math.Ln10)) }
func (a dual) exp() dual   { e := math.Exp(a.v); return a.chain(e, e) }
func (a dual) cbrt() dual  { r := math.Cbrt(a.v); return a.chain(r, 1/(3*r*r)) }

func (a dual) sqrt() dual {
	r := math.Sqrt(a.v)
	d := 0.5 / r
	out := dual{v: r, g: a.g}
	for i := range out.g {
		if out.g[i] != 0 {
			out.g[i] *= d
		}
	}
	return out
}

func (a dual) powf(p float64) dual {
	return a.chain(math.Pow(a.v, p), p*math.Pow(a.v, p-1))
}

// prop describes one function for the shared propagation: its inputs, its
// plain call and its gradient with the seams that are near.
type prop struct {
	names  []string
	ranges []Range
	plain  func(x []float64) (float64, error)
	// grad returns the gradient and the seams within two standard deviations.
	grad func(x, u []float64, r [][]float64) ([]float64, []Seam, error)
	// post may change the result after Finish (nil for most functions).
	post func(x, u []float64, r [][]float64, p *Propagated)
}

func wrongLength(name string, n int) error {
	return &InvalidInputError{Name: name, Reason: "needs " + strconv.Itoa(n) + " values"}
}

func (p *prop) run(x, sd []float64, corr [][]float64, strict bool) (Propagated, error) {
	n := len(p.names)
	if len(x) != n {
		return Propagated{}, wrongLength("x", n)
	}
	if len(sd) != n {
		return Propagated{}, wrongLength("std_dev", n)
	}
	if err := CheckStdDev(sd, p.names); err != nil {
		return Propagated{}, err
	}
	if err := CheckCorrelation(corr, n); err != nil {
		return Propagated{}, err
	}
	val, err := p.plain(x)
	if err != nil {
		return Propagated{}, err
	}
	g, seams, err := p.grad(x, sd, corr)
	if err != nil {
		return Propagated{}, err
	}
	spec := Spec{Names: p.names, Ranges: p.ranges, Seams: seams, Strict: strict}
	out, err := Finish(val, x, sd, corr, g, spec)
	if err != nil {
		return Propagated{}, err
	}
	if p.post != nil {
		p.post(x, sd, corr, &out)
	}
	return out, nil
}

// u1 makes the U form of a one-input function.
func u1(p *prop) func(Measured) (Result, error) {
	return func(a Measured) (Result, error) {
		o, err := p.run([]float64{a.Value}, []float64{a.StdDev}, nil, false)
		return o.Output, err
	}
}

// u2 makes the U form of a two-input function.
func u2(p *prop) func(a, b Measured) (Result, error) {
	return func(a, b Measured) (Result, error) {
		o, err := p.run([]float64{a.Value, b.Value}, []float64{a.StdDev, b.StdDev}, nil, false)
		return o.Output, err
	}
}

// u5 makes the U form of a five-input function.
func u5(p *prop) func(a, b, c, d, e Measured) (Result, error) {
	return func(a, b, c, d, e Measured) (Result, error) {
		m := []Measured{a, b, c, d, e}
		o, err := p.run(vals(m), devs(m), nil, false)
		return o.Output, err
	}
}

// u6 makes the U form of a six-input function.
func u6(p *prop) func(a, b, c, d, e, f Measured) (Result, error) {
	return func(a, b, c, d, e, f Measured) (Result, error) {
		m := []Measured{a, b, c, d, e, f}
		o, err := p.run(vals(m), devs(m), nil, false)
		return o.Output, err
	}
}

// propagate makes the Propagate form: slices and a correlation matrix.
func propagate(p *prop) func(x, sd []float64, corr [][]float64) (Propagated, error) {
	return func(x, sd []float64, corr [][]float64) (Propagated, error) {
		return p.run(x, sd, corr, true)
	}
}

func vals(m []Measured) []float64 {
	out := make([]float64, len(m))
	for i := range m {
		out[i] = m[i].Value
	}
	return out
}

func devs(m []Measured) []float64 {
	out := make([]float64, len(m))
	for i := range m {
		out[i] = m[i].StdDev
	}
	return out
}

func reRange() Range { return Range{Name: "re", Lo: 0, LoOpen: true, Hi: math.Inf(1), HiOpen: true} }

// seam2 is a branch decision of a (re, ed) function.
type seam2 struct {
	decision, threshold float64
	grad                []float64
	sides               [2]Side
}

// reEdProp builds a (re, ed) function from its gradient. edHi is the upper
// limit of ed (open); edLoOpen tells whether ed = 0 is outside the range.
func reEdProp(plain func(re, ed float64) (float64, error), edHi float64, edLoOpen bool,
	deriv func(re, ed float64) ([]float64, *seam2),
) *prop {
	return &prop{
		names:  []string{"re", "ed"},
		ranges: []Range{reRange(), {Name: "ed", Lo: 0, LoOpen: edLoOpen, Hi: edHi, HiOpen: true}},
		plain:  func(x []float64) (float64, error) { return plain(x[0], x[1]) },
		grad: func(x, u []float64, r [][]float64) ([]float64, []Seam, error) {
			g, s := deriv(x[0], x[1])
			if s == nil || math.Abs(s.decision-s.threshold) > 2*StdOf(s.grad, u, r) {
				return g, nil, nil
			}
			return g, []Seam{{Name: "re", Sides: s.sides[:]}}, nil
		},
	}
}

// formulaProp builds a (re, ed) function whose gradient is the dual of its formula.
func formulaProp(plain func(re, ed float64) (float64, error), f func(re, ed dual) dual) *prop {
	return reEdProp(plain, math.Inf(1), false, gradOf(f))
}

// gradOf turns a formula into a gradient function with no seam.
func gradOf(f func(re, ed dual) dual) func(re, ed float64) ([]float64, *seam2) {
	return func(re, ed float64) ([]float64, *seam2) {
		g := f(dvar(re, 0), dvar(ed, 1)).g
		return g[:2], nil
	}
}

// oneProp builds a one-input function from its slope.
func oneProp(plain func(float64) (float64, error), rg Range, slope func(float64) float64) *prop {
	return &prop{
		names:  []string{rg.Name},
		ranges: []Range{rg},
		plain:  func(x []float64) (float64, error) { return plain(x[0]) },
		grad: func(x, _ []float64, _ [][]float64) ([]float64, []Seam, error) {
			return []float64{slope(x[0])}, nil, nil
		},
	}
}
