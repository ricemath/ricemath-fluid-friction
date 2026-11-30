# C API

`capi/` provides static, shared, and Rust libraries that delegate to the core without formulas or mutable global state.

## Status

- Part 1: done — status helpers and 30 `(re, ed)` functions in f64 and f32.
- Part 2: planned — single-input functions, dispatcher, methods, pressure drop.
- Part 3: planned — header and C smoke test.
- Part 4: planned — C tests of every function.
- Part 5: planned — fixture replay and thread test.
- Part 6: planned — complete documentation and example.

## Status codes

Codes: 0 `ok`, 1 `invalid_input`, 2 `no_value`, 3 `null_pointer`, 4 `panic`, 5 `unknown_error`, 6 `unknown_method` (reserved).
Each function takes its output pointer last. Success writes once; errors leave it untouched. The pointer must be null or aligned and writable for one value. Null returns 3 without calling the core. Invalid input encodes `1 + 256 * (k + 1)` for zero-based parameter position `k`, or 1 for an unknown name: `re` gives 257 and `ed` gives 513. Helpers return the low-byte kind, position (-1 if absent), static nul-terminated name (`unknown` for unknown kinds), and core version text. Unwinding panics return 4; `panic=abort` builds terminate on panic. The library allocates nothing.
