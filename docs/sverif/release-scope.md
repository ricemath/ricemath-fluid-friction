# Binding and release scope

PLAN.md describes the historical scope of the initial Rust release. Its deferral of
Python and other languages does not describe the interfaces currently in this checkout.
The C, wasm, pure Go, cgo, ctypes and pyo3 bindings now exist and have their own build
and replay checks. A declaration alone does not establish numerical or target coverage.

The Rust and C uncertainty interfaces return a gradient; the wasm JavaScript wrapper
returns a record with value, stdDev and gradient. Python's public uncertain-input
interface reconstructs a duck-typed uncertainty object, does not return the gradient,
and explicitly rejects uncertain laminar duct products. Pure Go's uncertainty interface
is float64 only. Accordingly, fresh scalar and duct results are checked in both types;
C and wasm uncertainty records are checked against native bits, and Go uncertainty
values and derivatives against the independent oracle in float64. A float32 Go
uncertainty record and Python gradient records are not promised or counted as covered.

The Go port uses standard-library math rather than Rust libm. Its numerical contract
is the O/X tolerance, not equality of result bits with Rust on every platform. The C,
wasm and Python scalar bindings call Rust and can compare result bits directly.

The focused tests exercise the host C/ctypes and Go builds and wasm under Node.
Other target triples and the separately built pyo3 wheel are not verified by that
focused run; the existing merge gate retains those checks and reports unavailable
checks explicitly. No target is claimed tested because its declarations compile.
