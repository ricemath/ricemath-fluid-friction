# C API

The `ricemath-fluid-friction-capi` workspace member provides static, shared, and Rust libraries.
It delegates to the core crate without formulas, allocation, or mutable global state.

## Status

- Part 1: done — status helpers and 30 `(re, ed)` functions in f64 and f32.
- Part 2: planned — single-input functions, dispatcher, methods, and pressure drop.
- Part 3: planned — header and C smoke test.
- Part 4: planned — C tests of every function.
- Part 5: planned — fixture replay and thread test.
- Part 6: planned — complete documentation and example.

## Status codes

| Code | Name | Meaning |
|---|---|---|
| 0 | ok | Output written exactly once. |
| 1 | invalid_input | Invalid input; higher bytes identify its position when known. |
| 2 | no_value | Core formula has no value for the inputs. |
| 3 | null_pointer | Null output pointer; core is not called. |
| 4 | panic | An unwinding panic was caught. |
| 5 | unknown_error | Core error variant unknown to this boundary version. |
| 6 | unknown_method | Reserved for method dispatch. |

Each function returns an `i32` status and takes its output pointer last. Every nonzero
status leaves the output untouched. The pointer must be null or aligned and writable
for one value. Invalid input encodes `1 + 256 * (k + 1)` for zero-based parameter position
`k`, or 1 when the name is unknown: `re` gives 257 and `ed` gives 513.
The status helpers extract the low-byte kind, input position (-1 if absent), and a static
nul-terminated name. Unknown kinds return `unknown`. The version helper returns the
core version as a static nul-terminated string.

An unwinding panic cannot cross the C boundary; a build with `panic=abort` terminates
on panic. The reviewed production paths in `input.rs`, `colebrook.rs`, and `lambert.rs`
contain no input-triggered panic operations; floating-point domain failures return errors.
