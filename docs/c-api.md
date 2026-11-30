# C API

The `capi/` workspace member builds static, shared, and Rust libraries, delegating to the core.
## Status

- Part 1: done — status helpers and 30 `(re, ed)` functions in f64 and f32.
- Part 2: planned — single-input functions, dispatcher, methods, pressure drop.
- Part 3: planned — header and C smoke test.
- Part 4: planned — C tests of every function.
- Part 5: planned — fixture replay and thread test.
- Part 6: planned — complete documentation and example.

## Status codes

| Code | Name | Meaning |
|---|---|---|
| 0 | ok | Output written exactly once. |
| 1 | invalid_input | Invalid input, optionally encoding its position. |
| 2 | no_value | Core formula has no value. |
| 3 | null_pointer | Null output; core is not called. |
| 4 | panic | An unwinding panic was caught. |
| 5 | unknown_error | Unknown core error variant. |
| 6 | unknown_method | Reserved for method dispatch. |

Each function returns an i32 status and takes its output pointer last; nonzero statuses write nothing.
The pointer must be null or aligned and writable for one value. Invalid input encodes
`1 + 256 * (k + 1)` for zero-based parameter position `k`, or 1 for an unknown name:
`re` gives 257 and `ed` gives 513. Helpers return the low-byte kind, position (-1 if absent),
a static nul-terminated name (`unknown` for unknown kinds), and the core version string.
Unwinding panics are caught; `panic=abort` builds terminate on panic. No mutable global state or allocation.
