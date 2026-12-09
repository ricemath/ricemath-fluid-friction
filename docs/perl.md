# Perl

> **Scope.** PLAN.md (scope of release 0.1) lists other languages and the Python package as later work, outside the 0.1 core crate. This binding is an extra layer over the core contract and is not part of the 0.1 scope statement; PLAN.md is unchanged. Inputs are dimensionless (`re`, `ed = roughness / diameter`). For `f32` each item rounds separately: expect a relative error of a few `f32::EPSILON`, and large `re` or `ed` can overflow or underflow, which the core reports as an error.

## Status

`Math::RiceMath::FluidFriction` version 0.1.1 is not on CPAN. The distribution
lives in `perl/`; nothing is published by the gate.

## Why this route

The binding uses FFI::Platypus 2.00 or newer to call the shared
[C library](c-api.md). Calculations run in the Rust core. The binding adds no
formulas and needs no Perl XS compilation. A compatible shared library must
be supplied separately; it is not bundled in the Perl tarball. FFI::Platypus
is the only runtime dependency beyond Perl's standard library.

## Setup

Use Perl 5.20 or newer and install FFI::Platypus 2.00 or newer. Building the
native library requires Rust and Cargo. From the repository root:

```sh
cargo build --offline --locked -j 2 --release -p ricemath-fluid-friction-capi
perl -Iperl/lib perl/examples/example.pl
```

`-Iperl/lib` makes the module available without installation. Loading it does
not load the native library; the first calculation does. The loader first
uses an existing file named by `RICEMATH_FLUID_FRICTION_LIB`, then falls back
to `target/release/libricemath_fluid_friction_capi.so` relative to the checkout
(`.dylib` on macOS). Set an absolute path before the first call to select
another build:

```sh
RICEMATH_FLUID_FRICTION_LIB=/path/to/libricemath_fluid_friction_capi.so perl -Iperl/lib perl/examples/example.pl
```

If neither path exists, the call throws `LibraryNotFound`. An existing but
unloadable library produces an FFI loader error. The current default loader
supports the `.so` and macOS `.dylib` names.

To install from an unpacked distribution outside the checkout, run
`perl Makefile.PL` and `make install` there, using your chosen local Perl
installation prefix. After installation, omit `-Iperl/lib` and set
`RICEMATH_FLUID_FRICTION_LIB` to the separately supplied shared library.

## API

Nothing is exported by default. Import selected names with
`use Math::RiceMath::FluidFriction qw(colebrook haaland_f32);`, or use the
`:all` export tag. Every function returns one Perl numeric scalar or throws.
Unsuffixed functions calculate in f64; `_f32` functions round inputs to f32
and return the single-precision result as a Perl number. The `method`
argument remains an integer in both variants. Use a Perl build with at least
binary64 numeric precision to preserve all f64 result bits.

`re` is Reynolds number and `ed` is roughness / diameter, both dimensionless.
All friction results are Darcy factors, not Fanning factors. Pressure inputs
use SI units: `fd` is a Darcy factor, `l`, `d` and `roughness` are in m,
`rho` is in kg/m³, `v` is in m/s, `m` is in kg/s, and `mu` is in Pa·s.

| f64 function | f32 function | Arguments in order | Result |
|---|---|---|---|
| `colebrook` | `colebrook_f32` | `re, ed` | Darcy factor (dimensionless) |
| `moody` | `moody_f32` | `re, ed` | Darcy factor (dimensionless) |
| `alshul_1952` | `alshul_1952_f32` | `re, ed` | Darcy factor (dimensionless) |
| `wood_1966` | `wood_1966_f32` | `re, ed` | Darcy factor (dimensionless) |
| `churchill_1973` | `churchill_1973_f32` | `re, ed` | Darcy factor (dimensionless) |
| `eck_1973` | `eck_1973_f32` | `re, ed` | Darcy factor (dimensionless) |
| `jain_1976` | `jain_1976_f32` | `re, ed` | Darcy factor (dimensionless) |
| `swamee_jain_1976` | `swamee_jain_1976_f32` | `re, ed` | Darcy factor (dimensionless) |
| `churchill_1977` | `churchill_1977_f32` | `re, ed` | Darcy factor (dimensionless) |
| `chen_1979` | `chen_1979_f32` | `re, ed` | Darcy factor (dimensionless) |
| `round_1980` | `round_1980_f32` | `re, ed` | Darcy factor (dimensionless) |
| `shacham_1980` | `shacham_1980_f32` | `re, ed` | Darcy factor (dimensionless) |
| `barr_1981` | `barr_1981_f32` | `re, ed` | Darcy factor (dimensionless) |
| `zigrang_sylvester_1` | `zigrang_sylvester_1_f32` | `re, ed` | Darcy factor (dimensionless) |
| `zigrang_sylvester_2` | `zigrang_sylvester_2_f32` | `re, ed` | Darcy factor (dimensionless) |
| `haaland` | `haaland_f32` | `re, ed` | Darcy factor (dimensionless) |
| `serghides_1` | `serghides_1_f32` | `re, ed` | Darcy factor (dimensionless) |
| `serghides_2` | `serghides_2_f32` | `re, ed` | Darcy factor (dimensionless) |
| `tsal_1989` | `tsal_1989_f32` | `re, ed` | Darcy factor (dimensionless) |
| `manadilli_1997` | `manadilli_1997_f32` | `re, ed` | Darcy factor (dimensionless) |
| `romeo_2002` | `romeo_2002_f32` | `re, ed` | Darcy factor (dimensionless) |
| `sonnad_goudar_2006` | `sonnad_goudar_2006_f32` | `re, ed` | Darcy factor (dimensionless) |
| `rao_kumar_2007` | `rao_kumar_2007_f32` | `re, ed` | Darcy factor (dimensionless) |
| `buzzelli_2008` | `buzzelli_2008_f32` | `re, ed` | Darcy factor (dimensionless) |
| `avci_karagoz_2009` | `avci_karagoz_2009_f32` | `re, ed` | Darcy factor (dimensionless) |
| `papaevangelo_2010` | `papaevangelo_2010_f32` | `re, ed` | Darcy factor (dimensionless) |
| `brkic_2011_1` | `brkic_2011_1_f32` | `re, ed` | Darcy factor (dimensionless) |
| `brkic_2011_2` | `brkic_2011_2_f32` | `re, ed` | Darcy factor (dimensionless) |
| `fang_2011` | `fang_2011_f32` | `re, ed` | Darcy factor (dimensionless) |
| `laminar` | `laminar_f32` | `re` | Darcy factor (dimensionless) |
| `clamond` | `clamond_f32` | `re, ed` | Darcy factor (dimensionless) |
| `blasius` | `blasius_f32` | `re` | Darcy factor (dimensionless) |
| `prandtl_von_karman_nikuradse` | `prandtl_von_karman_nikuradse_f32` | `re` | Darcy factor (dimensionless) |
| `von_karman` | `von_karman_f32` | `ed` | Darcy factor (dimensionless) |
| `friction_factor` | `friction_factor_f32` | `re, ed` | Darcy factor (dimensionless) |
| `friction_factor_with` | `friction_factor_with_f32` | `method, re, ed` | Darcy factor (dimensionless) |
| `darcy_weisbach` | `darcy_weisbach_f32` | `fd, l, d, rho, v` | Pressure drop (Pa) |
| `one_phase_dp` | `one_phase_dp_f32` | `m, rho, mu, d, roughness, l` | Pressure drop (Pa) |

`re` must be finite and positive; `ed` must be finite and nonnegative.
Pressure inputs must be finite and positive, except `v` and `roughness` may
be zero. A zero velocity gives `NoValue`. Correlations evaluate their own
formulas without enforcing their stated empirical ranges; see [specs](../spec/).
`von_karman(0)` gives `NoValue`.

`friction_factor` selects laminar flow below `re = 2040`, otherwise Clamond.
`friction_factor_with` also selects laminar below 2040; otherwise it uses the
selected method. It accepts the stable C method numbers 0 through 33, such as
0 for laminar, 1 for Colebrook, 2 for Clamond, and 33 for Fang. The complete
mapping is in [C API methods](c-api.md#methods).
`darcy_weisbach` uses the supplied factor; `one_phase_dp` derives Reynolds
number and uses the default dispatcher.

## Errors

Catch calculation errors with `eval`, save `$@` immediately, and check the
object with `->isa`, as in the example. Each subclass below has the prefix
`Math::RiceMath::FluidFriction::Error::` and inherits from
`Math::RiceMath::FluidFriction::Error`.

| Subclass | Native kind | Meaning |
|---|---|---|
| `InvalidInput` | 1 | Nonfinite or out-of-domain input |
| `NoValue` | 2 | Formula gives no positive finite result |
| `NullPointer` | 3 | Native output pointer is null |
| `Panic` | 4 | Native panic caught at the C boundary |
| `UnknownError` | 5 | Unknown native error |
| `UnknownMethod` | 6 | Unsupported dispatcher method number |
| `LibraryNotFound` | none | Neither selected nor default library file exists |

Calculation error accessors are `status` (complete native integer), `kind`
(low byte), `kind_name` (such as `invalid_input`), and `position` (zero-based
input position, or -1 if unknown). `field` and `reason` are available but
are undef for native calculation errors in this binding. `LibraryNotFound`
has a `reason`; absent fields are undef. `message` and stringification give
the error text. For example, `colebrook(-1, 1e-4)` reports status 257,
kind 1, and position 0. Wrong argument counts croak with text rather than
a typed calculation error. Invalid native method numbers give `UnknownMethod`.

## Lint and tests

Run `tools/gate.sh` from the repository root. Its Perl steps are:

- `perl -Iperl/lib -c` for every `.pm`, `.t`, `.pl` and `Makefile.PL`, plus
  `podchecker -warnings -warnings` for module POD.
- `perlcritic --profile perl/.perlcriticrc` at severity 3.
- `perltidy --profile=perl/.perltidyrc -st` compared with each source file.
- Build the release C library and generate native fixture results with the
  Rust `fixture_results` example, then `prove -I perl/lib -r perl/t` with
  `RICEMATH_FLUID_FRICTION_LIB` and `RICEMATH_FLUID_FRICTION_RESULTS` set.

Tests require Test2::V0. No dependency is installed by the gate. A necessary
lint exception uses `## no critic (Policy::Name) -- reason`, naming the
specific policy and explaining why it applies.

`perl/t/20-docs.t` checks every export name, exact example source, and each
output line against this document, reporting the output line number on a
mismatch. `perl/t/21-dist.t` copies the distribution into a temporary directory
outside the checkout, runs `perl Makefile.PL`, `make distcheck` and `make dist`,
and checks that the tarball contains the example and both tests. It skips
with a reason if `make` is missing and removes its temporary directory on
exit. It never runs packaging commands in the checkout. The existing replay
tests check native bits and error fields using the gate's generated results.

## Example

Source: [perl/examples/example.pl](../perl/examples/example.pl). Run from the
repository root using the Setup command. Five calls cover laminar flow,
Colebrook, an explicit f32 correlation, method dispatch, and pressure drop;
the final call catches an invalid input. Output uses fixed decimal formatting.

```perl
package main;

use strict;
use warnings;
use Carp                          qw(croak);
use Math::RiceMath::FluidFriction qw(
    laminar colebrook haaland_f32 friction_factor_with one_phase_dp
);

printf "laminar: %.8f\n",            laminar(1000);
printf "colebrook: %.8f\n",          colebrook( 1e5, 1e-4 );
printf "haaland_f32: %.8f\n",        haaland_f32( 1e5, 1e-4 );
printf "selected clamond: %.8f\n",   friction_factor_with( 2, 1e5, 1e-4 );
printf "pressure drop (Pa): %.8f\n", one_phase_dp( 10, 1000, 1e-5, 0.1, 0, 1 );

my $success = eval { colebrook( -1, 1e-4 ); 1 };
if ( !$success ) {
    my $error = $@;
    if ( ref $error && $error->isa('Math::RiceMath::FluidFriction::Error::InvalidInput') ) {
        printf "caught: %s at input %d (status %d)\n", $error->kind_name, $error->position,
            $error->status;
    }
    else {
        croak $error;
    }
}

1;
```

<!-- expected output of perl/examples/example.pl -->
```text
laminar: 0.06400000
colebrook: 0.01851387
haaland_f32: 0.01826506
selected clamond: 0.01851387
pressure drop (Pa): 63.43447321
caught: invalid_input at input 0 (status 257)
```
