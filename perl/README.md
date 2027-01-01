# Math::RiceMath::FluidFriction

This module calculates the Darcy friction factor of pipe flow with more than 30
correlations (Colebrook, Haaland, Swamee-Jain and others). It also calculates
pressure drop. It binds the C library of ricemath-fluid-friction with
FFI::Platypus. Each function has an `_f32` twin for single precision.

## Install

```
cpanm Math::RiceMath::FluidFriction
```

If the registry does not have this version, build it from the source. The module needs the native C library. Download a prebuilt archive from
<https://github.com/ricemath/ricemath-fluid-friction/releases>. Then set
`RICEMATH_FLUID_FRICTION_LIB` to the full path of the library file
(`.so` on Linux, `.dylib` on macOS, `.dll` on Windows).

## Example

```perl
use strict;
use warnings;
use Math::RiceMath::FluidFriction qw(colebrook haaland_f32);

printf "colebrook: %.8f\n", colebrook( 1e5, 1e-4 );
printf "haaland_f32: %.8f\n", haaland_f32( 1e5, 1e-4 );
```

## Method metadata and whole pipe

`method_count` (`method_count()`) returns the number of methods. `method_name` (`method_name($method)`) gives
the name of a zero-based method identifier; invalid identifiers call `croak`.
`pipe_pressure_drop` (`pipe_pressure_drop($volume_flow, $density, $viscosity, $diameter, $roughness, $length, $gravity)`)
returns a hash reference with velocity, Reynolds number, relative roughness,
friction factor, pressure drop, head loss, pressure gradient, pumping power, and
regime (0 laminar, 1 turbulent). Inputs use SI units and must be finite and
positive, except roughness may be zero and must be below diameter. It accepts
plain numbers and throws the scalar functions' typed errors.

## More

See [docs/perl.md](https://github.com/ricemath/ricemath-fluid-friction/blob/HEAD/docs/perl.md).
The licence is MIT OR Apache-2.0.
