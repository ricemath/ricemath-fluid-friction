# C API

> **Scope.** PLAN.md (scope of release 0.1) lists other languages and the Python package as later work, outside the 0.1 core crate. This binding is an extra layer over the core contract and is not part of the 0.1 scope statement; PLAN.md is unchanged. Inputs are dimensionless (`re`, `ed = roughness / diameter`). For `f32` each item rounds separately: expect a relative error of a few `f32::EPSILON`, and large `re` or `ed` can overflow or underflow, which the core reports as an error.

`capi/` provides static, shared, and Rust libraries that delegate to the core without formulas or mutable global state.

## Status

| Part | Work | Status |
|---|---|---|
| 1 | Status helpers and 30 two-input functions in both precisions | done |
| 2 | Single-input functions, dispatcher, methods, pressure drop | done |
| 3 | Header and C smoke test | done |
| 4 | C tests of every function | done |
| 5 | Fixture replay and thread test | done |
| 6 | Complete documentation and example | done |

## Build and link

Build the static and shared libraries from the repository root:

```sh
cargo build --release -p ricemath-fluid-friction-capi
```

On Linux, compile and link a C99 program with the static library:

```sh
cc -std=c99 -I capi/include prog.c target/release/libricemath_fluid_friction_capi.a -ldl -lpthread -lm -o prog
./prog
```

Or link with the shared library and set its search path when running:

```sh
cc -std=c99 -I capi/include prog.c -L target/release -lricemath_fluid_friction_capi -lm -o prog
LD_LIBRARY_PATH=target/release ./prog
```

Replace `prog.c` with `capi/examples/example.c` to run the example below.
The library is not published; build it from this repository.

## Header

The hand-written C99 header is `capi/include/ricemath_fluid_friction.h`.
Functions use `rm_friction_<function>` for f64 and append `_f32` for f32.
Inputs are passed by value in the order of the Rust function; value functions
write their result through the last parameter, `out`.

## Status codes

| Name | Value | Meaning |
|---|---|---|
| `RM_FRICTION_OK` (`ok`) | 0 | Success; output written |
| `RM_FRICTION_INVALID_INPUT` (`invalid_input`) | 1 | Invalid input; higher bytes may give its position |
| `RM_FRICTION_NO_VALUE` (`no_value`) | 2 | Core could not produce a value |
| `RM_FRICTION_NULL_POINTER` (`null_pointer`) | 3 | Null output pointer |
| `RM_FRICTION_PANIC` (`panic`) | 4 | An unwinding panic was caught |
| `RM_FRICTION_UNKNOWN_ERROR` (`unknown_error`) | 5 | Core error variant unknown to this boundary |
| `RM_FRICTION_UNKNOWN_METHOD` (`unknown_method`) | 6 | Unsupported method number |

Each value function takes its output pointer last. Success writes once; errors leave it untouched. The pointer must be null or aligned and writable for one value. Null returns 3 without calling the core. Invalid input encodes `1 + 256 * (k + 1)` for zero-based parameter position `k`, or 1 for an unknown name: `re` gives 257 and `ed` gives 513. Helpers return the low-byte kind, position (-1 if absent), static nul-terminated name (`unknown` for unknown kinds), and core version text. Unwinding panics return 4; `panic=abort` builds terminate on panic. The library allocates nothing.

## Functions

There are 38 value functions, each with an f64 and f32 export, and seven helpers
(83 exports in total). The table lists f64 names: `rm_friction_<Rust function>`.
Append `_f32` for the corresponding float inputs and `float *out`; the f64 form
uses `double` and `double *out`. Both return an `int32_t` status. The explicit
method argument remains `int32_t` in both precisions. Rust names below are in
`ricemath_fluid_friction`.

`re` is the Reynolds number and `ed` is relative roughness (roughness / diameter).
Friction functions return the dimensionless Darcy friction factor. Pressure
functions use SI units: `m` mass flow in kg/s, `rho` density in kg/m^3, `mu`
dynamic viscosity in Pa s, `d` diameter, `l` length and `roughness` in m,
`v` velocity in m/s, and pressure drop in Pa. `fd` is a Darcy friction factor.

| C name | Inputs in order (including output pointer) | Rust function |
|---|---|---|
| `rm_friction_colebrook` | `re, ed, out` | `colebrook` |
| `rm_friction_clamond` | `re, ed, out` | `clamond` |
| `rm_friction_moody` | `re, ed, out` | `moody` |
| `rm_friction_alshul_1952` | `re, ed, out` | `alshul_1952` |
| `rm_friction_wood_1966` | `re, ed, out` | `wood_1966` |
| `rm_friction_churchill_1973` | `re, ed, out` | `churchill_1973` |
| `rm_friction_eck_1973` | `re, ed, out` | `eck_1973` |
| `rm_friction_jain_1976` | `re, ed, out` | `jain_1976` |
| `rm_friction_swamee_jain_1976` | `re, ed, out` | `swamee_jain_1976` |
| `rm_friction_churchill_1977` | `re, ed, out` | `churchill_1977` |
| `rm_friction_chen_1979` | `re, ed, out` | `chen_1979` |
| `rm_friction_round_1980` | `re, ed, out` | `round_1980` |
| `rm_friction_shacham_1980` | `re, ed, out` | `shacham_1980` |
| `rm_friction_barr_1981` | `re, ed, out` | `barr_1981` |
| `rm_friction_zigrang_sylvester_1` | `re, ed, out` | `zigrang_sylvester_1` |
| `rm_friction_zigrang_sylvester_2` | `re, ed, out` | `zigrang_sylvester_2` |
| `rm_friction_haaland` | `re, ed, out` | `haaland` |
| `rm_friction_serghides_1` | `re, ed, out` | `serghides_1` |
| `rm_friction_serghides_2` | `re, ed, out` | `serghides_2` |
| `rm_friction_tsal_1989` | `re, ed, out` | `tsal_1989` |
| `rm_friction_manadilli_1997` | `re, ed, out` | `manadilli_1997` |
| `rm_friction_romeo_2002` | `re, ed, out` | `romeo_2002` |
| `rm_friction_sonnad_goudar_2006` | `re, ed, out` | `sonnad_goudar_2006` |
| `rm_friction_rao_kumar_2007` | `re, ed, out` | `rao_kumar_2007` |
| `rm_friction_buzzelli_2008` | `re, ed, out` | `buzzelli_2008` |
| `rm_friction_avci_karagoz_2009` | `re, ed, out` | `avci_karagoz_2009` |
| `rm_friction_papaevangelo_2010` | `re, ed, out` | `papaevangelo_2010` |
| `rm_friction_brkic_2011_1` | `re, ed, out` | `brkic_2011_1` |
| `rm_friction_brkic_2011_2` | `re, ed, out` | `brkic_2011_2` |
| `rm_friction_fang_2011` | `re, ed, out` | `fang_2011` |
| `rm_friction_laminar` | `re, out` | `laminar` |
| `rm_friction_blasius` | `re, out` | `blasius` |
| `rm_friction_prandtl_von_karman_nikuradse` | `re, out` | `prandtl_von_karman_nikuradse` |
| `rm_friction_von_karman` | `ed, out` | `von_karman` |
| `rm_friction_friction_factor` | `re, ed, out` | `friction_factor` |
| `rm_friction_friction_factor_with` | `method, re, ed, out` | `friction_factor_with` |
| `rm_friction_darcy_weisbach` | `fd, l, d, rho, v, out` | `darcy_weisbach` |
| `rm_friction_one_phase_dp` | `m, rho, mu, d, roughness, l, out` | `one_phase_dp` |

The seven helpers return their values directly, without an output pointer:

| C name | Inputs | Return |
|---|---|---|
| `rm_friction_status_kind` | `int32_t status` | `int32_t` low-byte kind |
| `rm_friction_status_input` | `int32_t status` | `int32_t` input position, or -1 |
| `rm_friction_status_name` | `int32_t status` | `const char *` kind name, or `"unknown"` |
| `rm_friction_version` | none | `const char *` core version |
| `rm_friction_method_count` | none | `int32_t` method count |
| `rm_friction_method_name` | `int32_t method` | `const char *` method name |
| `rm_friction_laminar_transition_pipe` | none | `double` transition Reynolds number |

`rm_friction_friction_factor` selects laminar flow below `re = 2040`, otherwise
Clamond. Below `re = 2040`, `rm_friction_friction_factor_with` returns the laminar
value for every supported method. Direct correlation calls evaluate their named
formula; see `spec/` for their domains and stated ranges.

## Rules

Calls have no global state and no allocation, so they may run at the same time
on any threads. A core panic that unwinds is caught at the boundary (status 4);
it does not cross into C. A build with `panic=abort` terminates on panic.
Returned strings are static, nul-terminated, and must not be freed or modified.
The reason text of a Rust `Error` is not given to C: the status gives the kind
and, when known, the position of the invalid input. A `no_std` build of the
C library for microcontrollers is not made yet.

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

The offline `tools/gate.sh` builds the release C library, runs the C99 smoke
and exported-function tests, checks the header as C++11, and compiles the example
with both static and shared linking. Each example run must match the expected
output below exactly. C checks are skipped if `cc` is unavailable; the C++ header
check is skipped if `c++` is unavailable. Rust fixture replay and thread tests
run as part of the workspace tests.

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

## Example

Source: [capi/examples/example.c](../capi/examples/example.c). It prints two
friction results, all method names and results, a pressure drop, and an input
error. The gate compares both linked versions with this block.

<!-- expected output of capi/examples/example.c -->
```text
0.0185138660774716
0.0182651
laminar 0.00064
colebrook 0.0185138660775
clamond 0.0185138660775
blasius 0.017792479529
prandtl_von_karman_nikuradse 0.0179897730843
von_karman 0.0119797970833
moody 0.0180918566681
alshul_1952 0.0183829978257
wood_1966 0.0215875705601
churchill_1973 0.0184670869448
eck_1973 0.0177566697349
jain_1976 0.0184365603127
swamee_jain_1976 0.0184524244319
churchill_1977 0.0184626245663
chen_1979 0.0185528175075
round_1980 0.0183147539124
shacham_1980 0.018606412151
barr_1981 0.0184983603278
zigrang_sylvester_1 0.018646892426
zigrang_sylvester_2 0.0185002131236
haaland 0.0182650530148
serghides_1 0.0185135898318
serghides_2 0.0184863775607
tsal_1989 0.0183829978257
manadilli_1997 0.0185696464972
romeo_2002 0.0185302912197
sonnad_goudar_2006 0.0185971269898
rao_kumar_2007 0.011977593346
buzzelli_2008 0.0185139484014
avci_karagoz_2009 0.0185705806107
papaevangelo_2010 0.0185251284215
brkic_2011_1 0.0181245587414
brkic_2011_2 0.0186197454107
fang_2011 0.018481390683
63.434473211 Pa
status=257 kind=invalid_input input=0
```
