package fluidfriction

import "math"

// Rust uses libm for sqrt, cbrt, log, log1p, log10, exp, pow and their f32
// forms. Only sqrt (correctly rounded) and abs give the same bits in Go.
// Go math.Cbrt, Log, Log1p, Log10, Exp and Pow use different algorithms,
// including assembly on amd64, arm64 and s390x; libm 0.2.16 cbrt uses the
// correctly rounded core-math routine. Last bits may therefore differ.
// Porting the twelve routines would take about 2000 lines (pow.rs alone 624).
// Instead this package promises fixture tolerances, not equal bits:
// k * eps * |oracle|, k >= 16 (64 for Colebrook), exceeds a few ulp.
// For float32, each math function computes in float64 and rounds once to T.
func is32[T Float]() bool {
	delta := float64(0x1p-52)
	return T(1+delta) == 1
}

func epsilon[T Float]() T {
	if is32[T]() {
		return fromF64[T](0x1p-23)
	}
	return fromF64[T](0x1p-52)
}

func fromF64[T Float](v float64) T { return T(v) }
func isFinite[T Float](v T) bool   { return finite(v) }
func fabs[T Float](x T) T          { return T(math.Abs(float64(x))) }
func sqrt[T Float](x T) T          { return T(math.Sqrt(float64(x))) }
func cbrt[T Float](x T) T          { return T(math.Cbrt(float64(x))) }
func ln[T Float](x T) T            { return T(math.Log(float64(x))) }
func ln1p[T Float](x T) T          { return T(math.Log1p(float64(x))) }
func log10[T Float](x T) T         { return T(math.Log10(float64(x))) }
func exp[T Float](x T) T           { return T(math.Exp(float64(x))) }
func powf[T Float](x, y T) T       { return T(math.Pow(float64(x), float64(y))) }
