// Package fluidfriction is the Darcy friction factor of single-phase flow in a
// round pipe. It ports the Rust crate of this repository and uses the Go
// standard library only.
package fluidfriction

import "math"

// Version is the module version, the same as the Rust crate.
const Version = "0.1.1"

// LaminarTransitionPipe is the Reynolds number below which flow is laminar.
const LaminarTransitionPipe = 2040.0

// Float is the floating-point type of a calculation: float32 or float64.
type Float interface {
	~float32 | ~float64
}

// Method is a friction-factor method. Values 0 to 33 follow Method::ALL.
type Method int32

const (
	// MethodLaminar is laminar flow.
	MethodLaminar Method = iota
	// MethodColebrook is the Colebrook equation.
	MethodColebrook
	// MethodClamond is Clamond (2009).
	MethodClamond
	// MethodBlasius is the Blasius correlation.
	MethodBlasius
	// MethodPrandtlVonKarmanNikuradse is the smooth-pipe law.
	MethodPrandtlVonKarmanNikuradse
	// MethodVonKarman is the rough-pipe limit.
	MethodVonKarman
	// MethodMoody is Moody.
	MethodMoody
	// MethodAlshul1952 is Alshul (1952).
	MethodAlshul1952
	// MethodWood1966 is Wood (1966).
	MethodWood1966
	// MethodChurchill1973 is Churchill (1973).
	MethodChurchill1973
	// MethodEck1973 is Eck (1973).
	MethodEck1973
	// MethodJain1976 is Jain (1976).
	MethodJain1976
	// MethodSwameeJain1976 is Swamee-Jain (1976).
	MethodSwameeJain1976
	// MethodChurchill1977 is Churchill (1977).
	MethodChurchill1977
	// MethodChen1979 is Chen (1979).
	MethodChen1979
	// MethodRound1980 is Round (1980).
	MethodRound1980
	// MethodShacham1980 is Shacham (1980).
	MethodShacham1980
	// MethodBarr1981 is Barr (1981).
	MethodBarr1981
	// MethodZigrangSylvester1 is Zigrang-Sylvester 1.
	MethodZigrangSylvester1
	// MethodZigrangSylvester2 is Zigrang-Sylvester 2.
	MethodZigrangSylvester2
	// MethodHaaland is Haaland.
	MethodHaaland
	// MethodSerghides1 is Serghides 1.
	MethodSerghides1
	// MethodSerghides2 is Serghides 2.
	MethodSerghides2
	// MethodTsal1989 is Tsal (1989).
	MethodTsal1989
	// MethodManadilli1997 is Manadilli (1997).
	MethodManadilli1997
	// MethodRomeo2002 is Romeo (2002).
	MethodRomeo2002
	// MethodSonnadGoudar2006 is Sonnad-Goudar (2006).
	MethodSonnadGoudar2006
	// MethodRaoKumar2007 is Rao-Kumar (2007).
	MethodRaoKumar2007
	// MethodBuzzelli2008 is Buzzelli (2008).
	MethodBuzzelli2008
	// MethodAvciKaragoz2009 is Avci-Karagoz (2009).
	MethodAvciKaragoz2009
	// MethodPapaevangelo2010 is Papaevangelo (2010).
	MethodPapaevangelo2010
	// MethodBrkic2011One is Brkic (2011) 1.
	MethodBrkic2011One
	// MethodBrkic2011Two is Brkic (2011) 2.
	MethodBrkic2011Two
	// MethodFang2011 is Fang (2011).
	MethodFang2011
)

// methodNames are Method::name, in Method::ALL order.
var methodNames = [int(MethodFang2011) + 1]string{
	"laminar", "colebrook", "clamond", "blasius",
	"prandtl_von_karman_nikuradse", "von_karman", "moody", "alshul_1952",
	"wood_1966", "churchill_1973", "eck_1973", "jain_1976",
	"swamee_jain_1976", "churchill_1977", "chen_1979", "round_1980",
	"shacham_1980", "barr_1981", "zigrang_sylvester_1", "zigrang_sylvester_2",
	"haaland", "serghides_1", "serghides_2", "tsal_1989",
	"manadilli_1997", "romeo_2002", "sonnad_goudar_2006", "rao_kumar_2007",
	"buzzelli_2008", "avci_karagoz_2009", "papaevangelo_2010", "brkic_2011_1",
	"brkic_2011_2", "fang_2011",
}

// Methods returns a new slice of every method, in order.
func Methods() []Method {
	out := make([]Method, len(methodNames))
	var m Method
	for i := range out {
		out[i] = m
		m++
	}
	return out
}

// Name returns the Rust function name of m, or "" when m is not a known method.
func (m Method) Name() string {
	if m < 0 || int(m) >= len(methodNames) {
		return ""
	}
	return methodNames[m]
}

// String returns the same text as Name.
func (m Method) String() string {
	return m.Name()
}

func finite[T Float](v T) bool {
	f := float64(v)
	return !math.IsNaN(f) && !math.IsInf(f, 0)
}

func checkPositive[T Float](name string, v T) error {
	if finite(v) && v > 0 {
		return nil
	}
	return &InvalidInputError{Name: name, Reason: "must be finite and greater than 0"}
}

func checkNonNegative[T Float](name string, v T) error {
	if finite(v) && v >= 0 {
		return nil
	}
	return &InvalidInputError{Name: name, Reason: "must be finite and at least 0"}
}

func checkRe[T Float](re T) error {
	return checkPositive("re", re)
}

func checkEd[T Float](ed T) error {
	return checkNonNegative("ed", ed)
}

func value[T Float](v T) (T, error) {
	if finite(v) && v > 0 {
		return v, nil
	}
	var zero T
	return zero, &NoValueError{Reason: "the formula gives no positive finite value for these inputs"}
}

// Laminar returns the Darcy friction factor of laminar flow, 64/re.
// It does not check the transition range. re must be finite and greater than 0,
// and the result must be finite and greater than 0.
func Laminar[T Float](re T) (T, error) {
	if err := checkRe(re); err != nil {
		var zero T
		return zero, err
	}
	// A float64 variable, then T(c64), matches Rust T::from_f64 (float32 rounds twice).
	c64 := float64(64)
	return value(T(c64) / re)
}
