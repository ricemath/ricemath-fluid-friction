package fluidfriction

import (
	"errors"
	"fmt"
	"math"
)

// Measured is a value with a standard deviation (0 means an exact input).
type Measured struct {
	// Value is the nominal value.
	Value float64
	// StdDev is the standard deviation, in the unit of Value.
	StdDev float64
}

// NewMeasured makes a measured number. It does not check the value: the
// function that receives it does. It returns a *BadStdDevError when stdDev is
// negative, infinite or NaN.
func NewMeasured(value, stdDev float64) (Measured, error) {
	if !validStdDev(stdDev) {
		return Measured{}, &BadStdDevError{}
	}
	return Measured{Value: value, StdDev: stdDev}, nil
}

// Exact is a measured number with a standard deviation of 0.
func Exact(value float64) Measured { return Measured{Value: value} }

func validStdDev(s float64) bool { return !math.IsNaN(s) && !math.IsInf(s, 0) && s >= 0 }

func finite(x float64) bool { return !math.IsNaN(x) && !math.IsInf(x, 0) }

// WarningKindNearLimit is the kind of a warning for an input near a limit or a seam.
const WarningKindNearLimit = "near_limit"

// Warning names an input that is near a limit.
type Warning struct {
	// Kind is the kind, for example "near_limit".
	Kind string
	// Input is the affected input.
	Input string
}

// String returns "<kind>: <input>".
func (w Warning) String() string { return w.Kind + ": " + w.Input }

// Result is one output with its standard deviation, an optional warning and an
// optional error. When Err is not nil the output is unavailable and StdDev is NaN.
type Result struct {
	// Value is the plain result.
	Value float64
	// StdDev is the standard deviation.
	StdDev float64
	// Warning is set when the result is near a limit.
	Warning *Warning
	// Err explains why the output is unavailable.
	Err error
}

// String returns "<value> +/- <std_dev>" with a warning or error suffix.
func (r Result) String() string {
	if r.Err != nil {
		return fmt.Sprintf("%v +/- NaN (%v)", r.Value, r.Err)
	}
	s := fmt.Sprintf("%v +/- %v", r.Value, r.StdDev)
	if r.Warning != nil {
		s += " (warning: " + r.Warning.String() + ")"
	}
	return s
}

// Propagated is a result with its gradient.
type Propagated struct {
	// Output is the result.
	Output Result
	// Gradient holds the partial derivatives, one per input.
	Gradient []float64
}

// ErrBadStdDev is the sentinel for a standard deviation that is not valid.
var ErrBadStdDev = errors.New("bad std_dev")

// ErrBadCorrelation is the sentinel for a correlation matrix that is not valid.
var ErrBadCorrelation = errors.New("bad correlation")

// ErrUnavailable is the sentinel for an output with no correct standard deviation.
var ErrUnavailable = errors.New("unavailable")

// BadStdDevError is a standard deviation that is negative, infinite or NaN.
type BadStdDevError struct {
	// Input is the input name, empty when unknown.
	Input string
}

// Error names std_dev and the input.
func (e *BadStdDevError) Error() string {
	if e.Input == "" {
		return "std_dev is negative, infinite or NaN"
	}
	return "std_dev of input " + e.Input + " is negative, infinite or NaN"
}

// Is reports whether target is ErrBadStdDev.
func (e *BadStdDevError) Is(target error) bool { return e != nil && target == ErrBadStdDev }

// BadCorrelationError is a correlation matrix that is not valid.
type BadCorrelationError struct {
	// Reason is what is wrong.
	Reason string
}

// Error returns "correlation matrix <reason>".
func (e *BadCorrelationError) Error() string { return "correlation matrix " + e.Reason }

// Is reports whether target is ErrBadCorrelation.
func (e *BadCorrelationError) Is(target error) bool { return e != nil && target == ErrBadCorrelation }

// UnavailableError is an output that has no correct standard deviation.
type UnavailableError struct {
	// Reason is why.
	Reason string
}

// Error returns "unavailable: <reason>".
func (e *UnavailableError) Error() string { return "unavailable: " + e.Reason }

// Is reports whether target is ErrUnavailable.
func (e *UnavailableError) Is(target error) bool { return e != nil && target == ErrUnavailable }

// Range is the allowed range of one input.
type Range struct {
	Name   string
	Lo     float64
	LoOpen bool
	Hi     float64
	HiOpen bool
}

// Side is the value and the complete gradient of one side of a seam.
type Side struct {
	Value    float64
	Gradient []float64
}

// Seam is a branch point that is near the inputs. Sides are the branches.
type Seam struct {
	// Name is the input that decides the branch.
	Name  string
	Sides []Side
}

// Spec describes the inputs of a propagation.
type Spec struct {
	Names  []string
	Ranges []Range
	// Seams lists the seams within two standard deviations of their decision.
	Seams []Seam
	// Combine gives the complete side for one choice of a side per seam. It is
	// needed when there is more than one seam; with one seam the side is used.
	Combine func(choice []int) Side
	// Strict makes a non-finite gradient an error even for an exact input.
	Strict bool
}

// CheckStdDev returns a *BadStdDevError naming the first bad input.
func CheckStdDev(sd []float64, names []string) error {
	for i, s := range sd {
		if !validStdDev(s) {
			name := ""
			if i < len(names) {
				name = names[i]
			}
			return &BadStdDevError{Input: name}
		}
	}
	return nil
}

// CheckCorrelation checks a square, symmetric, unit diagonal, positive
// semidefinite matrix of size n. A nil matrix is the identity.
func CheckCorrelation(r [][]float64, n int) error {
	if r == nil {
		return nil
	}
	bad := func(reason string) error { return &BadCorrelationError{Reason: reason} }
	if len(r) != n {
		return bad("has the wrong size")
	}
	for i := range r {
		if len(r[i]) != n {
			return bad("has the wrong size")
		}
		for _, x := range r[i] {
			if !finite(x) {
				return bad("has a value that is not finite")
			}
		}
	}
	for i := 0; i < n; i++ {
		if r[i][i] != 1 {
			return bad("has a diagonal value other than 1")
		}
		for j := 0; j < i; j++ {
			if r[i][j] != r[j][i] {
				return bad("is not symmetric")
			}
		}
	}
	const tol = 1e-12
	l := make([][]float64, n)
	for i := range l {
		l[i] = make([]float64, n)
	}
	for j := 0; j < n; j++ {
		s := r[j][j]
		for k := 0; k < j; k++ {
			s -= l[j][k] * l[j][k]
		}
		if s < -tol {
			return bad("is not positive semidefinite")
		}
		d := 0.0
		if s > 0 {
			d = math.Sqrt(s)
		}
		for i := j + 1; i < n; i++ {
			t := r[i][j]
			for k := 0; k < j; k++ {
				t -= l[i][k] * l[j][k]
			}
			if d > tol {
				l[i][j] = t / d
			} else if math.Abs(t) > tol {
				return bad("is not positive semidefinite")
			}
		}
		l[j][j] = d
	}
	return nil
}

func corrAt(r [][]float64, i, j int) float64 {
	if r == nil {
		if i == j {
			return 1
		}
		return 0
	}
	return r[i][j]
}

// StdOf returns sqrt(sum g[i] g[j] u[i] u[j] r[i][j]); a nil r is the identity.
func StdOf(g, u []float64, r [][]float64) float64 {
	v := 0.0
	for i := range g {
		for j := range g {
			v += g[i] * g[j] * u[i] * u[j] * corrAt(r, i, j)
		}
	}
	if v > 0 {
		return math.Sqrt(v)
	}
	return 0
}

func rangeWarning(x, u []float64, ranges []Range) *Warning {
	for i, rg := range ranges {
		if i >= len(x) || !(u[i] > 0) {
			continue
		}
		lo, hi := x[i]-2*u[i], x[i]+2*u[i]
		loHit := lo < rg.Lo || (rg.LoOpen && lo == rg.Lo)
		hiHit := hi > rg.Hi || (rg.HiOpen && hi == rg.Hi)
		if loHit || hiHit {
			return &Warning{Kind: WarningKindNearLimit, Input: rg.Name}
		}
	}
	return nil
}

// SeamNear reports whether a seam is within two standard deviations of its
// decision. The caller gives the distance of the deciding quantity from its
// threshold and the gradient of that quantity.
func SeamNear(distance float64, grad, u []float64, r [][]float64) bool {
	return math.Abs(distance) <= 2*StdOf(grad, u, r)
}

func combos(seams []Seam, f func(choice []int)) {
	choice := make([]int, len(seams))
	for {
		f(choice)
		k := len(seams) - 1
		for ; k >= 0; k-- {
			choice[k]++
			if choice[k] < len(seams[k].Sides) {
				break
			}
			choice[k] = 0
		}
		if k < 0 {
			return
		}
	}
}

func seamResult(std float64, gz, u []float64, r [][]float64, spec Spec) (float64, []float64, string) {
	for _, s := range spec.Seams {
		if len(s.Sides) == 0 {
			return 0, nil, "a seam has no side"
		}
	}
	if len(spec.Seams) > 1 && spec.Combine == nil {
		return 0, nil, "intersecting seams need a combined gradient"
	}
	best, bestG := std, gz
	vmin, vmax := math.Inf(1), math.Inf(-1)
	combos(spec.Seams, func(choice []int) {
		var sd Side
		if spec.Combine != nil {
			sd = spec.Combine(append([]int(nil), choice...))
		} else {
			sd = spec.Seams[0].Sides[choice[0]]
		}
		if s := StdOf(sd.Gradient, u, r); s > best {
			best, bestG = s, sd.Gradient
		}
		vmin = math.Min(vmin, sd.Value)
		vmax = math.Max(vmax, sd.Value)
	})
	step := vmax - vmin
	if step > 0.01*best {
		return 0, nil, "the formula has a jump within 2 standard deviations"
	}
	grad := append([]float64(nil), gz...)
	if best > 0 {
		k := (best + step) / best
		for i := range grad {
			grad[i] = bestG[i] * k
		}
	}
	return best + step, grad, ""
}

// Finish builds the propagated result for a plain value, inputs x, standard
// deviations sd, an optional correlation matrix (nil is the identity) and the
// gradient g. It validates sd and corr first. It returns an error when the
// only output is unavailable.
func Finish(plain float64, x, sd []float64, corr [][]float64, g []float64, spec Spec) (Propagated, error) {
	if err := CheckStdDev(sd, spec.Names); err != nil {
		return Propagated{}, err
	}
	if err := CheckCorrelation(corr, len(sd)); err != nil {
		return Propagated{}, err
	}
	p := FinishField(plain, x, sd, corr, g, spec)
	if p.Output.Err != nil {
		return Propagated{}, p.Output.Err
	}
	return p, nil
}

// FinishField is like Finish for one output of many: an unavailable output is
// returned with a NaN standard deviation and Err set, not as an error.
// The caller has validated sd and corr.
func FinishField(plain float64, x, sd []float64, corr [][]float64, g []float64, spec Spec) Propagated {
	fail := func(reason string) Propagated {
		return Propagated{
			Output:   Result{Value: plain, StdDev: math.NaN(), Err: &UnavailableError{Reason: reason}},
			Gradient: append([]float64(nil), g...),
		}
	}
	u := append([]float64(nil), sd...)
	allExact := true
	for _, s := range u {
		if s != 0 {
			allExact = false
		}
	}
	slope := func(i int) string {
		name := "an input"
		if i < len(spec.Names) {
			name = spec.Names[i]
		}
		return "the slope with respect to " + name + " is not finite"
	}
	warning := rangeWarning(x, u, spec.Ranges)
	std, grad := 0.0, append([]float64(nil), g...)
	if spec.Strict {
		for i, gi := range g {
			if !finite(gi) {
				return fail(slope(i))
			}
		}
	}
	if !allExact {
		gz := append([]float64(nil), g...)
		for i, gi := range g {
			if !finite(gi) {
				if u[i] > 0 {
					return fail(slope(i))
				}
				gz[i] = 0
			}
		}
		std = StdOf(gz, u, corr)
		if len(spec.Seams) > 0 {
			s2, g2, why := seamResult(std, gz, u, corr, spec)
			if why != "" {
				return fail(why)
			}
			std, grad = s2, g2
			warning = &Warning{Kind: WarningKindNearLimit, Input: spec.Seams[0].Name}
		}
	}
	if !finite(std) {
		return fail("the standard deviation is not finite")
	}
	return Propagated{Output: Result{Value: plain, StdDev: std, Warning: warning}, Gradient: grad}
}

// FirstAvailable returns nil when some output is available, else the error of
// the first output.
func FirstAvailable(outs []Result) error {
	for _, o := range outs {
		if o.Err == nil {
			return nil
		}
	}
	if len(outs) == 0 {
		return &UnavailableError{Reason: "no output"}
	}
	return outs[0].Err
}
