# C API

`capi/` provides static, shared, and Rust libraries that delegate to the core without formulas or mutable global state.

## Status

- Part 1: done — status helpers and 30 `(re, ed)` functions in f64 and f32.
- Part 2: done — single-input functions, dispatcher, methods, pressure drop.
- Part 3: done — header and C smoke test.
- Part 4: done — C tests of every function.
- Part 5: done — fixture replay and thread test.
- Part 6: planned — complete documentation and example.

## Header

The hand-written C99 header is `capi/include/ricemath_fluid_friction.h`.
Functions use `rm_friction_<function>` for f64 and append `_f32` for f32.
Inputs are passed by value in the order of the Rust function; value functions
write their result through the last parameter, `out`.

The offline gate runs four C library steps:

- `C library: release build` builds the static library in release mode.
- `C library: C99 smoke test` compiles and links `capi/tests/smoke.c` with strict
  C99 warnings, then runs it. It is skipped when `cc` is unavailable.
- `C library: header is valid C++11` checks the header with strict C++11
  warnings. It is skipped when `c++` is unavailable.
- `C library: C test of every exported function` compiles and runs
  `capi/tests/functions.c` with strict C99 warnings. It is skipped when `cc`
  is unavailable.

## Status codes

Codes: 0 `ok`, 1 `invalid_input`, 2 `no_value`, 3 `null_pointer`, 4 `panic`, 5 `unknown_error`, 6 `unknown_method`.
Each function takes its output pointer last. Success writes once; errors leave it untouched. The pointer must be null or aligned and writable for one value. Null returns 3 without calling the core. Invalid input encodes `1 + 256 * (k + 1)` for zero-based parameter position `k`, or 1 for an unknown name: `re` gives 257 and `ed` gives 513. Helpers return the low-byte kind, position (-1 if absent), static nul-terminated name (`unknown` for unknown kinds), and core version text. Unwinding panics return 4; `panic=abort` builds terminate on panic. The library allocates nothing.

## Methods

Method numbers are stable and independent of the order of `Method::ALL`.
`rm_friction_method_count()` returns 34; `rm_friction_method_name()` returns a static
nul-terminated name, or `"unknown"` for an unsupported number.
The explicit dispatcher checks null output first, then the method number, then core inputs.
Its invalid-input positions are method 0, re 1, ed 2. Pressure functions use their
signature positions; a core input absent from the signature has status 1.
`rm_friction_laminar_transition_pipe()` returns 2040.0.

| Number | Constant | Name |
|---|---|---|
| 0 | `RM_FRICTION_METHOD_LAMINAR` | `laminar` |
| 1 | `RM_FRICTION_METHOD_COLEBROOK` | `colebrook` |
| 2 | `RM_FRICTION_METHOD_CLAMOND` | `clamond` |
| 3 | `RM_FRICTION_METHOD_BLASIUS` | `blasius` |
| 4 | `RM_FRICTION_METHOD_PRANDTL_VON_KARMAN_NIKURADSE` | `prandtl_von_karman_nikuradse` |
| 5 | `RM_FRICTION_METHOD_VON_KARMAN` | `von_karman` |
| 6 | `RM_FRICTION_METHOD_MOODY` | `moody` |
| 7 | `RM_FRICTION_METHOD_ALSHUL_1952` | `alshul_1952` |
| 8 | `RM_FRICTION_METHOD_WOOD_1966` | `wood_1966` |
| 9 | `RM_FRICTION_METHOD_CHURCHILL_1973` | `churchill_1973` |
| 10 | `RM_FRICTION_METHOD_ECK_1973` | `eck_1973` |
| 11 | `RM_FRICTION_METHOD_JAIN_1976` | `jain_1976` |
| 12 | `RM_FRICTION_METHOD_SWAMEE_JAIN_1976` | `swamee_jain_1976` |
| 13 | `RM_FRICTION_METHOD_CHURCHILL_1977` | `churchill_1977` |
| 14 | `RM_FRICTION_METHOD_CHEN_1979` | `chen_1979` |
| 15 | `RM_FRICTION_METHOD_ROUND_1980` | `round_1980` |
| 16 | `RM_FRICTION_METHOD_SHACHAM_1980` | `shacham_1980` |
| 17 | `RM_FRICTION_METHOD_BARR_1981` | `barr_1981` |
| 18 | `RM_FRICTION_METHOD_ZIGRANG_SYLVESTER_1` | `zigrang_sylvester_1` |
| 19 | `RM_FRICTION_METHOD_ZIGRANG_SYLVESTER_2` | `zigrang_sylvester_2` |
| 20 | `RM_FRICTION_METHOD_HAALAND` | `haaland` |
| 21 | `RM_FRICTION_METHOD_SERGHIDES_1` | `serghides_1` |
| 22 | `RM_FRICTION_METHOD_SERGHIDES_2` | `serghides_2` |
| 23 | `RM_FRICTION_METHOD_TSAL_1989` | `tsal_1989` |
| 24 | `RM_FRICTION_METHOD_MANADILLI_1997` | `manadilli_1997` |
| 25 | `RM_FRICTION_METHOD_ROMEO_2002` | `romeo_2002` |
| 26 | `RM_FRICTION_METHOD_SONNAD_GOUDAR_2006` | `sonnad_goudar_2006` |
| 27 | `RM_FRICTION_METHOD_RAO_KUMAR_2007` | `rao_kumar_2007` |
| 28 | `RM_FRICTION_METHOD_BUZZELLI_2008` | `buzzelli_2008` |
| 29 | `RM_FRICTION_METHOD_AVCI_KARAGOZ_2009` | `avci_karagoz_2009` |
| 30 | `RM_FRICTION_METHOD_PAPAEVANGELO_2010` | `papaevangelo_2010` |
| 31 | `RM_FRICTION_METHOD_BRKIC_2011_1` | `brkic_2011_1` |
| 32 | `RM_FRICTION_METHOD_BRKIC_2011_2` | `brkic_2011_2` |
| 33 | `RM_FRICTION_METHOD_FANG_2011` | `fang_2011` |

## Tests

`capi/tests/smoke.c` checks representative values, dispatcher agreement, an
encoded input error, a null output, and library metadata. It provides a short
check that a C caller can compile, link, and use the static library.

`capi/tests/functions.c` calls all 83 exports through typed header declarations.
It checks both precisions, all 34 method numbers and names, dispatcher equality,
laminar dispatch, pressure values, error codes, and preservation of outputs on errors.
A successful run prints:

```text
c functions: 541 checks passed, 83 functions called
```

## Proof of equal bits

`capi/tests/replay.rs` replays all 4472 f64 and 4470 f32 friction rows and
all 129 rows in each pressure fixture through the exported C functions and
the Rust core. It requires equal status codes and result bits, preserves an
output marker on errors, and checks the fixture oracle with its recorded
`k * epsilon * |oracle|` tolerance. Every method row also checks the explicit
dispatcher by method name. Each of the 35 friction functions is checked with
all invalid inputs for its parameters, including NaN and infinity.
The replay makes **9407 f64** and **9403 f32** C value calls.

`capi/tests/threads.rs` records 7220 sequential calls across all methods,
Colebrook, f32 Clamond, and pressure drop. Four scoped threads each repeat
that grid 20 times from different start indices, comparing every status and
result bit to the baseline (577600 concurrent calls).
