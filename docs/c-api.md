# C API, for C

**Languages:** [Rust](https://github.com/ricemath/ricemath-fluid-friction/blob/main/README.md) | [Go](https://github.com/ricemath/ricemath-fluid-friction/blob/main/go/README.md) | [Python](https://github.com/ricemath/ricemath-fluid-friction/blob/main/python/README.md) | [JavaScript and TypeScript](https://github.com/ricemath/ricemath-fluid-friction/blob/main/wasm/js/README.md) | [C](https://github.com/ricemath/ricemath-fluid-friction/blob/main/docs/c-api.md) | [R](https://github.com/ricemath/ricemath-fluid-friction/blob/main/r/README.md) | [Perl](https://github.com/ricemath/ricemath-fluid-friction/blob/main/docs/perl.md) | [Java](https://github.com/ricemath/ricemath-fluid-friction/blob/main/java/README.md) | [Ada](https://github.com/ricemath/ricemath-fluid-friction/blob/main/docs/ada.md) | [Kotlin](https://github.com/ricemath/ricemath-fluid-friction/blob/main/kotlin/README.md) | [Fortran](https://github.com/ricemath/ricemath-fluid-friction/blob/main/fortran/README.md) | [MATLAB and Octave](https://github.com/ricemath/ricemath-fluid-friction/blob/main/docs/matlab.md) | [C# and .NET](https://github.com/ricemath/ricemath-fluid-friction/blob/main/csharp/README.md) | [Excel](https://github.com/ricemath/ricemath-fluid-friction/blob/main/docs/excel.md) | [PHP](https://github.com/ricemath/ricemath-fluid-friction/blob/main/php/README.md) | [Swift](https://github.com/ricemath/ricemath-fluid-friction/blob/main/swift/README.md) | [Visual Basic](https://github.com/ricemath/ricemath-fluid-friction/blob/main/vb/README.md) | [COBOL](https://github.com/ricemath/ricemath-fluid-friction/blob/main/cobol/README.md)

Water, oil and air rub against the wall of a pipe when they flow. This rubbing wastes some of the push that moves the fluid. This library tells you how strong the rubbing is. It gives you one number, the *friction factor*. It can also turn that number into a *pressure drop*, which is the pressure that the fluid loses along the pipe. An engineer who sizes a pump, a plumber who picks a pipe size, and a student who does homework can all use it. For example, you can ask: "Water flows at 10 kg every second in a smooth pipe that is 0.1 m wide and 1 m long. How much pressure does it lose?" The answer is about 63.4 Pa.

## Install

There is no registry install command for this C library. Build it from a checkout:

```sh
cargo build --release -p ricemath-fluid-friction-capi
```

- It needs the Rust toolchain (`cargo`) and a C99 compiler. It is built and tested on Linux with `cc`.
- The build makes a static library (`target/release/libricemath_fluid_friction_capi.a`) and a shared library (`target/release/libricemath_fluid_friction_capi.so`).
- Include line: `#include "ricemath_fluid_friction.h"`. The header is `capi/include/ricemath_fluid_friction.h`.
- The header also works in C++ (it is checked as C++11).

Compile and link a C99 program with the static library on Linux:

```sh
cc -std=c99 -I capi/include prog.c target/release/libricemath_fluid_friction_capi.a -ldl -lpthread -lm -o prog
./prog
```

To use the shared library, link with `-L target/release -lricemath_fluid_friction_capi -lm`. Set `LD_LIBRARY_PATH=target/release` when you run the program.

The library names itself, not its build folder: on Linux its SONAME is `libricemath_fluid_friction_capi.so`, and on macOS its install name is `@rpath/libricemath_fluid_friction_capi.dylib`. A program finds it through an rpath or a standard folder, not through the build folder.

## Prebuilt archives

Download archives from the [GitHub Releases page](https://github.com/ricemath/ricemath-fluid-friction/releases).
The workflow builds archives for these targets:

| Target | System | Archive |
|---|---|---|
| `x86_64-unknown-linux-gnu` | Linux, x86-64, glibc | `.tar.gz` |
| `aarch64-unknown-linux-gnu` | Linux, Arm64, glibc | `.tar.gz` |
| `x86_64-apple-darwin` | macOS, Intel | `.tar.gz` |
| `aarch64-apple-darwin` | macOS, Apple silicon | `.tar.gz` |
| `x86_64-pc-windows-msvc` | Windows, x86-64, MSVC | `.zip` |
| `aarch64-pc-windows-msvc` | Windows, Arm64, MSVC | `.zip` |

Every archive above is a normal archive: it runs on every processor of its system. Use it unless you know you need a processor level.
The Linux x86-64 and Windows x86-64 targets also have archives for a fixed processor level. The name has the level at the end, for example `ricemath-fluid-friction-capi-<version>-x86_64-unknown-linux-gnu-x86-64-v3`.

| Archive | Level | Use |
|---|---|---|
| Normal (recommended) | baseline x86-64 | Any processor. |
| `...-<target>-x86-64-v3` | x86-64-v3 (AVX2, BMI2, FMA, F16C, LZCNT, MOVBE) | Processors from about 2015 on. |
| `...-<target>-x86-64-v4` | x86-64-v4 (AVX-512 F, BW, CD, DQ, VL) | Processors with AVX-512. |

The level archives are built without fused multiply-add, so a result has the same bits as the normal archive. The release checks this with a replay on a runner that has the level. If the runner has no AVX-512, the release text says `<target> x86-64-v4: built and not run`.

To see the level of a Linux processor, run `/lib64/ld-linux-x86-64.so.2 --help`. The list at the end shows lines such as `x86-64-v3 (supported, searched)`.
A program stops on a processor below the level of its archive. Use the normal archive when you are not sure.

The name is `ricemath-fluid-friction-capi-<version>-<target>.tar.gz`. Windows uses `ricemath-fluid-friction-capi-<version>-<target>.zip`.
Each archive has a folder with the same name, without the archive extension. It contains the C99 header in `include/` and the libraries in `lib/`.
It also contains `LICENSE-MIT`, `LICENSE-APACHE`, and `NOTICE`. Windows includes the DLL and its import library.
It also includes the static library if the build produces it.

Download `SHA256SUMS.txt` and all ten archives into one folder. Run this command in that folder before you extract an archive:

```sh
sha256sum -c SHA256SUMS.txt
```

Each file must show `OK`. A tag push with `v<version>` or `c-v<version>` attaches the archives to a release. A manual workflow run builds workflow artifacts only.

## Quick start

A program that gets a result:

```c
#include "ricemath_fluid_friction.h"
#include <stdio.h>

int main(void)
{
    double value = 0.0;
    int32_t status = rm_friction_colebrook(1e5, 1e-4, &value);
    if (status != RM_FRICTION_OK) {
        return 1;
    }
    printf("%.15g\n", value);
    return 0;
}
```

Prints:

```text
0.0185138660774716
```

A program that shows an error:

```c
#include "ricemath_fluid_friction.h"
#include <stdio.h>

int main(void)
{
    double value = 0.0;
    int32_t status = rm_friction_colebrook(-1.0, 1e-4, &value);
    printf("status=%d kind=%s input=%d\n", (int)status,
           rm_friction_status_name(status), (int)rm_friction_status_input(status));
    return 0;
}
```

Prints:

```text
status=257 kind=invalid_input input=0
```

## Functions

Each friction or pressure function returns an `int32_t` status. It writes the result through the last parameter, `out`.
Check the status before you use `*out`.
Each example below is the body of a `main` function that has `double out`, `float out32` and `int32_t status`, with the header and `<stdio.h>` included.

| Function | What it does |
|---|---|
| [`laminar`](#laminar) | Tells you the friction factor for slow, smooth flow. |
| [`colebrook`](#colebrook) | Tells you the friction factor for swirling flow in a pipe with a rough wall, from the standard Colebrook equation. |
| [`clamond`](#clamond) | Tells you the friction factor for swirling flow. |
| [`blasius`](#blasius) | Tells you the friction factor for swirling flow in a smooth pipe, with a simple formula. |
| [`prandtl_von_karman_nikuradse`](#prandtl_von_karman_nikuradse) | Tells you the friction factor for swirling flow in a perfectly smooth pipe, from a well known equation. |
| [`von_karman`](#von_karman) | Tells you the friction factor for a very rough pipe when the flow is extremely fast. |
| [`moody`](#moody) | Tells you the friction factor for swirling flow in a rough pipe, with the formula of Moody (1947). You need it when you want to compare this formula with others, or to repeat a published result. |
| [`alshul_1952`](#alshul_1952) | Tells you the friction factor for swirling flow in a rough pipe, with the formula of Alshul (1952). You need it when you want to compare this formula with others, or to repeat a published result. |
| [`wood_1966`](#wood_1966) | Tells you the friction factor for swirling flow in a rough pipe, with the formula of Wood (1966). You need it when you want to compare this formula with others, or to repeat a published result. |
| [`churchill_1973`](#churchill_1973) | Tells you the friction factor for swirling flow in a rough pipe, with the formula of Churchill (1973). You need it when you want to compare this formula with others, or to repeat a published result. |
| [`eck_1973`](#eck_1973) | Tells you the friction factor for swirling flow in a rough pipe, with the formula of Eck (1973). You need it when you want to compare this formula with others, or to repeat a published result. |
| [`jain_1976`](#jain_1976) | Tells you the friction factor for swirling flow in a rough pipe, with the formula of Jain (1976). You need it when you want to compare this formula with others, or to repeat a published result. |
| [`swamee_jain_1976`](#swamee_jain_1976) | Tells you the friction factor for swirling flow in a rough pipe, with the formula of Swamee and Jain (1976). You need it when you want to compare this formula with others, or to repeat a published result. |
| [`churchill_1977`](#churchill_1977) | Tells you the friction factor for swirling flow in a rough pipe, with the formula of Churchill (1977). You need it when you want to compare this formula with others, or to repeat a published result. |
| [`chen_1979`](#chen_1979) | Tells you the friction factor for swirling flow in a rough pipe, with the formula of Chen (1979). You need it when you want to compare this formula with others, or to repeat a published result. |
| [`round_1980`](#round_1980) | Tells you the friction factor for swirling flow in a rough pipe, with the formula of Round (1980). You need it when you want to compare this formula with others, or to repeat a published result. |
| [`shacham_1980`](#shacham_1980) | Tells you the friction factor for swirling flow in a rough pipe, with the formula of Shacham (1980). You need it when you want to compare this formula with others, or to repeat a published result. |
| [`barr_1981`](#barr_1981) | Tells you the friction factor for swirling flow in a rough pipe, with the formula of Barr (1981). You need it when you want to compare this formula with others, or to repeat a published result. |
| [`zigrang_sylvester_1`](#zigrang_sylvester_1) | Tells you the friction factor for swirling flow in a rough pipe, with the formula of Zigrang and Sylvester (1982), first formula. |
| [`zigrang_sylvester_2`](#zigrang_sylvester_2) | Tells you the friction factor for swirling flow in a rough pipe, with the formula of Zigrang and Sylvester (1982), second formula. |
| [`haaland`](#haaland) | Tells you the friction factor for swirling flow in a rough pipe, with the formula of Haaland (1983). You need it when you want to compare this formula with others, or to repeat a published result. |
| [`serghides_1`](#serghides_1) | Tells you the friction factor for swirling flow in a rough pipe, with the formula of Serghides (1984), first formula. |
| [`serghides_2`](#serghides_2) | Tells you the friction factor for swirling flow in a rough pipe, with the formula of Serghides (1984), second formula. |
| [`tsal_1989`](#tsal_1989) | Tells you the friction factor for swirling flow in a rough pipe, with the formula of Tsal (1989). You need it when you want to compare this formula with others, or to repeat a published result. |
| [`manadilli_1997`](#manadilli_1997) | Tells you the friction factor for swirling flow in a rough pipe, with the formula of Manadilli (1997). You need it when you want to compare this formula with others, or to repeat a published result. |
| [`romeo_2002`](#romeo_2002) | Tells you the friction factor for swirling flow in a rough pipe, with the formula of Romeo (2002). You need it when you want to compare this formula with others, or to repeat a published result. |
| [`sonnad_goudar_2006`](#sonnad_goudar_2006) | Tells you the friction factor for swirling flow in a rough pipe, with the formula of Sonnad and Goudar (2006). You need it when you want to compare this formula with others, or to repeat a published result. |
| [`rao_kumar_2007`](#rao_kumar_2007) | Tells you the friction factor for swirling flow in a rough pipe, with the formula of Rao and Kumar (2007). You need it when you want to compare this formula with others, or to repeat a published result. |
| [`buzzelli_2008`](#buzzelli_2008) | Tells you the friction factor for swirling flow in a rough pipe, with the formula of Buzzelli (2008). You need it when you want to compare this formula with others, or to repeat a published result. |
| [`avci_karagoz_2009`](#avci_karagoz_2009) | Tells you the friction factor for swirling flow in a rough pipe, with the formula of Avci and Karagoz (2009). You need it when you want to compare this formula with others, or to repeat a published result. |
| [`papaevangelo_2010`](#papaevangelo_2010) | Tells you the friction factor for swirling flow in a rough pipe, with the formula of Papaevangelo (2010). You need it when you want to compare this formula with others, or to repeat a published result. |
| [`brkic_2011_1`](#brkic_2011_1) | Tells you the friction factor for swirling flow in a rough pipe, with the formula of Brkic (2011), first formula. |
| [`brkic_2011_2`](#brkic_2011_2) | Tells you the friction factor for swirling flow in a rough pipe, with the formula of Brkic (2011), second formula. |
| [`fang_2011`](#fang_2011) | Tells you the friction factor for swirling flow in a rough pipe, with the formula of Fang (2011). You need it when you want to compare this formula with others, or to repeat a published result. |
| [`friction_factor`](#friction_factor) | Tells you the friction factor when you do not care which formula is used. |
| [`friction_factor_with`](#friction_factor_with) | Tells you the friction factor with the method that you pick. |
| [`darcy_weisbach`](#darcy_weisbach) | Tells you how much pressure the fluid loses along a pipe, when you already know the friction factor and the speed. |
| [`one_phase_dp`](#one_phase_dp) | Tells you how much pressure a single liquid or gas loses along a round pipe, when you know how much flows and what the fluid is. |
| [`pipe_pressure_drop`](#pipe_pressure_drop) | Gives you the whole answer for a full straight round pipe in one call: speed, Reynolds number, friction factor, pressure drop, head loss and pumping power. This function is in Rust, C, WebAssembly and Python now. |

Helper functions return their value directly:

| Call | Returns | In plain words |
|---|---|---|
| `int32_t rm_friction_status_kind(int32_t status)` | the low byte of a status (the kind) | Tells you which kind of error a status is. |
| `int32_t rm_friction_status_input(int32_t status)` | the position of the invalid input (0 is the first parameter), or -1 | Tells you which input was wrong. |
| `const char *rm_friction_status_name(int32_t status)` | the kind name, or `"unknown"` | Gives a text for a status. |
| `const char *rm_friction_version(void)` | the version of the core | Tells you the version of the library. |
| `int32_t rm_friction_method_count(void)` | the number of methods (34) | Tells you how many methods exist. |
| `const char *rm_friction_method_name(int32_t method)` | the method name, or `"unknown"` | Gives the name of a method number. |
| `double rm_friction_laminar_transition_pipe(void)` | 2040.0 | Gives the Reynolds number below which the dispatchers use laminar flow. |

Returned strings are static and end with a nul byte. Do not free them and do not change them.

### `laminar`

**In plain words:** Tells you the friction factor for slow, smooth flow. You need it when the Reynolds number is below about 2040.

- **Call:** double precision, then single precision (the `_f32` form takes `float` in place of `double`):
  ```c
  int32_t rm_friction_laminar(double re, double *out);
  int32_t rm_friction_laminar_f32(float re, float *out);
  ```

**Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `re` | `double` (`float` for `_f32`) | none | the Reynolds number | a finite number greater than 0. |
| `out` | `double *` (`float *` for `_f32`) | same as the result | where the result goes | may be null (the status is then `RM_FRICTION_NULL_POINTER` and nothing is written); if not null, aligned and writable for one value |

- **Result:** `int32_t` status. The value goes to `*out`, unit none. Success writes `*out` once. An error leaves `*out` as it was. The Darcy friction factor, a number with no unit, greater than 0.
- **Errors:** `re` is not a finite number or is 0 or less (status `RM_FRICTION_INVALID_INPUT`, 1 plus the input position). It also fails when the formula gives no positive finite number (status `RM_FRICTION_NO_VALUE`). A null `out` gives `RM_FRICTION_NULL_POINTER`; pass the address of a variable. Read the position with `rm_friction_status_input`.
- **Example:**

```c
status = rm_friction_laminar(1500.0, &out);
printf("status=%d value=%.9g\n", (int)status, out);
status = rm_friction_laminar_f32(1500.0f, &out32);
printf("status=%d value=%.9g\n", (int)status, (double)out32);
```

Prints:

```text
status=0 value=0.0426666667
status=0 value=0.0426666662
```

- **Method:** It divides 64 by the Reynolds number.

### `colebrook`

**In plain words:** Tells you the friction factor for swirling flow in a pipe with a rough wall, from the standard Colebrook equation. Use it when you want the exact answer and not an estimate.

- **Call:** double precision, then single precision (the `_f32` form takes `float` in place of `double`):
  ```c
  int32_t rm_friction_colebrook(double re, double ed, double *out);
  int32_t rm_friction_colebrook_f32(float re, float ed, float *out);
  ```

**Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `re` | `double` (`float` for `_f32`) | none | the Reynolds number | a finite number greater than 0. |
| `ed` | `double` (`float` for `_f32`) | none | the relative roughness (roughness divided by diameter) | a finite number of 0 or more. |
| `out` | `double *` (`float *` for `_f32`) | same as the result | where the result goes | may be null (the status is then `RM_FRICTION_NULL_POINTER` and nothing is written); if not null, aligned and writable for one value |

- **Result:** `int32_t` status. The value goes to `*out`, unit none. Success writes `*out` once. An error leaves `*out` as it was. The Darcy friction factor, a number with no unit, greater than 0.
- **Errors:** `re` or `ed` is not a finite number, `re` is 0 or less, or `ed` is less than 0 (status `RM_FRICTION_INVALID_INPUT`, 1 plus the input position). It also fails when the formula gives no positive finite number (status `RM_FRICTION_NO_VALUE`). A null `out` gives `RM_FRICTION_NULL_POINTER`; pass the address of a variable. Read the position with `rm_friction_status_input`.
- **Example:**

```c
status = rm_friction_colebrook(1e5, 1e-4, &out);
printf("status=%d value=%.9g\n", (int)status, out);
status = rm_friction_colebrook_f32(1e5f, 1e-4f, &out32);
printf("status=%d value=%.9g\n", (int)status, (double)out32);
```

Prints:

```text
status=0 value=0.0185138661
status=0 value=0.0185138658
```

- **Method:** It solves the Colebrook equation with the Lambert W function.

### `clamond`

**In plain words:** Tells you the friction factor for swirling flow. It is almost as exact as `colebrook` and it is faster. It is the best choice for most work.

- **Call:** double precision, then single precision (the `_f32` form takes `float` in place of `double`):
  ```c
  int32_t rm_friction_clamond(double re, double ed, double *out);
  int32_t rm_friction_clamond_f32(float re, float ed, float *out);
  ```

**Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `re` | `double` (`float` for `_f32`) | none | the Reynolds number | a finite number greater than 0. |
| `ed` | `double` (`float` for `_f32`) | none | the relative roughness (roughness divided by diameter) | a finite number of 0 or more. |
| `out` | `double *` (`float *` for `_f32`) | same as the result | where the result goes | may be null (the status is then `RM_FRICTION_NULL_POINTER` and nothing is written); if not null, aligned and writable for one value |

- **Result:** `int32_t` status. The value goes to `*out`, unit none. Success writes `*out` once. An error leaves `*out` as it was. The Darcy friction factor, a number with no unit, greater than 0.
- **Errors:** `re` or `ed` is not a finite number, `re` is 0 or less, or `ed` is less than 0 (status `RM_FRICTION_INVALID_INPUT`, 1 plus the input position). It also fails when the formula gives no positive finite number (status `RM_FRICTION_NO_VALUE`). A null `out` gives `RM_FRICTION_NULL_POINTER`; pass the address of a variable. Read the position with `rm_friction_status_input`.
- **Example:**

```c
status = rm_friction_clamond(1e5, 1e-4, &out);
printf("status=%d value=%.9g\n", (int)status, out);
status = rm_friction_clamond_f32(1e5f, 1e-4f, &out32);
printf("status=%d value=%.9g\n", (int)status, (double)out32);
```

Prints:

```text
status=0 value=0.0185138661
status=0 value=0.0185138639
```

- **Method:** It solves the Colebrook equation with a short, fast series of steps (the method of Clamond).

### `blasius`

**In plain words:** Tells you the friction factor for swirling flow in a smooth pipe, with a simple formula. Use it when the wall is very smooth.

- **Call:** double precision, then single precision (the `_f32` form takes `float` in place of `double`):
  ```c
  int32_t rm_friction_blasius(double re, double *out);
  int32_t rm_friction_blasius_f32(float re, float *out);
  ```

**Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `re` | `double` (`float` for `_f32`) | none | the Reynolds number | a finite number greater than 0. The formula was made for 3000 to 200000. |
| `out` | `double *` (`float *` for `_f32`) | same as the result | where the result goes | may be null (the status is then `RM_FRICTION_NULL_POINTER` and nothing is written); if not null, aligned and writable for one value |

- **Result:** `int32_t` status. The value goes to `*out`, unit none. Success writes `*out` once. An error leaves `*out` as it was. The Darcy friction factor, a number with no unit, greater than 0. It ignores the roughness.
- **Errors:** `re` is not a finite number or is 0 or less (status `RM_FRICTION_INVALID_INPUT`, 1 plus the input position). It also fails when the formula gives no positive finite number (status `RM_FRICTION_NO_VALUE`). A null `out` gives `RM_FRICTION_NULL_POINTER`; pass the address of a variable. Read the position with `rm_friction_status_input`.
- **Example:**

```c
status = rm_friction_blasius(1e5, &out);
printf("status=%d value=%.9g\n", (int)status, out);
status = rm_friction_blasius_f32(1e5f, &out32);
printf("status=%d value=%.9g\n", (int)status, (double)out32);
```

Prints:

```text
status=0 value=0.0177924795
status=0 value=0.0177924801
```

- **Method:** It divides 0.3164 by the fourth root of the Reynolds number.

### `prandtl_von_karman_nikuradse`

**In plain words:** Tells you the friction factor for swirling flow in a perfectly smooth pipe, from a well known equation. Use it when you need a smooth-pipe value that is more exact than `blasius`.

- **Call:** double precision, then single precision (the `_f32` form takes `float` in place of `double`):
  ```c
  int32_t rm_friction_prandtl_von_karman_nikuradse(double re, double *out);
  int32_t rm_friction_prandtl_von_karman_nikuradse_f32(float re, float *out);
  ```

**Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `re` | `double` (`float` for `_f32`) | none | the Reynolds number | a finite number greater than 0. |
| `out` | `double *` (`float *` for `_f32`) | same as the result | where the result goes | may be null (the status is then `RM_FRICTION_NULL_POINTER` and nothing is written); if not null, aligned and writable for one value |

- **Result:** `int32_t` status. The value goes to `*out`, unit none. Success writes `*out` once. An error leaves `*out` as it was. The Darcy friction factor, a number with no unit, greater than 0. It ignores the roughness.
- **Errors:** `re` is not a finite number or is 0 or less (status `RM_FRICTION_INVALID_INPUT`, 1 plus the input position). It also fails when the formula gives no positive finite number (status `RM_FRICTION_NO_VALUE`). A null `out` gives `RM_FRICTION_NULL_POINTER`; pass the address of a variable. Read the position with `rm_friction_status_input`.
- **Example:**

```c
status = rm_friction_prandtl_von_karman_nikuradse(1e5, &out);
printf("status=%d value=%.9g\n", (int)status, out);
status = rm_friction_prandtl_von_karman_nikuradse_f32(1e5f, &out32);
printf("status=%d value=%.9g\n", (int)status, (double)out32);
```

Prints:

```text
status=0 value=0.0179897731
status=0 value=0.0179897733
```

- **Method:** It solves the Prandtl-von Karman-Nikuradse equation with the Lambert W function.

### `von_karman`

**In plain words:** Tells you the friction factor for a very rough pipe when the flow is extremely fast. At that point only the roughness matters, and the speed does not.

- **Call:** double precision, then single precision (the `_f32` form takes `float` in place of `double`):
  ```c
  int32_t rm_friction_von_karman(double ed, double *out);
  int32_t rm_friction_von_karman_f32(float ed, float *out);
  ```

**Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `ed` | `double` (`float` for `_f32`) | none | the relative roughness (roughness divided by diameter) | a finite number of 0 or more. The value 0 gives no result. |
| `out` | `double *` (`float *` for `_f32`) | same as the result | where the result goes | may be null (the status is then `RM_FRICTION_NULL_POINTER` and nothing is written); if not null, aligned and writable for one value |

- **Result:** `int32_t` status. The value goes to `*out`, unit none. Success writes `*out` once. An error leaves `*out` as it was. The Darcy friction factor, a number with no unit, greater than 0.
- **Errors:** `ed` is not a finite number or is less than 0 (status `RM_FRICTION_INVALID_INPUT`, 1 plus the input position). It also fails when the formula gives no positive finite number, for example when `ed` is 0 (status `RM_FRICTION_NO_VALUE`). A null `out` gives `RM_FRICTION_NULL_POINTER`; pass the address of a variable. Read the position with `rm_friction_status_input`.
- **Example:**

```c
status = rm_friction_von_karman(1e-4, &out);
printf("status=%d value=%.9g\n", (int)status, out);
status = rm_friction_von_karman_f32(1e-4f, &out32);
printf("status=%d value=%.9g\n", (int)status, (double)out32);
```

Prints:

```text
status=0 value=0.0119797971
status=0 value=0.0119797979
```

- **Method:** It uses the von Karman equation, which depends only on the relative roughness.

### `moody`

**In plain words:** Tells you the friction factor for swirling flow in a rough pipe, with the formula of Moody (1947). You need it when you want to compare this formula with others, or to repeat a published result.

- **Call:** double precision, then single precision (the `_f32` form takes `float` in place of `double`):
  ```c
  int32_t rm_friction_moody(double re, double ed, double *out);
  int32_t rm_friction_moody_f32(float re, float ed, float *out);
  ```

**Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `re` | `double` (`float` for `_f32`) | none | the Reynolds number | a finite number greater than 0. Best range: 4000 to 100 million; roughness 0 to below 0.01. |
| `ed` | `double` (`float` for `_f32`) | none | the relative roughness (roughness divided by diameter) | a finite number of 0 or more. |
| `out` | `double *` (`float *` for `_f32`) | same as the result | where the result goes | may be null (the status is then `RM_FRICTION_NULL_POINTER` and nothing is written); if not null, aligned and writable for one value |

- **Result:** `int32_t` status. The value goes to `*out`, unit none. Success writes `*out` once. An error leaves `*out` as it was. The Darcy friction factor, a number with no unit, greater than 0.
- **Errors:** `re` or `ed` is not a finite number, `re` is 0 or less, or `ed` is less than 0 (status `RM_FRICTION_INVALID_INPUT`, 1 plus the input position). It also fails when the formula gives no positive finite number (status `RM_FRICTION_NO_VALUE`). A null `out` gives `RM_FRICTION_NULL_POINTER`; pass the address of a variable. Read the position with `rm_friction_status_input`.
- **Example:**

```c
status = rm_friction_moody(1e5, 1e-4, &out);
printf("status=%d value=%.9g\n", (int)status, out);
status = rm_friction_moody_f32(1e5f, 1e-4f, &out32);
printf("status=%d value=%.9g\n", (int)status, (double)out32);
```

Prints:

```text
status=0 value=0.0180918567
status=0 value=0.0180918556
```

- **Method:** It uses the formula of Moody (1947), written as one expression.

### `alshul_1952`

**In plain words:** Tells you the friction factor for swirling flow in a rough pipe, with the formula of Alshul (1952). You need it when you want to compare this formula with others, or to repeat a published result.

- **Call:** double precision, then single precision (the `_f32` form takes `float` in place of `double`):
  ```c
  int32_t rm_friction_alshul_1952(double re, double ed, double *out);
  int32_t rm_friction_alshul_1952_f32(float re, float ed, float *out);
  ```

**Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `re` | `double` (`float` for `_f32`) | none | the Reynolds number | a finite number greater than 0. The author gave no range. |
| `ed` | `double` (`float` for `_f32`) | none | the relative roughness (roughness divided by diameter) | a finite number of 0 or more. |
| `out` | `double *` (`float *` for `_f32`) | same as the result | where the result goes | may be null (the status is then `RM_FRICTION_NULL_POINTER` and nothing is written); if not null, aligned and writable for one value |

- **Result:** `int32_t` status. The value goes to `*out`, unit none. Success writes `*out` once. An error leaves `*out` as it was. The Darcy friction factor, a number with no unit, greater than 0.
- **Errors:** `re` or `ed` is not a finite number, `re` is 0 or less, or `ed` is less than 0 (status `RM_FRICTION_INVALID_INPUT`, 1 plus the input position). It also fails when the formula gives no positive finite number (status `RM_FRICTION_NO_VALUE`). A null `out` gives `RM_FRICTION_NULL_POINTER`; pass the address of a variable. Read the position with `rm_friction_status_input`.
- **Example:**

```c
status = rm_friction_alshul_1952(1e5, 1e-4, &out);
printf("status=%d value=%.9g\n", (int)status, out);
status = rm_friction_alshul_1952_f32(1e5f, 1e-4f, &out32);
printf("status=%d value=%.9g\n", (int)status, (double)out32);
```

Prints:

```text
status=0 value=0.0183829978
status=0 value=0.0183829982
```

- **Method:** It uses the formula of Alshul (1952), written as one expression.

### `wood_1966`

**In plain words:** Tells you the friction factor for swirling flow in a rough pipe, with the formula of Wood (1966). You need it when you want to compare this formula with others, or to repeat a published result.

- **Call:** double precision, then single precision (the `_f32` form takes `float` in place of `double`):
  ```c
  int32_t rm_friction_wood_1966(double re, double ed, double *out);
  int32_t rm_friction_wood_1966_f32(float re, float ed, float *out);
  ```

**Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `re` | `double` (`float` for `_f32`) | none | the Reynolds number | a finite number greater than 0. Best range: 4000 to 50 million; roughness 0.00001 to 0.04. |
| `ed` | `double` (`float` for `_f32`) | none | the relative roughness (roughness divided by diameter) | a finite number of 0 or more. |
| `out` | `double *` (`float *` for `_f32`) | same as the result | where the result goes | may be null (the status is then `RM_FRICTION_NULL_POINTER` and nothing is written); if not null, aligned and writable for one value |

- **Result:** `int32_t` status. The value goes to `*out`, unit none. Success writes `*out` once. An error leaves `*out` as it was. The Darcy friction factor, a number with no unit, greater than 0.
- **Errors:** `re` or `ed` is not a finite number, `re` is 0 or less, or `ed` is less than 0 (status `RM_FRICTION_INVALID_INPUT`, 1 plus the input position). It also fails when the formula gives no positive finite number (status `RM_FRICTION_NO_VALUE`). A null `out` gives `RM_FRICTION_NULL_POINTER`; pass the address of a variable. Read the position with `rm_friction_status_input`.
- **Example:**

```c
status = rm_friction_wood_1966(1e5, 1e-4, &out);
printf("status=%d value=%.9g\n", (int)status, out);
status = rm_friction_wood_1966_f32(1e5f, 1e-4f, &out32);
printf("status=%d value=%.9g\n", (int)status, (double)out32);
```

Prints:

```text
status=0 value=0.0215875706
status=0 value=0.0215875693
```

- **Method:** It uses the formula of Wood (1966), written as one expression.

### `churchill_1973`

**In plain words:** Tells you the friction factor for swirling flow in a rough pipe, with the formula of Churchill (1973). You need it when you want to compare this formula with others, or to repeat a published result.

- **Call:** double precision, then single precision (the `_f32` form takes `float` in place of `double`):
  ```c
  int32_t rm_friction_churchill_1973(double re, double ed, double *out);
  int32_t rm_friction_churchill_1973_f32(float re, float ed, float *out);
  ```

**Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `re` | `double` (`float` for `_f32`) | none | the Reynolds number | a finite number greater than 0. The author gave no range. |
| `ed` | `double` (`float` for `_f32`) | none | the relative roughness (roughness divided by diameter) | a finite number of 0 or more. |
| `out` | `double *` (`float *` for `_f32`) | same as the result | where the result goes | may be null (the status is then `RM_FRICTION_NULL_POINTER` and nothing is written); if not null, aligned and writable for one value |

- **Result:** `int32_t` status. The value goes to `*out`, unit none. Success writes `*out` once. An error leaves `*out` as it was. The Darcy friction factor, a number with no unit, greater than 0.
- **Errors:** `re` or `ed` is not a finite number, `re` is 0 or less, or `ed` is less than 0 (status `RM_FRICTION_INVALID_INPUT`, 1 plus the input position). It also fails when the formula gives no positive finite number (status `RM_FRICTION_NO_VALUE`). A null `out` gives `RM_FRICTION_NULL_POINTER`; pass the address of a variable. Read the position with `rm_friction_status_input`.
- **Example:**

```c
status = rm_friction_churchill_1973(1e5, 1e-4, &out);
printf("status=%d value=%.9g\n", (int)status, out);
status = rm_friction_churchill_1973_f32(1e5f, 1e-4f, &out32);
printf("status=%d value=%.9g\n", (int)status, (double)out32);
```

Prints:

```text
status=0 value=0.0184670869
status=0 value=0.0184670854
```

- **Method:** It uses the formula of Churchill (1973), written as one expression.

### `eck_1973`

**In plain words:** Tells you the friction factor for swirling flow in a rough pipe, with the formula of Eck (1973). You need it when you want to compare this formula with others, or to repeat a published result.

- **Call:** double precision, then single precision (the `_f32` form takes `float` in place of `double`):
  ```c
  int32_t rm_friction_eck_1973(double re, double ed, double *out);
  int32_t rm_friction_eck_1973_f32(float re, float ed, float *out);
  ```

**Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `re` | `double` (`float` for `_f32`) | none | the Reynolds number | a finite number greater than 0. The author gave no range. |
| `ed` | `double` (`float` for `_f32`) | none | the relative roughness (roughness divided by diameter) | a finite number of 0 or more. |
| `out` | `double *` (`float *` for `_f32`) | same as the result | where the result goes | may be null (the status is then `RM_FRICTION_NULL_POINTER` and nothing is written); if not null, aligned and writable for one value |

- **Result:** `int32_t` status. The value goes to `*out`, unit none. Success writes `*out` once. An error leaves `*out` as it was. The Darcy friction factor, a number with no unit, greater than 0.
- **Errors:** `re` or `ed` is not a finite number, `re` is 0 or less, or `ed` is less than 0 (status `RM_FRICTION_INVALID_INPUT`, 1 plus the input position). It also fails when the formula gives no positive finite number (status `RM_FRICTION_NO_VALUE`). A null `out` gives `RM_FRICTION_NULL_POINTER`; pass the address of a variable. Read the position with `rm_friction_status_input`.
- **Example:**

```c
status = rm_friction_eck_1973(1e5, 1e-4, &out);
printf("status=%d value=%.9g\n", (int)status, out);
status = rm_friction_eck_1973_f32(1e5f, 1e-4f, &out32);
printf("status=%d value=%.9g\n", (int)status, (double)out32);
```

Prints:

```text
status=0 value=0.0177566697
status=0 value=0.0177566689
```

- **Method:** It uses the formula of Eck (1973), written as one expression.

### `jain_1976`

**In plain words:** Tells you the friction factor for swirling flow in a rough pipe, with the formula of Jain (1976). You need it when you want to compare this formula with others, or to repeat a published result.

- **Call:** double precision, then single precision (the `_f32` form takes `float` in place of `double`):
  ```c
  int32_t rm_friction_jain_1976(double re, double ed, double *out);
  int32_t rm_friction_jain_1976_f32(float re, float ed, float *out);
  ```

**Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `re` | `double` (`float` for `_f32`) | none | the Reynolds number | a finite number greater than 0. Best range: 5000 to 10 million; roughness 0.00004 to 0.05. |
| `ed` | `double` (`float` for `_f32`) | none | the relative roughness (roughness divided by diameter) | a finite number of 0 or more. |
| `out` | `double *` (`float *` for `_f32`) | same as the result | where the result goes | may be null (the status is then `RM_FRICTION_NULL_POINTER` and nothing is written); if not null, aligned and writable for one value |

- **Result:** `int32_t` status. The value goes to `*out`, unit none. Success writes `*out` once. An error leaves `*out` as it was. The Darcy friction factor, a number with no unit, greater than 0.
- **Errors:** `re` or `ed` is not a finite number, `re` is 0 or less, or `ed` is less than 0 (status `RM_FRICTION_INVALID_INPUT`, 1 plus the input position). It also fails when the formula gives no positive finite number (status `RM_FRICTION_NO_VALUE`). A null `out` gives `RM_FRICTION_NULL_POINTER`; pass the address of a variable. Read the position with `rm_friction_status_input`.
- **Example:**

```c
status = rm_friction_jain_1976(1e5, 1e-4, &out);
printf("status=%d value=%.9g\n", (int)status, out);
status = rm_friction_jain_1976_f32(1e5f, 1e-4f, &out32);
printf("status=%d value=%.9g\n", (int)status, (double)out32);
```

Prints:

```text
status=0 value=0.0184365603
status=0 value=0.0184365623
```

- **Method:** It uses the formula of Jain (1976), written as one expression.

### `swamee_jain_1976`

**In plain words:** Tells you the friction factor for swirling flow in a rough pipe, with the formula of Swamee and Jain (1976). You need it when you want to compare this formula with others, or to repeat a published result.

- **Call:** double precision, then single precision (the `_f32` form takes `float` in place of `double`):
  ```c
  int32_t rm_friction_swamee_jain_1976(double re, double ed, double *out);
  int32_t rm_friction_swamee_jain_1976_f32(float re, float ed, float *out);
  ```

**Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `re` | `double` (`float` for `_f32`) | none | the Reynolds number | a finite number greater than 0. Best range: 5000 to 100 million; roughness 0.000001 to 0.05. |
| `ed` | `double` (`float` for `_f32`) | none | the relative roughness (roughness divided by diameter) | a finite number of 0 or more. |
| `out` | `double *` (`float *` for `_f32`) | same as the result | where the result goes | may be null (the status is then `RM_FRICTION_NULL_POINTER` and nothing is written); if not null, aligned and writable for one value |

- **Result:** `int32_t` status. The value goes to `*out`, unit none. Success writes `*out` once. An error leaves `*out` as it was. The Darcy friction factor, a number with no unit, greater than 0.
- **Errors:** `re` or `ed` is not a finite number, `re` is 0 or less, or `ed` is less than 0 (status `RM_FRICTION_INVALID_INPUT`, 1 plus the input position). It also fails when the formula gives no positive finite number (status `RM_FRICTION_NO_VALUE`). A null `out` gives `RM_FRICTION_NULL_POINTER`; pass the address of a variable. Read the position with `rm_friction_status_input`.
- **Example:**

```c
status = rm_friction_swamee_jain_1976(1e5, 1e-4, &out);
printf("status=%d value=%.9g\n", (int)status, out);
status = rm_friction_swamee_jain_1976_f32(1e5f, 1e-4f, &out32);
printf("status=%d value=%.9g\n", (int)status, (double)out32);
```

Prints:

```text
status=0 value=0.0184524244
status=0 value=0.0184524246
```

- **Method:** It uses the formula of Swamee and Jain (1976), written as one expression.

### `churchill_1977`

**In plain words:** Tells you the friction factor for swirling flow in a rough pipe, with the formula of Churchill (1977). You need it when you want to compare this formula with others, or to repeat a published result.

- **Call:** double precision, then single precision (the `_f32` form takes `float` in place of `double`):
  ```c
  int32_t rm_friction_churchill_1977(double re, double ed, double *out);
  int32_t rm_friction_churchill_1977_f32(float re, float ed, float *out);
  ```

**Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `re` | `double` (`float` for `_f32`) | none | the Reynolds number | a finite number greater than 0. The author gave no range. |
| `ed` | `double` (`float` for `_f32`) | none | the relative roughness (roughness divided by diameter) | a finite number of 0 or more. |
| `out` | `double *` (`float *` for `_f32`) | same as the result | where the result goes | may be null (the status is then `RM_FRICTION_NULL_POINTER` and nothing is written); if not null, aligned and writable for one value |

- **Result:** `int32_t` status. The value goes to `*out`, unit none. Success writes `*out` once. An error leaves `*out` as it was. The Darcy friction factor, a number with no unit, greater than 0.
- **Errors:** `re` or `ed` is not a finite number, `re` is 0 or less, or `ed` is less than 0 (status `RM_FRICTION_INVALID_INPUT`, 1 plus the input position). It also fails when the formula gives no positive finite number (status `RM_FRICTION_NO_VALUE`). A null `out` gives `RM_FRICTION_NULL_POINTER`; pass the address of a variable. Read the position with `rm_friction_status_input`.
- **Example:**

```c
status = rm_friction_churchill_1977(1e5, 1e-4, &out);
printf("status=%d value=%.9g\n", (int)status, out);
status = rm_friction_churchill_1977_f32(1e5f, 1e-4f, &out32);
printf("status=%d value=%.9g\n", (int)status, (double)out32);
```

Prints:

```text
status=0 value=0.0184626246
status=0 value=0.0184626244
```

- **Method:** It uses the formula of Churchill (1977), written as one expression.

### `chen_1979`

**In plain words:** Tells you the friction factor for swirling flow in a rough pipe, with the formula of Chen (1979). You need it when you want to compare this formula with others, or to repeat a published result.

- **Call:** double precision, then single precision (the `_f32` form takes `float` in place of `double`):
  ```c
  int32_t rm_friction_chen_1979(double re, double ed, double *out);
  int32_t rm_friction_chen_1979_f32(float re, float ed, float *out);
  ```

**Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `re` | `double` (`float` for `_f32`) | none | the Reynolds number | a finite number greater than 0. Best range: 4000 to 400 million; roughness 0.0000001 to 0.05. |
| `ed` | `double` (`float` for `_f32`) | none | the relative roughness (roughness divided by diameter) | a finite number of 0 or more. |
| `out` | `double *` (`float *` for `_f32`) | same as the result | where the result goes | may be null (the status is then `RM_FRICTION_NULL_POINTER` and nothing is written); if not null, aligned and writable for one value |

- **Result:** `int32_t` status. The value goes to `*out`, unit none. Success writes `*out` once. An error leaves `*out` as it was. The Darcy friction factor, a number with no unit, greater than 0.
- **Errors:** `re` or `ed` is not a finite number, `re` is 0 or less, or `ed` is less than 0 (status `RM_FRICTION_INVALID_INPUT`, 1 plus the input position). It also fails when the formula gives no positive finite number (status `RM_FRICTION_NO_VALUE`). A null `out` gives `RM_FRICTION_NULL_POINTER`; pass the address of a variable. Read the position with `rm_friction_status_input`.
- **Example:**

```c
status = rm_friction_chen_1979(1e5, 1e-4, &out);
printf("status=%d value=%.9g\n", (int)status, out);
status = rm_friction_chen_1979_f32(1e5f, 1e-4f, &out32);
printf("status=%d value=%.9g\n", (int)status, (double)out32);
```

Prints:

```text
status=0 value=0.0185528175
status=0 value=0.0185528174
```

- **Method:** It uses the formula of Chen (1979), written as one expression.

### `round_1980`

**In plain words:** Tells you the friction factor for swirling flow in a rough pipe, with the formula of Round (1980). You need it when you want to compare this formula with others, or to repeat a published result.

- **Call:** double precision, then single precision (the `_f32` form takes `float` in place of `double`):
  ```c
  int32_t rm_friction_round_1980(double re, double ed, double *out);
  int32_t rm_friction_round_1980_f32(float re, float ed, float *out);
  ```

**Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `re` | `double` (`float` for `_f32`) | none | the Reynolds number | a finite number greater than 0. Best range: 4000 to 400 million; roughness 0 to 0.05. |
| `ed` | `double` (`float` for `_f32`) | none | the relative roughness (roughness divided by diameter) | a finite number of 0 or more. |
| `out` | `double *` (`float *` for `_f32`) | same as the result | where the result goes | may be null (the status is then `RM_FRICTION_NULL_POINTER` and nothing is written); if not null, aligned and writable for one value |

- **Result:** `int32_t` status. The value goes to `*out`, unit none. Success writes `*out` once. An error leaves `*out` as it was. The Darcy friction factor, a number with no unit, greater than 0.
- **Errors:** `re` or `ed` is not a finite number, `re` is 0 or less, or `ed` is less than 0 (status `RM_FRICTION_INVALID_INPUT`, 1 plus the input position). It also fails when the formula gives no positive finite number (status `RM_FRICTION_NO_VALUE`). A null `out` gives `RM_FRICTION_NULL_POINTER`; pass the address of a variable. Read the position with `rm_friction_status_input`.
- **Example:**

```c
status = rm_friction_round_1980(1e5, 1e-4, &out);
printf("status=%d value=%.9g\n", (int)status, out);
status = rm_friction_round_1980_f32(1e5f, 1e-4f, &out32);
printf("status=%d value=%.9g\n", (int)status, (double)out32);
```

Prints:

```text
status=0 value=0.0183147539
status=0 value=0.0183147565
```

- **Method:** It uses the formula of Round (1980), written as one expression.

### `shacham_1980`

**In plain words:** Tells you the friction factor for swirling flow in a rough pipe, with the formula of Shacham (1980). You need it when you want to compare this formula with others, or to repeat a published result.

- **Call:** double precision, then single precision (the `_f32` form takes `float` in place of `double`):
  ```c
  int32_t rm_friction_shacham_1980(double re, double ed, double *out);
  int32_t rm_friction_shacham_1980_f32(float re, float ed, float *out);
  ```

**Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `re` | `double` (`float` for `_f32`) | none | the Reynolds number | a finite number greater than 0. Best range: 4000 to 400 million. |
| `ed` | `double` (`float` for `_f32`) | none | the relative roughness (roughness divided by diameter) | a finite number of 0 or more. |
| `out` | `double *` (`float *` for `_f32`) | same as the result | where the result goes | may be null (the status is then `RM_FRICTION_NULL_POINTER` and nothing is written); if not null, aligned and writable for one value |

- **Result:** `int32_t` status. The value goes to `*out`, unit none. Success writes `*out` once. An error leaves `*out` as it was. The Darcy friction factor, a number with no unit, greater than 0.
- **Errors:** `re` or `ed` is not a finite number, `re` is 0 or less, or `ed` is less than 0 (status `RM_FRICTION_INVALID_INPUT`, 1 plus the input position). It also fails when the formula gives no positive finite number (status `RM_FRICTION_NO_VALUE`). A null `out` gives `RM_FRICTION_NULL_POINTER`; pass the address of a variable. Read the position with `rm_friction_status_input`.
- **Example:**

```c
status = rm_friction_shacham_1980(1e5, 1e-4, &out);
printf("status=%d value=%.9g\n", (int)status, out);
status = rm_friction_shacham_1980_f32(1e5f, 1e-4f, &out32);
printf("status=%d value=%.9g\n", (int)status, (double)out32);
```

Prints:

```text
status=0 value=0.0186064122
status=0 value=0.0186064113
```

- **Method:** It uses the formula of Shacham (1980), written as one expression.

### `barr_1981`

**In plain words:** Tells you the friction factor for swirling flow in a rough pipe, with the formula of Barr (1981). You need it when you want to compare this formula with others, or to repeat a published result.

- **Call:** double precision, then single precision (the `_f32` form takes `float` in place of `double`):
  ```c
  int32_t rm_friction_barr_1981(double re, double ed, double *out);
  int32_t rm_friction_barr_1981_f32(float re, float ed, float *out);
  ```

**Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `re` | `double` (`float` for `_f32`) | none | the Reynolds number | a finite number greater than 0. The author gave no range. |
| `ed` | `double` (`float` for `_f32`) | none | the relative roughness (roughness divided by diameter) | a finite number of 0 or more. |
| `out` | `double *` (`float *` for `_f32`) | same as the result | where the result goes | may be null (the status is then `RM_FRICTION_NULL_POINTER` and nothing is written); if not null, aligned and writable for one value |

- **Result:** `int32_t` status. The value goes to `*out`, unit none. Success writes `*out` once. An error leaves `*out` as it was. The Darcy friction factor, a number with no unit, greater than 0.
- **Errors:** `re` or `ed` is not a finite number, `re` is 0 or less, or `ed` is less than 0 (status `RM_FRICTION_INVALID_INPUT`, 1 plus the input position). It also fails when the formula gives no positive finite number (status `RM_FRICTION_NO_VALUE`). A null `out` gives `RM_FRICTION_NULL_POINTER`; pass the address of a variable. Read the position with `rm_friction_status_input`.
- **Example:**

```c
status = rm_friction_barr_1981(1e5, 1e-4, &out);
printf("status=%d value=%.9g\n", (int)status, out);
status = rm_friction_barr_1981_f32(1e5f, 1e-4f, &out32);
printf("status=%d value=%.9g\n", (int)status, (double)out32);
```

Prints:

```text
status=0 value=0.0184983603
status=0 value=0.0184983592
```

- **Method:** It uses the formula of Barr (1981), written as one expression.

### `zigrang_sylvester_1`

**In plain words:** Tells you the friction factor for swirling flow in a rough pipe, with the formula of Zigrang and Sylvester (1982), first formula. You need it when you want to compare this formula with others, or to repeat a published result.

- **Call:** double precision, then single precision (the `_f32` form takes `float` in place of `double`):
  ```c
  int32_t rm_friction_zigrang_sylvester_1(double re, double ed, double *out);
  int32_t rm_friction_zigrang_sylvester_1_f32(float re, float ed, float *out);
  ```

**Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `re` | `double` (`float` for `_f32`) | none | the Reynolds number | a finite number greater than 0. Best range: 4000 to 100 million; roughness 0.00004 to 0.05. |
| `ed` | `double` (`float` for `_f32`) | none | the relative roughness (roughness divided by diameter) | a finite number of 0 or more. |
| `out` | `double *` (`float *` for `_f32`) | same as the result | where the result goes | may be null (the status is then `RM_FRICTION_NULL_POINTER` and nothing is written); if not null, aligned and writable for one value |

- **Result:** `int32_t` status. The value goes to `*out`, unit none. Success writes `*out` once. An error leaves `*out` as it was. The Darcy friction factor, a number with no unit, greater than 0.
- **Errors:** `re` or `ed` is not a finite number, `re` is 0 or less, or `ed` is less than 0 (status `RM_FRICTION_INVALID_INPUT`, 1 plus the input position). It also fails when the formula gives no positive finite number (status `RM_FRICTION_NO_VALUE`). A null `out` gives `RM_FRICTION_NULL_POINTER`; pass the address of a variable. Read the position with `rm_friction_status_input`.
- **Example:**

```c
status = rm_friction_zigrang_sylvester_1(1e5, 1e-4, &out);
printf("status=%d value=%.9g\n", (int)status, out);
status = rm_friction_zigrang_sylvester_1_f32(1e5f, 1e-4f, &out32);
printf("status=%d value=%.9g\n", (int)status, (double)out32);
```

Prints:

```text
status=0 value=0.0186468924
status=0 value=0.0186468903
```

- **Method:** It uses the formula of Zigrang and Sylvester (1982), first formula, written as one expression.

### `zigrang_sylvester_2`

**In plain words:** Tells you the friction factor for swirling flow in a rough pipe, with the formula of Zigrang and Sylvester (1982), second formula. You need it when you want to compare this formula with others, or to repeat a published result.

- **Call:** double precision, then single precision (the `_f32` form takes `float` in place of `double`):
  ```c
  int32_t rm_friction_zigrang_sylvester_2(double re, double ed, double *out);
  int32_t rm_friction_zigrang_sylvester_2_f32(float re, float ed, float *out);
  ```

**Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `re` | `double` (`float` for `_f32`) | none | the Reynolds number | a finite number greater than 0. Best range: 4000 to 100 million; roughness 0.00004 to 0.05. |
| `ed` | `double` (`float` for `_f32`) | none | the relative roughness (roughness divided by diameter) | a finite number of 0 or more. |
| `out` | `double *` (`float *` for `_f32`) | same as the result | where the result goes | may be null (the status is then `RM_FRICTION_NULL_POINTER` and nothing is written); if not null, aligned and writable for one value |

- **Result:** `int32_t` status. The value goes to `*out`, unit none. Success writes `*out` once. An error leaves `*out` as it was. The Darcy friction factor, a number with no unit, greater than 0.
- **Errors:** `re` or `ed` is not a finite number, `re` is 0 or less, or `ed` is less than 0 (status `RM_FRICTION_INVALID_INPUT`, 1 plus the input position). It also fails when the formula gives no positive finite number (status `RM_FRICTION_NO_VALUE`). A null `out` gives `RM_FRICTION_NULL_POINTER`; pass the address of a variable. Read the position with `rm_friction_status_input`.
- **Example:**

```c
status = rm_friction_zigrang_sylvester_2(1e5, 1e-4, &out);
printf("status=%d value=%.9g\n", (int)status, out);
status = rm_friction_zigrang_sylvester_2_f32(1e5f, 1e-4f, &out32);
printf("status=%d value=%.9g\n", (int)status, (double)out32);
```

Prints:

```text
status=0 value=0.0185002131
status=0 value=0.0185002144
```

- **Method:** It uses the formula of Zigrang and Sylvester (1982), second formula, written as one expression.

### `haaland`

**In plain words:** Tells you the friction factor for swirling flow in a rough pipe, with the formula of Haaland (1983). You need it when you want to compare this formula with others, or to repeat a published result.

- **Call:** double precision, then single precision (the `_f32` form takes `float` in place of `double`):
  ```c
  int32_t rm_friction_haaland(double re, double ed, double *out);
  int32_t rm_friction_haaland_f32(float re, float ed, float *out);
  ```

**Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `re` | `double` (`float` for `_f32`) | none | the Reynolds number | a finite number greater than 0. Best range: 4000 to 100 million; roughness 0.000001 to 0.05. |
| `ed` | `double` (`float` for `_f32`) | none | the relative roughness (roughness divided by diameter) | a finite number of 0 or more. |
| `out` | `double *` (`float *` for `_f32`) | same as the result | where the result goes | may be null (the status is then `RM_FRICTION_NULL_POINTER` and nothing is written); if not null, aligned and writable for one value |

- **Result:** `int32_t` status. The value goes to `*out`, unit none. Success writes `*out` once. An error leaves `*out` as it was. The Darcy friction factor, a number with no unit, greater than 0.
- **Errors:** `re` or `ed` is not a finite number, `re` is 0 or less, or `ed` is less than 0 (status `RM_FRICTION_INVALID_INPUT`, 1 plus the input position). It also fails when the formula gives no positive finite number (status `RM_FRICTION_NO_VALUE`). A null `out` gives `RM_FRICTION_NULL_POINTER`; pass the address of a variable. Read the position with `rm_friction_status_input`.
- **Example:**

```c
status = rm_friction_haaland(1e5, 1e-4, &out);
printf("status=%d value=%.9g\n", (int)status, out);
status = rm_friction_haaland_f32(1e5f, 1e-4f, &out32);
printf("status=%d value=%.9g\n", (int)status, (double)out32);
```

Prints:

```text
status=0 value=0.018265053
status=0 value=0.0182650574
```

- **Method:** It uses the formula of Haaland (1983), written as one expression.

### `serghides_1`

**In plain words:** Tells you the friction factor for swirling flow in a rough pipe, with the formula of Serghides (1984), first formula. You need it when you want to compare this formula with others, or to repeat a published result.

- **Call:** double precision, then single precision (the `_f32` form takes `float` in place of `double`):
  ```c
  int32_t rm_friction_serghides_1(double re, double ed, double *out);
  int32_t rm_friction_serghides_1_f32(float re, float ed, float *out);
  ```

**Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `re` | `double` (`float` for `_f32`) | none | the Reynolds number | a finite number greater than 0. The author gave no range. |
| `ed` | `double` (`float` for `_f32`) | none | the relative roughness (roughness divided by diameter) | a finite number of 0 or more. |
| `out` | `double *` (`float *` for `_f32`) | same as the result | where the result goes | may be null (the status is then `RM_FRICTION_NULL_POINTER` and nothing is written); if not null, aligned and writable for one value |

- **Result:** `int32_t` status. The value goes to `*out`, unit none. Success writes `*out` once. An error leaves `*out` as it was. The Darcy friction factor, a number with no unit, greater than 0.
- **Errors:** `re` or `ed` is not a finite number, `re` is 0 or less, or `ed` is less than 0 (status `RM_FRICTION_INVALID_INPUT`, 1 plus the input position). It also fails when the formula gives no positive finite number (status `RM_FRICTION_NO_VALUE`). A null `out` gives `RM_FRICTION_NULL_POINTER`; pass the address of a variable. Read the position with `rm_friction_status_input`.
- **Example:**

```c
status = rm_friction_serghides_1(1e5, 1e-4, &out);
printf("status=%d value=%.9g\n", (int)status, out);
status = rm_friction_serghides_1_f32(1e5f, 1e-4f, &out32);
printf("status=%d value=%.9g\n", (int)status, (double)out32);
```

Prints:

```text
status=0 value=0.0185135898
status=0 value=0.0185135901
```

- **Method:** It uses the formula of Serghides (1984), first formula, written as one expression.

### `serghides_2`

**In plain words:** Tells you the friction factor for swirling flow in a rough pipe, with the formula of Serghides (1984), second formula. You need it when you want to compare this formula with others, or to repeat a published result.

- **Call:** double precision, then single precision (the `_f32` form takes `float` in place of `double`):
  ```c
  int32_t rm_friction_serghides_2(double re, double ed, double *out);
  int32_t rm_friction_serghides_2_f32(float re, float ed, float *out);
  ```

**Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `re` | `double` (`float` for `_f32`) | none | the Reynolds number | a finite number greater than 0. The author gave no range. |
| `ed` | `double` (`float` for `_f32`) | none | the relative roughness (roughness divided by diameter) | a finite number of 0 or more. |
| `out` | `double *` (`float *` for `_f32`) | same as the result | where the result goes | may be null (the status is then `RM_FRICTION_NULL_POINTER` and nothing is written); if not null, aligned and writable for one value |

- **Result:** `int32_t` status. The value goes to `*out`, unit none. Success writes `*out` once. An error leaves `*out` as it was. The Darcy friction factor, a number with no unit, greater than 0.
- **Errors:** `re` or `ed` is not a finite number, `re` is 0 or less, or `ed` is less than 0 (status `RM_FRICTION_INVALID_INPUT`, 1 plus the input position). It also fails when the formula gives no positive finite number (status `RM_FRICTION_NO_VALUE`). A null `out` gives `RM_FRICTION_NULL_POINTER`; pass the address of a variable. Read the position with `rm_friction_status_input`.
- **Example:**

```c
status = rm_friction_serghides_2(1e5, 1e-4, &out);
printf("status=%d value=%.9g\n", (int)status, out);
status = rm_friction_serghides_2_f32(1e5f, 1e-4f, &out32);
printf("status=%d value=%.9g\n", (int)status, (double)out32);
```

Prints:

```text
status=0 value=0.0184863776
status=0 value=0.0184863769
```

- **Method:** It uses the formula of Serghides (1984), second formula, written as one expression.

### `tsal_1989`

**In plain words:** Tells you the friction factor for swirling flow in a rough pipe, with the formula of Tsal (1989). You need it when you want to compare this formula with others, or to repeat a published result.

- **Call:** double precision, then single precision (the `_f32` form takes `float` in place of `double`):
  ```c
  int32_t rm_friction_tsal_1989(double re, double ed, double *out);
  int32_t rm_friction_tsal_1989_f32(float re, float ed, float *out);
  ```

**Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `re` | `double` (`float` for `_f32`) | none | the Reynolds number | a finite number greater than 0. Best range: 4000 to 100 million; roughness 0 to 0.05. |
| `ed` | `double` (`float` for `_f32`) | none | the relative roughness (roughness divided by diameter) | a finite number of 0 or more. |
| `out` | `double *` (`float *` for `_f32`) | same as the result | where the result goes | may be null (the status is then `RM_FRICTION_NULL_POINTER` and nothing is written); if not null, aligned and writable for one value |

- **Result:** `int32_t` status. The value goes to `*out`, unit none. Success writes `*out` once. An error leaves `*out` as it was. The Darcy friction factor, a number with no unit, greater than 0.
- **Errors:** `re` or `ed` is not a finite number, `re` is 0 or less, or `ed` is less than 0 (status `RM_FRICTION_INVALID_INPUT`, 1 plus the input position). It also fails when the formula gives no positive finite number (status `RM_FRICTION_NO_VALUE`). A null `out` gives `RM_FRICTION_NULL_POINTER`; pass the address of a variable. Read the position with `rm_friction_status_input`.
- **Example:**

```c
status = rm_friction_tsal_1989(1e5, 1e-4, &out);
printf("status=%d value=%.9g\n", (int)status, out);
status = rm_friction_tsal_1989_f32(1e5f, 1e-4f, &out32);
printf("status=%d value=%.9g\n", (int)status, (double)out32);
```

Prints:

```text
status=0 value=0.0183829978
status=0 value=0.0183829982
```

- **Method:** It uses the formula of Tsal (1989), written as one expression.

### `manadilli_1997`

**In plain words:** Tells you the friction factor for swirling flow in a rough pipe, with the formula of Manadilli (1997). You need it when you want to compare this formula with others, or to repeat a published result.

- **Call:** double precision, then single precision (the `_f32` form takes `float` in place of `double`):
  ```c
  int32_t rm_friction_manadilli_1997(double re, double ed, double *out);
  int32_t rm_friction_manadilli_1997_f32(float re, float ed, float *out);
  ```

**Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `re` | `double` (`float` for `_f32`) | none | the Reynolds number | a finite number greater than 0. Best range: 5245 to 100 million; roughness 0 to 0.05. |
| `ed` | `double` (`float` for `_f32`) | none | the relative roughness (roughness divided by diameter) | a finite number of 0 or more. |
| `out` | `double *` (`float *` for `_f32`) | same as the result | where the result goes | may be null (the status is then `RM_FRICTION_NULL_POINTER` and nothing is written); if not null, aligned and writable for one value |

- **Result:** `int32_t` status. The value goes to `*out`, unit none. Success writes `*out` once. An error leaves `*out` as it was. The Darcy friction factor, a number with no unit, greater than 0.
- **Errors:** `re` or `ed` is not a finite number, `re` is 0 or less, or `ed` is less than 0 (status `RM_FRICTION_INVALID_INPUT`, 1 plus the input position). It also fails when the formula gives no positive finite number (status `RM_FRICTION_NO_VALUE`). A null `out` gives `RM_FRICTION_NULL_POINTER`; pass the address of a variable. Read the position with `rm_friction_status_input`.
- **Example:**

```c
status = rm_friction_manadilli_1997(1e5, 1e-4, &out);
printf("status=%d value=%.9g\n", (int)status, out);
status = rm_friction_manadilli_1997_f32(1e5f, 1e-4f, &out32);
printf("status=%d value=%.9g\n", (int)status, (double)out32);
```

Prints:

```text
status=0 value=0.0185696465
status=0 value=0.018569652
```

- **Method:** It uses the formula of Manadilli (1997), written as one expression.

### `romeo_2002`

**In plain words:** Tells you the friction factor for swirling flow in a rough pipe, with the formula of Romeo (2002). You need it when you want to compare this formula with others, or to repeat a published result.

- **Call:** double precision, then single precision (the `_f32` form takes `float` in place of `double`):
  ```c
  int32_t rm_friction_romeo_2002(double re, double ed, double *out);
  int32_t rm_friction_romeo_2002_f32(float re, float ed, float *out);
  ```

**Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `re` | `double` (`float` for `_f32`) | none | the Reynolds number | a finite number greater than 0. Best range: 3000 to 150 million; roughness 0 to 0.05. |
| `ed` | `double` (`float` for `_f32`) | none | the relative roughness (roughness divided by diameter) | a finite number of 0 or more. |
| `out` | `double *` (`float *` for `_f32`) | same as the result | where the result goes | may be null (the status is then `RM_FRICTION_NULL_POINTER` and nothing is written); if not null, aligned and writable for one value |

- **Result:** `int32_t` status. The value goes to `*out`, unit none. Success writes `*out` once. An error leaves `*out` as it was. The Darcy friction factor, a number with no unit, greater than 0.
- **Errors:** `re` or `ed` is not a finite number, `re` is 0 or less, or `ed` is less than 0 (status `RM_FRICTION_INVALID_INPUT`, 1 plus the input position). It also fails when the formula gives no positive finite number (status `RM_FRICTION_NO_VALUE`). A null `out` gives `RM_FRICTION_NULL_POINTER`; pass the address of a variable. Read the position with `rm_friction_status_input`.
- **Example:**

```c
status = rm_friction_romeo_2002(1e5, 1e-4, &out);
printf("status=%d value=%.9g\n", (int)status, out);
status = rm_friction_romeo_2002_f32(1e5f, 1e-4f, &out32);
printf("status=%d value=%.9g\n", (int)status, (double)out32);
```

Prints:

```text
status=0 value=0.0185302912
status=0 value=0.0185302906
```

- **Method:** It uses the formula of Romeo (2002), written as one expression.

### `sonnad_goudar_2006`

**In plain words:** Tells you the friction factor for swirling flow in a rough pipe, with the formula of Sonnad and Goudar (2006). You need it when you want to compare this formula with others, or to repeat a published result.

- **Call:** double precision, then single precision (the `_f32` form takes `float` in place of `double`):
  ```c
  int32_t rm_friction_sonnad_goudar_2006(double re, double ed, double *out);
  int32_t rm_friction_sonnad_goudar_2006_f32(float re, float ed, float *out);
  ```

**Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `re` | `double` (`float` for `_f32`) | none | the Reynolds number | a finite number greater than 0. Best range: 4000 to 100 million; roughness 0.000001 to 0.05. |
| `ed` | `double` (`float` for `_f32`) | none | the relative roughness (roughness divided by diameter) | a finite number of 0 or more. |
| `out` | `double *` (`float *` for `_f32`) | same as the result | where the result goes | may be null (the status is then `RM_FRICTION_NULL_POINTER` and nothing is written); if not null, aligned and writable for one value |

- **Result:** `int32_t` status. The value goes to `*out`, unit none. Success writes `*out` once. An error leaves `*out` as it was. The Darcy friction factor, a number with no unit, greater than 0.
- **Errors:** `re` or `ed` is not a finite number, `re` is 0 or less, or `ed` is less than 0 (status `RM_FRICTION_INVALID_INPUT`, 1 plus the input position). It also fails when the formula gives no positive finite number (status `RM_FRICTION_NO_VALUE`). A null `out` gives `RM_FRICTION_NULL_POINTER`; pass the address of a variable. Read the position with `rm_friction_status_input`.
- **Example:**

```c
status = rm_friction_sonnad_goudar_2006(1e5, 1e-4, &out);
printf("status=%d value=%.9g\n", (int)status, out);
status = rm_friction_sonnad_goudar_2006_f32(1e5f, 1e-4f, &out32);
printf("status=%d value=%.9g\n", (int)status, (double)out32);
```

Prints:

```text
status=0 value=0.018597127
status=0 value=0.0185971279
```

- **Method:** It uses the formula of Sonnad and Goudar (2006), written as one expression.

### `rao_kumar_2007`

**In plain words:** Tells you the friction factor for swirling flow in a rough pipe, with the formula of Rao and Kumar (2007). You need it when you want to compare this formula with others, or to repeat a published result.

- **Call:** double precision, then single precision (the `_f32` form takes `float` in place of `double`):
  ```c
  int32_t rm_friction_rao_kumar_2007(double re, double ed, double *out);
  int32_t rm_friction_rao_kumar_2007_f32(float re, float ed, float *out);
  ```

**Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `re` | `double` (`float` for `_f32`) | none | the Reynolds number | a finite number greater than 0. The author gave no range. |
| `ed` | `double` (`float` for `_f32`) | none | the relative roughness (roughness divided by diameter) | a finite number of 0 or more. |
| `out` | `double *` (`float *` for `_f32`) | same as the result | where the result goes | may be null (the status is then `RM_FRICTION_NULL_POINTER` and nothing is written); if not null, aligned and writable for one value |

- **Result:** `int32_t` status. The value goes to `*out`, unit none. Success writes `*out` once. An error leaves `*out` as it was. The Darcy friction factor, a number with no unit, greater than 0.
- **Errors:** `re` or `ed` is not a finite number, `re` is 0 or less, or `ed` is less than 0 (status `RM_FRICTION_INVALID_INPUT`, 1 plus the input position). It also fails when the formula gives no positive finite number (status `RM_FRICTION_NO_VALUE`). A null `out` gives `RM_FRICTION_NULL_POINTER`; pass the address of a variable. Read the position with `rm_friction_status_input`.
- **Example:**

```c
status = rm_friction_rao_kumar_2007(1e5, 1e-4, &out);
printf("status=%d value=%.9g\n", (int)status, out);
status = rm_friction_rao_kumar_2007_f32(1e5f, 1e-4f, &out32);
printf("status=%d value=%.9g\n", (int)status, (double)out32);
```

Prints:

```text
status=0 value=0.0119775933
status=0 value=0.0119775925
```

- **Method:** It uses the formula of Rao and Kumar (2007), written as one expression.

### `buzzelli_2008`

**In plain words:** Tells you the friction factor for swirling flow in a rough pipe, with the formula of Buzzelli (2008). You need it when you want to compare this formula with others, or to repeat a published result.

- **Call:** double precision, then single precision (the `_f32` form takes `float` in place of `double`):
  ```c
  int32_t rm_friction_buzzelli_2008(double re, double ed, double *out);
  int32_t rm_friction_buzzelli_2008_f32(float re, float ed, float *out);
  ```

**Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `re` | `double` (`float` for `_f32`) | none | the Reynolds number | a finite number greater than 0. The author gave no range. |
| `ed` | `double` (`float` for `_f32`) | none | the relative roughness (roughness divided by diameter) | a finite number of 0 or more. |
| `out` | `double *` (`float *` for `_f32`) | same as the result | where the result goes | may be null (the status is then `RM_FRICTION_NULL_POINTER` and nothing is written); if not null, aligned and writable for one value |

- **Result:** `int32_t` status. The value goes to `*out`, unit none. Success writes `*out` once. An error leaves `*out` as it was. The Darcy friction factor, a number with no unit, greater than 0.
- **Errors:** `re` or `ed` is not a finite number, `re` is 0 or less, or `ed` is less than 0 (status `RM_FRICTION_INVALID_INPUT`, 1 plus the input position). It also fails when the formula gives no positive finite number (status `RM_FRICTION_NO_VALUE`). A null `out` gives `RM_FRICTION_NULL_POINTER`; pass the address of a variable. Read the position with `rm_friction_status_input`.
- **Example:**

```c
status = rm_friction_buzzelli_2008(1e5, 1e-4, &out);
printf("status=%d value=%.9g\n", (int)status, out);
status = rm_friction_buzzelli_2008_f32(1e5f, 1e-4f, &out32);
printf("status=%d value=%.9g\n", (int)status, (double)out32);
```

Prints:

```text
status=0 value=0.0185139484
status=0 value=0.0185139477
```

- **Method:** It uses the formula of Buzzelli (2008), written as one expression.

### `avci_karagoz_2009`

**In plain words:** Tells you the friction factor for swirling flow in a rough pipe, with the formula of Avci and Karagoz (2009). You need it when you want to compare this formula with others, or to repeat a published result.

- **Call:** double precision, then single precision (the `_f32` form takes `float` in place of `double`):
  ```c
  int32_t rm_friction_avci_karagoz_2009(double re, double ed, double *out);
  int32_t rm_friction_avci_karagoz_2009_f32(float re, float ed, float *out);
  ```

**Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `re` | `double` (`float` for `_f32`) | none | the Reynolds number | a finite number greater than 0. The author gave no range. |
| `ed` | `double` (`float` for `_f32`) | none | the relative roughness (roughness divided by diameter) | a finite number of 0 or more. |
| `out` | `double *` (`float *` for `_f32`) | same as the result | where the result goes | may be null (the status is then `RM_FRICTION_NULL_POINTER` and nothing is written); if not null, aligned and writable for one value |

- **Result:** `int32_t` status. The value goes to `*out`, unit none. Success writes `*out` once. An error leaves `*out` as it was. The Darcy friction factor, a number with no unit, greater than 0.
- **Errors:** `re` or `ed` is not a finite number, `re` is 0 or less, or `ed` is less than 0 (status `RM_FRICTION_INVALID_INPUT`, 1 plus the input position). It also fails when the formula gives no positive finite number (status `RM_FRICTION_NO_VALUE`). A null `out` gives `RM_FRICTION_NULL_POINTER`; pass the address of a variable. Read the position with `rm_friction_status_input`.
- **Example:**

```c
status = rm_friction_avci_karagoz_2009(1e5, 1e-4, &out);
printf("status=%d value=%.9g\n", (int)status, out);
status = rm_friction_avci_karagoz_2009_f32(1e5f, 1e-4f, &out32);
printf("status=%d value=%.9g\n", (int)status, (double)out32);
```

Prints:

```text
status=0 value=0.0185705806
status=0 value=0.0185705777
```

- **Method:** It uses the formula of Avci and Karagoz (2009), written as one expression.

### `papaevangelo_2010`

**In plain words:** Tells you the friction factor for swirling flow in a rough pipe, with the formula of Papaevangelo (2010). You need it when you want to compare this formula with others, or to repeat a published result.

- **Call:** double precision, then single precision (the `_f32` form takes `float` in place of `double`):
  ```c
  int32_t rm_friction_papaevangelo_2010(double re, double ed, double *out);
  int32_t rm_friction_papaevangelo_2010_f32(float re, float ed, float *out);
  ```

**Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `re` | `double` (`float` for `_f32`) | none | the Reynolds number | a finite number greater than 0. Best range: 10000 to 10 million; roughness 0.00001 to 0.001. |
| `ed` | `double` (`float` for `_f32`) | none | the relative roughness (roughness divided by diameter) | a finite number of 0 or more. |
| `out` | `double *` (`float *` for `_f32`) | same as the result | where the result goes | may be null (the status is then `RM_FRICTION_NULL_POINTER` and nothing is written); if not null, aligned and writable for one value |

- **Result:** `int32_t` status. The value goes to `*out`, unit none. Success writes `*out` once. An error leaves `*out` as it was. The Darcy friction factor, a number with no unit, greater than 0.
- **Errors:** `re` or `ed` is not a finite number, `re` is 0 or less, or `ed` is less than 0 (status `RM_FRICTION_INVALID_INPUT`, 1 plus the input position). It also fails when the formula gives no positive finite number (status `RM_FRICTION_NO_VALUE`). A null `out` gives `RM_FRICTION_NULL_POINTER`; pass the address of a variable. Read the position with `rm_friction_status_input`.
- **Example:**

```c
status = rm_friction_papaevangelo_2010(1e5, 1e-4, &out);
printf("status=%d value=%.9g\n", (int)status, out);
status = rm_friction_papaevangelo_2010_f32(1e5f, 1e-4f, &out32);
printf("status=%d value=%.9g\n", (int)status, (double)out32);
```

Prints:

```text
status=0 value=0.0185251284
status=0 value=0.0185251273
```

- **Method:** It uses the formula of Papaevangelo (2010), written as one expression.

### `brkic_2011_1`

**In plain words:** Tells you the friction factor for swirling flow in a rough pipe, with the formula of Brkic (2011), first formula. You need it when you want to compare this formula with others, or to repeat a published result.

- **Call:** double precision, then single precision (the `_f32` form takes `float` in place of `double`):
  ```c
  int32_t rm_friction_brkic_2011_1(double re, double ed, double *out);
  int32_t rm_friction_brkic_2011_1_f32(float re, float ed, float *out);
  ```

**Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `re` | `double` (`float` for `_f32`) | none | the Reynolds number | a finite number greater than 0. The author gave no range. |
| `ed` | `double` (`float` for `_f32`) | none | the relative roughness (roughness divided by diameter) | a finite number of 0 or more. |
| `out` | `double *` (`float *` for `_f32`) | same as the result | where the result goes | may be null (the status is then `RM_FRICTION_NULL_POINTER` and nothing is written); if not null, aligned and writable for one value |

- **Result:** `int32_t` status. The value goes to `*out`, unit none. Success writes `*out` once. An error leaves `*out` as it was. The Darcy friction factor, a number with no unit, greater than 0.
- **Errors:** `re` or `ed` is not a finite number, `re` is 0 or less, or `ed` is less than 0 (status `RM_FRICTION_INVALID_INPUT`, 1 plus the input position). It also fails when the formula gives no positive finite number (status `RM_FRICTION_NO_VALUE`). A null `out` gives `RM_FRICTION_NULL_POINTER`; pass the address of a variable. Read the position with `rm_friction_status_input`.
- **Example:**

```c
status = rm_friction_brkic_2011_1(1e5, 1e-4, &out);
printf("status=%d value=%.9g\n", (int)status, out);
status = rm_friction_brkic_2011_1_f32(1e5f, 1e-4f, &out32);
printf("status=%d value=%.9g\n", (int)status, (double)out32);
```

Prints:

```text
status=0 value=0.0181245587
status=0 value=0.018124558
```

- **Method:** It uses the formula of Brkic (2011), first formula, written as one expression.

### `brkic_2011_2`

**In plain words:** Tells you the friction factor for swirling flow in a rough pipe, with the formula of Brkic (2011), second formula. You need it when you want to compare this formula with others, or to repeat a published result.

- **Call:** double precision, then single precision (the `_f32` form takes `float` in place of `double`):
  ```c
  int32_t rm_friction_brkic_2011_2(double re, double ed, double *out);
  int32_t rm_friction_brkic_2011_2_f32(float re, float ed, float *out);
  ```

**Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `re` | `double` (`float` for `_f32`) | none | the Reynolds number | a finite number greater than 0. The author gave no range. |
| `ed` | `double` (`float` for `_f32`) | none | the relative roughness (roughness divided by diameter) | a finite number of 0 or more. |
| `out` | `double *` (`float *` for `_f32`) | same as the result | where the result goes | may be null (the status is then `RM_FRICTION_NULL_POINTER` and nothing is written); if not null, aligned and writable for one value |

- **Result:** `int32_t` status. The value goes to `*out`, unit none. Success writes `*out` once. An error leaves `*out` as it was. The Darcy friction factor, a number with no unit, greater than 0.
- **Errors:** `re` or `ed` is not a finite number, `re` is 0 or less, or `ed` is less than 0 (status `RM_FRICTION_INVALID_INPUT`, 1 plus the input position). It also fails when the formula gives no positive finite number (status `RM_FRICTION_NO_VALUE`). A null `out` gives `RM_FRICTION_NULL_POINTER`; pass the address of a variable. Read the position with `rm_friction_status_input`.
- **Example:**

```c
status = rm_friction_brkic_2011_2(1e5, 1e-4, &out);
printf("status=%d value=%.9g\n", (int)status, out);
status = rm_friction_brkic_2011_2_f32(1e5f, 1e-4f, &out32);
printf("status=%d value=%.9g\n", (int)status, (double)out32);
```

Prints:

```text
status=0 value=0.0186197454
status=0 value=0.0186197441
```

- **Method:** It uses the formula of Brkic (2011), second formula, written as one expression.

### `fang_2011`

**In plain words:** Tells you the friction factor for swirling flow in a rough pipe, with the formula of Fang (2011). You need it when you want to compare this formula with others, or to repeat a published result.

- **Call:** double precision, then single precision (the `_f32` form takes `float` in place of `double`):
  ```c
  int32_t rm_friction_fang_2011(double re, double ed, double *out);
  int32_t rm_friction_fang_2011_f32(float re, float ed, float *out);
  ```

**Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `re` | `double` (`float` for `_f32`) | none | the Reynolds number | a finite number greater than 0. Best range: 3000 to 100 million; roughness 0 to 0.05. |
| `ed` | `double` (`float` for `_f32`) | none | the relative roughness (roughness divided by diameter) | a finite number of 0 or more. |
| `out` | `double *` (`float *` for `_f32`) | same as the result | where the result goes | may be null (the status is then `RM_FRICTION_NULL_POINTER` and nothing is written); if not null, aligned and writable for one value |

- **Result:** `int32_t` status. The value goes to `*out`, unit none. Success writes `*out` once. An error leaves `*out` as it was. The Darcy friction factor, a number with no unit, greater than 0.
- **Errors:** `re` or `ed` is not a finite number, `re` is 0 or less, or `ed` is less than 0 (status `RM_FRICTION_INVALID_INPUT`, 1 plus the input position). It also fails when the formula gives no positive finite number (status `RM_FRICTION_NO_VALUE`). A null `out` gives `RM_FRICTION_NULL_POINTER`; pass the address of a variable. Read the position with `rm_friction_status_input`.
- **Example:**

```c
status = rm_friction_fang_2011(1e5, 1e-4, &out);
printf("status=%d value=%.9g\n", (int)status, out);
status = rm_friction_fang_2011_f32(1e5f, 1e-4f, &out32);
printf("status=%d value=%.9g\n", (int)status, (double)out32);
```

Prints:

```text
status=0 value=0.0184813907
status=0 value=0.0184813887
```

- **Method:** It uses the formula of Fang (2011), written as one expression.

### `friction_factor`

**In plain words:** Tells you the friction factor when you do not care which formula is used. It uses the smooth-flow formula for slow flow and the Clamond solution for fast flow.

- **Call:** double precision, then single precision (the `_f32` form takes `float` in place of `double`):
  ```c
  int32_t rm_friction_friction_factor(double re, double ed, double *out);
  int32_t rm_friction_friction_factor_f32(float re, float ed, float *out);
  ```

**Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `re` | `double` (`float` for `_f32`) | none | the Reynolds number | a finite number greater than 0. |
| `ed` | `double` (`float` for `_f32`) | none | the relative roughness (roughness divided by diameter) | a finite number of 0 or more. |
| `out` | `double *` (`float *` for `_f32`) | same as the result | where the result goes | may be null (the status is then `RM_FRICTION_NULL_POINTER` and nothing is written); if not null, aligned and writable for one value |

- **Result:** `int32_t` status. The value goes to `*out`, unit none. Success writes `*out` once. An error leaves `*out` as it was. The Darcy friction factor, a number with no unit, greater than 0.
- **Errors:** `re` or `ed` is not a finite number, `re` is 0 or less, or `ed` is less than 0 (status `RM_FRICTION_INVALID_INPUT`, 1 plus the input position). It also fails when the formula gives no positive finite number (status `RM_FRICTION_NO_VALUE`). A null `out` gives `RM_FRICTION_NULL_POINTER`; pass the address of a variable. Read the position with `rm_friction_status_input`.
- **Example:**

```c
status = rm_friction_friction_factor(1e5, 1e-4, &out);
printf("status=%d value=%.9g\n", (int)status, out);
status = rm_friction_friction_factor_f32(1e5f, 1e-4f, &out32);
printf("status=%d value=%.9g\n", (int)status, (double)out32);
```

Prints:

```text
status=0 value=0.0185138661
status=0 value=0.0185138639
```

- **Method:** It calls `friction_factor_with` with the method `clamond`.

### `friction_factor_with`

**In plain words:** Tells you the friction factor with the method that you pick. Use it when you want to compare methods or to repeat the work of a book.

- **Call:** double precision, then single precision (the `_f32` form takes `float` in place of `double`):
  ```c
  int32_t rm_friction_friction_factor_with(int32_t method, double re, double ed, double *out);
  int32_t rm_friction_friction_factor_with_f32(int32_t method, float re, float ed, float *out);
  ```

**Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `method` | `int32_t` | none | the method to use | an integer from 0 through 33 (see the method table). Any other value gives `RM_FRICTION_UNKNOWN_METHOD`. |
| `re` | `double` (`float` for `_f32`) | none | the Reynolds number | a finite number greater than 0. |
| `ed` | `double` (`float` for `_f32`) | none | the relative roughness (roughness divided by diameter) | a finite number of 0 or more. The function checks both inputs, even when the method does not use `ed`. |
| `out` | `double *` (`float *` for `_f32`) | same as the result | where the result goes | may be null (the status is then `RM_FRICTION_NULL_POINTER` and nothing is written); if not null, aligned and writable for one value |

- **Result:** `int32_t` status. The value goes to `*out`, unit none. Success writes `*out` once. An error leaves `*out` as it was. The Darcy friction factor, a number with no unit, greater than 0. Below the Reynolds number 2040 every method gives the laminar value.
- **Errors:** `re` or `ed` is not a finite number, `re` is 0 or less, or `ed` is less than 0 (status `RM_FRICTION_INVALID_INPUT`, 1 plus the input position). It also fails when the formula gives no positive finite number (status `RM_FRICTION_NO_VALUE`). A null `out` gives `RM_FRICTION_NULL_POINTER`; pass the address of a variable. A `method` outside 0 through 33 gives `RM_FRICTION_UNKNOWN_METHOD`. Read the position with `rm_friction_status_input`.
- **Example:**

```c
status = rm_friction_friction_factor_with(20, 1e5, 1e-4, &out);
printf("status=%d value=%.9g\n", (int)status, out);
status = rm_friction_friction_factor_with_f32(20, 1e5f, 1e-4f, &out32);
printf("status=%d value=%.9g\n", (int)status, (double)out32);
```

Prints:

```text
status=0 value=0.018265053
status=0 value=0.0182650574
```

- **Method:** It checks the inputs, uses the laminar formula below 2040, and calls the chosen function above it.

### `darcy_weisbach`

**In plain words:** Tells you how much pressure the fluid loses along a pipe, when you already know the friction factor and the speed.

- **Call:** double precision, then single precision (the `_f32` form takes `float` in place of `double`):
  ```c
  int32_t rm_friction_darcy_weisbach(double fd, double l, double d, double rho, double v, double *out);
  int32_t rm_friction_darcy_weisbach_f32(float fd, float l, float d, float rho, float v, float *out);
  ```

**Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `fd` | `double` (`float` for `_f32`) | none | the Darcy friction factor | finite and greater than 0. |
| `l` | `double` (`float` for `_f32`) | m | the pipe length | finite and greater than 0. |
| `d` | `double` (`float` for `_f32`) | m | the inside diameter | finite and greater than 0. |
| `rho` | `double` (`float` for `_f32`) | kg/m³ | the fluid density | finite and greater than 0. |
| `v` | `double` (`float` for `_f32`) | m/s | the mean speed/s | finite and 0 or more. |
| `out` | `double *` (`float *` for `_f32`) | same as the result | where the result goes | may be null (the status is then `RM_FRICTION_NULL_POINTER` and nothing is written); if not null, aligned and writable for one value |

- **Result:** `int32_t` status. The value goes to `*out`, unit Pa. Success writes `*out` once. An error leaves `*out` as it was. The pressure drop in Pa, greater than 0.
- **Errors:** `fd`, `l`, `d` or `rho` is not finite or is 0 or less, or `v` is not finite or is less than 0 (status `RM_FRICTION_INVALID_INPUT`, 1 plus the input position). It also fails when the result is not positive and finite, for example when `v` is 0 (status `RM_FRICTION_NO_VALUE`). A null `out` gives `RM_FRICTION_NULL_POINTER`; pass the address of a variable. Read the position with `rm_friction_status_input`.
- **Example:**

```c
status = rm_friction_darcy_weisbach(0.02, 100.0, 0.1, 1000.0, 2.0, &out);
printf("status=%d value=%.9g\n", (int)status, out);
status = rm_friction_darcy_weisbach_f32(0.02f, 100.0f, 0.1f, 1000.0f, 2.0f, &out32);
printf("status=%d value=%.9g\n", (int)status, (double)out32);
```

Prints:

```text
status=0 value=40000
status=0 value=40000
```

- **Method:** It multiplies the friction factor, the length divided by the diameter, and half of the density times the speed squared.

### `one_phase_dp`

**In plain words:** Tells you how much pressure a single liquid or gas loses along a round pipe, when you know how much flows and what the fluid is.

- **Call:** double precision, then single precision (the `_f32` form takes `float` in place of `double`):
  ```c
  int32_t rm_friction_one_phase_dp(double m, double rho, double mu, double d, double roughness, double l, double *out);
  int32_t rm_friction_one_phase_dp_f32(float m, float rho, float mu, float d, float roughness, float l, float *out);
  ```

**Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `m` | `double` (`float` for `_f32`) | kg/s | the mass flow | finite and greater than 0. |
| `rho` | `double` (`float` for `_f32`) | kg/m³ | the fluid density | finite and greater than 0. |
| `mu` | `double` (`float` for `_f32`) | Pa·s | the dynamic viscosity | finite and greater than 0. |
| `d` | `double` (`float` for `_f32`) | m | the inside diameter | finite and greater than 0. |
| `roughness` | `double` (`float` for `_f32`) | m | the wall roughness (not divided by the diameter) | finite and 0 or more. Use 0 for a smooth pipe. |
| `l` | `double` (`float` for `_f32`) | m | the pipe length | finite and greater than 0. |
| `out` | `double *` (`float *` for `_f32`) | same as the result | where the result goes | may be null (the status is then `RM_FRICTION_NULL_POINTER` and nothing is written); if not null, aligned and writable for one value |

- **Result:** `int32_t` status. The value goes to `*out`, unit Pa. Success writes `*out` once. An error leaves `*out` as it was. The pressure drop in Pa, greater than 0.
- **Errors:** An input is outside its range (status `RM_FRICTION_INVALID_INPUT`, 1 plus the input position). It also fails when a value that the function works out, such as the speed, is not finite, or when the result is not positive and finite (status `RM_FRICTION_NO_VALUE`). A null `out` gives `RM_FRICTION_NULL_POINTER`; pass the address of a variable. Read the position with `rm_friction_status_input`.
- **Example:**

```c
status = rm_friction_one_phase_dp(10.0, 1000.0, 1e-5, 0.1, 0.0, 100.0, &out);
printf("status=%d value=%.9g\n", (int)status, out);
status = rm_friction_one_phase_dp_f32(10.0f, 1000.0f, 1e-5f, 0.1f, 0.0f, 100.0f, &out32);
printf("status=%d value=%.9g\n", (int)status, (double)out32);
```

Prints:

```text
status=0 value=6343.44732
status=0 value=6343.44824
```

- **Method:** It works out the speed and the Reynolds number, finds the friction factor with `friction_factor`, and then uses `darcy_weisbach`.

### `pipe_pressure_drop`

**In plain words:** Gives you the whole answer for a full straight round pipe in one call: speed, Reynolds number, friction factor, pressure drop, head loss and pumping power. This function is in Rust, C, WebAssembly and Python now.

- **Call:** double precision, then single precision (the `_f32` form takes `float` and the record `rm_pipe_pressure_drop_f32`):
  ```c
  int32_t rm_friction_pipe_pressure_drop(double volume_flow, double density, double viscosity, double diameter, double roughness, double length, double gravity, rm_pipe_pressure_drop *out);
  int32_t rm_friction_pipe_pressure_drop_f32(float volume_flow, float density, float viscosity, float diameter, float roughness, float length, float gravity, rm_pipe_pressure_drop_f32 *out);
  ```

**Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `volume_flow` | `double` (`float` for `_f32`) | m³/s | the volume flow | finite and greater than 0. |
| `density` | `double` (`float` for `_f32`) | kg/m³ | the fluid density | finite and greater than 0. |
| `viscosity` | `double` (`float` for `_f32`) | Pa·s | the dynamic viscosity | finite and greater than 0. |
| `diameter` | `double` (`float` for `_f32`) | m | the inside diameter | finite and greater than 0. |
| `roughness` | `double` (`float` for `_f32`) | m | the absolute wall roughness | finite, 0 or more, and less than the diameter. |
| `length` | `double` (`float` for `_f32`) | m | the pipe length | finite and greater than 0. |
| `gravity` | `double` (`float` for `_f32`) | m/s² | the gravity | finite and greater than 0. Give 9.80665 for standard gravity. |
| `out` | `rm_pipe_pressure_drop *` | record | where the record goes | may be null (the status is then `RM_FRICTION_NULL_POINTER` and nothing is written); if not null, aligned and writable for one record |

- **Result:** `int32_t` status. The record goes to `*out`: `velocity` (m/s), `reynolds`, `relative_roughness`, `friction_factor`, `pressure_drop` (Pa), `head_loss` (m), `pressure_gradient` (Pa/m), `pumping_power` (W) and `regime` (`int32_t`: `RM_FRICTION_REGIME_LAMINAR` is 0, `RM_FRICTION_REGIME_TURBULENT` is 1). Success writes `*out` once. An error leaves `*out` as it was. For measured inputs (a value with an uncertainty) a caller uses `one_phase_dp_u`, `friction_factor_u` and `darcy_weisbach_u`; this function takes plain numbers.
- **Errors:** An input is outside its range (status `RM_FRICTION_INVALID_INPUT`, 1 plus the input position; `volume_flow` is position 0). A result that is not finite gives `RM_FRICTION_NO_VALUE`. A null `out` gives `RM_FRICTION_NULL_POINTER`. Read the position with `rm_friction_status_input`.
- **Example:**

```c
rm_pipe_pressure_drop rec;
status = rm_friction_pipe_pressure_drop(0.005, 998.2, 1.002e-3, 0.08, 4.5e-5, 100.0, 9.80665, &rec);
printf("status=%d regime=%d pressure_drop=%.9g\n", (int)status, (int)rec.regime, rec.pressure_drop);
```

Prints:

```text
status=0 regime=1 pressure_drop=13098.2035
```

- **Method:** It works out the speed and the Reynolds number, finds the friction factor with `friction_factor`, uses `darcy_weisbach` for the pressure drop, and adds the head loss, the gradient and the hydraulic pumping power.

## Errors

Each value function returns a status. Success writes `*out` once. An error leaves `*out` as it was.

| Name | Value | Meaning | What to correct |
|---|---|---|---|
| `RM_FRICTION_OK` (`ok`) | 0 | The call worked. The result is written. | Nothing. |
| `RM_FRICTION_INVALID_INPUT` (`invalid_input`) | 1 | An input is invalid. Higher bytes can give its position (see below). | Give a value inside the limits of the function. |
| `RM_FRICTION_NO_VALUE` (`no_value`) | 2 | The inputs are valid, but there is no positive finite result. | Change the inputs. |
| `RM_FRICTION_NULL_POINTER` (`null_pointer`) | 3 | `out` is null. Nothing is written and the core is not called. | Pass the address of a variable. |
| `RM_FRICTION_PANIC` (`panic`) | 4 | A panic was caught at the boundary. | Report it on the issues page. |
| `RM_FRICTION_UNKNOWN_ERROR` (`unknown_error`) | 5 | The core gave an error that this boundary does not know. | Report it on the issues page. |
| `RM_FRICTION_UNKNOWN_METHOD` (`unknown_method`) | 6 | The method number is not supported. | Use a number from 0 through 33. |

An invalid input gives the status `1 + 256 * (k + 1)`, where `k` is the zero-based position of the parameter.
The value is 1 when the position is not known. Use `rm_friction_status_kind(status)` for the kind,
`rm_friction_status_input(status)` for the position, and `rm_friction_status_name(status)` for the text.
The reason text of the Rust error is not given to C.

## Number types

- `double` is the double precision type. `float` is the single precision type, for the `_f32` functions.
- `method` is always `int32_t`, in both precisions.
- Pointers: only `out` is a pointer. It may be null, and then the call returns 3. A non-null `out` must be aligned and writable for one value. The caller owns it. The library keeps no pointer after the call.
- Strings from the helpers belong to the library. Do not free them.
- Inputs that are NaN or infinite give `RM_FRICTION_INVALID_INPUT`.
- Single precision results are rounded to `float`. Expect a relative error of a few single-precision epsilons (about 1.2e-7 each).

## Accuracy

The library was tested against reference values. Each formula was compared with a 60-digit calculation of the same formula.
The functions were also compared with the Python library `fluids` in double precision.
The test inputs were 4484 rows for double precision and 4482 rows for single precision.

- The error is counted in machine epsilon, the smallest relative step of the number type.
- The largest error in double precision was 13.6 epsilon, for `colebrook`.
- The largest error in single precision was 9.95 epsilon, for `clamond`.
- Each function has an error limit that the tests enforce.

These numbers apply to the test inputs. They are not an error bound for all inputs.
A correlation (a formula fitted to measured data) can differ from the Colebrook equation by a few percent. This is a property of the formula, not an error of the library.
The full list is in the [validation report](https://github.com/ricemath/ricemath-fluid-friction/blob/main/docs/validation-report.json).

## Measured calls (optional)

Include `ricemath_fluid_friction_uncertain.h` for `rm_friction_<name>_u` and `rm_friction_<name>_f32_u`.
Each takes the plain arguments in the plain order, with every real replaced by an `rm_measured`
(`value`, `std_dev`; `rm_measured_f32` for the f32 call), keeps non-real arguments (the `method` of
`friction_factor_with`), and ends with `rm_measured_out *out` and `const char **error_detail`
(NULL or a static text). The inputs are independent. `rectangular_laminar_product` and
`annular_laminar_product` have no measured form.

`out` is written only when the status is 0. A bad `std_dev` gives status 7 and the detail `std_dev`.
**Inspect `out->note` after every call with status 0**: 0 is nothing to report, 1 is `near_limit`
(the note also names the input, `1 + 256 * (position + 1)`), and 2 is `unavailable` (value and
`std_dev` are NaN). `rm_friction_note_text(note)` gives a text. See `capi/examples/measured.c`.

## Release notes

- The C library has a header file, `capi/include/ricemath_fluid_friction.h`, and 83 functions. Build it from a checkout.

The full list is in [CHANGELOG.md](https://github.com/ricemath/ricemath-fluid-friction/blob/main/CHANGELOG.d/_frame.md).

## Help

To ask a question or report a fault, open an issue at [the issues page](https://github.com/ricemath/ricemath-fluid-friction/issues).

## Technical notes

- `capi/` builds a static library, a shared library and a Rust library. They call the core without formulas of their own and without mutable global state.
- Calls allocate nothing, so they can run at the same time on any threads.
- A core panic that unwinds is caught at the boundary (status 4). It does not cross into C. A build with `panic=abort` ends the program on a panic.
- The explicit dispatcher checks a null output first, then the method number, then the inputs. Its invalid-input positions are method 0, re 1, ed 2. Pressure functions use their signature positions. A core input that is not in the signature has status 1.
- A `no_std` build of the C library for microcontrollers is not made yet.
- Function names are `rm_friction_<function>` for double precision and `rm_friction_<function>_f32` for single precision. There are 38 value functions in each precision and seven helpers (83 exports in total).
- Below `re = 2040`, `rm_friction_friction_factor_with` returns the laminar value for every method. Direct correlation calls evaluate their named formula; the files in `spec/` give their domains.

### Method numbers

Method numbers are stable. `rm_friction_method_count()` returns 34.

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

### Tests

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

### Proof of equal bits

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

### Example program

Source: [capi/examples/example.c](https://github.com/ricemath/ricemath-fluid-friction/blob/main/capi/examples/example.c). It prints two friction results, all method names and results, a pressure drop and an input error.
Both linked versions (static and shared) give this output.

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

## Numbers with an uncertainty

Include `ricemath_fluid_friction_uncertain.h` after the plain header, or alone: it includes the plain header, which stays unchanged. A program that includes only the plain header needs none of these declarations. Both headers are in the `include/` folder of each release archive.

Use this form when an input has a measurement error and you want the error of the result. Each call has the plain name plus `_u` (`_f32_u` in single precision).

| Plain call | Measured call |
|---|---|
| `rm_friction_colebrook(re, ed, &out)` | `rm_friction_colebrook_u(re_m, ed_m, &out_m, &detail)` |
| `rm_friction_colebrook_f32(re, ed, &out)` | `rm_friction_colebrook_f32_u(re_m, ed_m, &out_m, &detail)` |

- **Input order:** the same as the plain call. Each real input is an `rm_measured` with `value` and `std_dev` (`rm_measured_f32` for `_f32_u`). A non-real input, such as the `method` of `friction_factor_with`, stays an ordinary argument.
- **Units of std_dev:** the same units as `value`. It is one standard deviation, not a percentage. The inputs are independent.
- **Exact input:** give `std_dev` as 0. A negative or non-finite `std_dev` gives status 7 and the detail text `std_dev`.
- **Output:** `rm_measured_out` has `value`, `std_dev` and `note`. `value` is the same number as the plain call gives.
- **Note:** after every call that returns 0, read `out.note`. 0 is nothing to report. 1 (`near_limit`) means a corner of the input range, or an input limit, is within 2 standard deviations; the note also names the input as `1 + 256 * (position + 1)`. 2 (`unavailable`) means one output of several has a jump, so `value` and `std_dev` are NaN. `rm_friction_note_text(note)` gives a text.
- **Errors:** an input that is not valid, a bad `std_dev`, or a jump of the only output gives a status that is not 0. The status names the reason and `out` is not changed. Status 0 with a note is a warning, not an error.
- **Left out:** `rectangular_laminar_product` and `annular_laminar_product` have no measured form.

The example below calls both forms, checks the status and reads the note. It compiles with `cc -std=c99 -I include example.c lib/libricemath_fluid_friction_capi.a -ldl -lpthread -lm`.

<!-- measured example, compiled by tests/c_release_uncertain.rs -->
```c
#include <stdio.h>
#include "ricemath_fluid_friction_uncertain.h"

static int show(double re, double ed) {
    double plain = 0.0;
    rm_measured_out out = {0.0, 0.0, 0};
    const char *detail = NULL;
    rm_measured re_m = {re, 1e3};
    rm_measured ed_m = {ed, 1e-5};
    int32_t status = rm_friction_colebrook(re, ed, &plain);
    if (status != 0) {
        return 1;
    }
    status = rm_friction_colebrook_u(re_m, ed_m, &out, &detail);
    if (status != 0) {
        printf("error %d (%s)\n", (int)status, detail ? detail : "");
        return 1;
    }
    printf("plain %.6f measured %.6f +/- %.6f", plain, out.value, out.std_dev);
    if (out.note != 0) {
        printf(" note: %s", rm_friction_note_text(out.note));
    }
    printf("\n");
    return 0;
}

int main(void) {
    return show(1e5, 1e-3) | show(1e5, 1e-5);
}
```

### Lower-level form: arrays

Each function that has a measured form also has `rm_friction_<name>_propagate` (and `_f32`). It takes arrays and can use correlated inputs.

```c
int32_t rm_friction_colebrook_propagate(const double *x, const double *std_dev,
    const double *correlation, double *out_value, double *out_std_dev,
    int32_t *out_note, double *out_grad, const char **error_detail);
```

- **Array order:** `x` and `std_dev` hold N values in the order of the plain arguments (`re`, then `ed` for `colebrook`).
- **Correlations:** `correlation` is NULL for independent inputs, or an N by N symmetric matrix in row-major order with 1 on the diagonal. A matrix that is not valid gives status 8 (`RM_FRICTION_BAD_CORRELATION`).
- **Output:** one result goes to `out_value[0]`, `out_std_dev[0]` and `out_note[0]`. Output memory is written only when the status is 0.
- **Gradients:** `out_grad` is NULL or an array of N partial derivatives of the result, in input order. It also gives the derivative for an input with `std_dev` 0 (an exact input).
- **Statuses:** 7 is a bad `std_dev` (the input is encoded as `7 + 256 * (k + 1)`), 8 a bad correlation matrix and 9 an unavailable output. Read the note after status 0, as for the measured calls.

Not in this language: alshul_1952_propagate, alshul_1952_u, avci_karagoz_2009_propagate, avci_karagoz_2009_u, barr_1981_propagate, barr_1981_u, blasius_propagate, blasius_u, brkic_2011_1_propagate, brkic_2011_1_u, brkic_2011_2_propagate, brkic_2011_2_u, buzzelli_2008_propagate, buzzelli_2008_u, chen_1979_propagate, chen_1979_u, churchill_1973_propagate, churchill_1973_u, churchill_1977_propagate, churchill_1977_u, clamond_propagate, clamond_u, colebrook_propagate, colebrook_u, darcy_weisbach_propagate, darcy_weisbach_u, eck_1973_propagate, eck_1973_u, fang_2011_propagate, fang_2011_u, friction_factor_propagate, friction_factor_u, friction_factor_with_propagate, friction_factor_with_u, haaland_propagate, haaland_u, jain_1976_propagate, jain_1976_u, laminar_propagate, laminar_u, manadilli_1997_propagate, manadilli_1997_u, moody_propagate, moody_u, one_phase_dp_propagate, one_phase_dp_u, papaevangelo_2010_propagate, papaevangelo_2010_u, prandtl_von_karman_nikuradse_propagate, prandtl_von_karman_nikuradse_u, rao_kumar_2007_propagate, rao_kumar_2007_u, romeo_2002_propagate, romeo_2002_u, round_1980_propagate, round_1980_u, serghides_1_propagate, serghides_1_u, serghides_2_propagate, serghides_2_u, shacham_1980_propagate, shacham_1980_u, sonnad_goudar_2006_propagate, sonnad_goudar_2006_u, swamee_jain_1976_propagate, swamee_jain_1976_u, tsal_1989_propagate, tsal_1989_u, von_karman_propagate, von_karman_u, wood_1966_propagate, wood_1966_u, zigrang_sylvester_1_propagate, zigrang_sylvester_1_u, zigrang_sylvester_2_propagate, zigrang_sylvester_2_u

---
**[justanyone.com](https://justanyone.com)** is the home page of Kevin J. Rice, who makes this library.

Copyright (c) 2026 Kevin J. Rice. Licensed under the [MIT licence](https://github.com/ricemath/ricemath-fluid-friction/blob/main/LICENSE-MIT) or the [Apache Licence 2.0](https://github.com/ricemath/ricemath-fluid-friction/blob/main/LICENSE-APACHE), at your option.

<!-- user-page -->

## Number types

The plain functions take `double`. The `_f32` functions take `float` and write a
`float`. The `_ratio` functions take `rm_ratio { int64_t num; int64_t den; }`
for each real input. The `_i64` functions take `int64_t` for each real input;
an `int32_t` fits without loss. Method identifiers keep their existing type.
All functions keep the status return and output-pointer convention. An error
leaves the output unchanged, and a null output pointer returns status 3.

C can silently convert an `int64_t` to `double`, including integers above 2^53.
Use `_i64` to check that conversion. For example, 2^53 + 1 returns an input
error. Ratio inputs with denominator zero also return an input error. A ratio
that simplifies to an integer receives the same precision check. Other ratios
round once to double. The current index marks every ratio result as rounded,
so `_ratio` and `_i64` write a `double`; no current function returns an exact
`rm_ratio` result. An exact result that cannot fit in `rm_ratio` would be an error.

Each of these calls returns status 0 and writes 0.5:

```c
double value = 0.0;
float single = 0.0f;
rm_friction_laminar(128.0, &value);
rm_friction_laminar_f32(128.0f, &single);
rm_friction_laminar_ratio((rm_ratio){128, 1}, &value);
rm_friction_laminar_i64(INT64_C(128), &value);
```

A finite real value above the range of `float` cannot be passed as a finite
`_f32` input; supply a double to the plain function. Overflow and invalid inputs
follow the existing function's errors. The existing f32 functions keep their
original evaluation and rounding.

The batch functions `friction_factor_with_batch`, `friction_factor_batch` and
`darcy_weisbach_batch` have no C binding or caller work-buffer convention, so
none of these forms is exported. `batch_kernel` has no real parameter or C
binding. `pipe_pressure_drop` keeps its plain and f32 records: its ratio and
integer forms are absent because C has no ratio record layout. The generated
[coverage list](c-number-forms.tsv) records the index rows and omissions.
