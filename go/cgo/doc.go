// Package frictioncgo calls Rust through its C library and retains the Rust bits.
// It needs cgo and the capi/ static library; pure Go fluidfriction is the default.
//
// This package is for tests in a clone of this repository. First build the C
// library from the repository root with
// `cargo build --release -p ricemath-fluid-friction-capi`.
// Then run `go test -tags ricemath_capi ./cgo/...` from go/.
// This package does not work from the module cache.
package frictioncgo
