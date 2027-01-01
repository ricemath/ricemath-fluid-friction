# ricemath-fluid-friction, for MATLAB and Octave

**Languages:** [Rust](https://github.com/ricemath/ricemath-fluid-friction/blob/main/README.md) | [Go](https://github.com/ricemath/ricemath-fluid-friction/blob/main/go/README.md) | [Python](https://github.com/ricemath/ricemath-fluid-friction/blob/main/python/README.md) | [JavaScript and TypeScript](https://github.com/ricemath/ricemath-fluid-friction/blob/main/wasm/js/README.md) | [C](https://github.com/ricemath/ricemath-fluid-friction/blob/main/docs/c-api.md) | [R](https://github.com/ricemath/ricemath-fluid-friction/blob/main/r/README.md) | [Perl](https://github.com/ricemath/ricemath-fluid-friction/blob/main/docs/perl.md) | [Java](https://github.com/ricemath/ricemath-fluid-friction/blob/main/java/README.md) | [Ada](https://github.com/ricemath/ricemath-fluid-friction/blob/main/docs/ada.md) | [Kotlin](https://github.com/ricemath/ricemath-fluid-friction/blob/main/kotlin/README.md) | [Fortran](https://github.com/ricemath/ricemath-fluid-friction/blob/main/fortran/README.md) | [MATLAB and Octave](https://github.com/ricemath/ricemath-fluid-friction/blob/main/docs/matlab.md) | [C# and .NET](https://github.com/ricemath/ricemath-fluid-friction/blob/main/csharp/README.md) | [Excel](https://github.com/ricemath/ricemath-fluid-friction/blob/main/docs/excel.md) | [PHP](https://github.com/ricemath/ricemath-fluid-friction/blob/main/php/README.md) | [Swift](https://github.com/ricemath/ricemath-fluid-friction/blob/main/swift/README.md) | [Visual Basic](https://github.com/ricemath/ricemath-fluid-friction/blob/main/vb/README.md) | [COBOL](https://github.com/ricemath/ricemath-fluid-friction/blob/main/cobol/README.md)

Water, oil and air rub against the wall of a pipe when they flow. This rubbing wastes some of the push that moves the fluid. This library tells you how strong the rubbing is. It gives you one number, the *friction factor*. It can also turn that number into a *pressure drop*, which is the pressure that the fluid loses along the pipe. An engineer who sizes a pump, a plumber who picks a pipe size, and a student who does homework can all use it. For example, you can ask: "Water flows at 10 kg every second in a smooth pipe that is 0.1 m wide and 1 m long. How much pressure does it lose?" The answer is about 63.4 Pa.

This page is for the `ricemath.fluidfriction` package. It has 38 functions. Each function takes arrays and gives arrays. It works in MATLAB and in Octave.

## Install

There is no registry install command for these MATLAB and Octave functions. Build the package from a checkout. A checkout is a copy of the repository on your computer.

- Platform: the build in this page is for Linux. On other systems, change the name of the static library and the link flags.
- Octave: version 8.0.0 or later, with its development headers. The tests run in Octave.
- MATLAB: a MATLAB with a supported C compiler. The `mex` command below uses the `-R2018a` interface. The MATLAB build is not tested by the automatic checks.
- Tools for both: Rust and Cargo, a C compiler and Python 3.
- Import line: there is none. Add the folders to the path (see below) and call the functions by their full name, `ricemath.fluidfriction.<function>`.

### What differs between MATLAB and Octave

- Build: Octave builds the MEX file with `mkoctfile`. MATLAB builds it with `mex`.
- Package: Octave can install a package with `pkg install`. MATLAB uses the folders directly.
- Calls, results and errors are the same in both.

### Build with Octave

From the repository root, with Rust, Cargo, Octave >= 8.0.0, its development headers, a C compiler and Python 3 (for package indexing) installed, run these Linux build commands:

```sh
nice -n 10 cargo build --offline --locked -j 2 --release -p ricemath-fluid-friction-capi
mkdir -p target/matlab
CFLAGS="-std=c99 -Wall -Wextra -Werror" mkoctfile --mex -Icapi/include -Imatlab/src -Imatlab/generated matlab/src/mex_core.c target/release/libricemath_fluid_friction_capi.a -ldl -lpthread -lm -o target/matlab/ricemath_fluidfriction_mex.mex
```

In Octave, from the repository root (absolute paths also survive `run` changing the current directory):

```octave
addpath(fullfile(pwd(), 'matlab', 'src'), ...
        fullfile(pwd(), 'matlab', 'generated'), fullfile(pwd(), 'target', 'matlab'));
fd = ricemath.fluidfriction.colebrook(1e5, 1e-4);
run('matlab/examples/example.m');
addpath(fullfile(pwd(), 'matlab', 'pkg'));
out_dir = tempname();
archive = build_pkg(out_dir, fullfile(pwd(), 'target', 'matlab', ...
                                    'ricemath_fluidfriction_mex.mex'));
pkg('install', '-local', archive);
pkg('load', 'ricemath-fluidfriction');
```

`build_pkg` returns the absolute path of `ricemath-fluidfriction-0.1.1.tar.gz`. It stages the source helpers, generated namespace, supplied MEX binary, DESCRIPTION, INDEX and both licences under `out_dir`, removes staging on exit, and leaves the archive. Choose a directory outside the checkout; output inside the source tree is rejected. The package contains a prebuilt binary for the current platform and Octave ABI, so build it again for another platform. Loading the package adds its installed functions to the path; remove checkout binding paths when testing the installed copy. Use `pkg uninstall ricemath-fluidfriction` to remove it.

The package layout and metadata follow the installed Octave manual pages [Creating Packages](https://docs.octave.org/latest/Creating-Packages.html), [The DESCRIPTION File](https://docs.octave.org/latest/The-DESCRIPTION-File.html), [The INDEX File](https://docs.octave.org/latest/The-INDEX-File.html) and [Installing and Removing Packages](https://docs.octave.org/latest/Installing-and-Removing-Packages.html).

### Build with MATLAB

First build the release C library with Cargo as above. For Linux MATLAB, run this command from the repository root:

```matlab
mex('-R2018a', '-Icapi/include', '-Imatlab/src', '-Imatlab/generated', ...
    'matlab/src/mex_core.c', 'target/release/libricemath_fluid_friction_capi.a', ...
    '-ldl', '-lpthread', '-lm', '-outdir', 'target/matlab', ...
    '-output', 'ricemath_fluidfriction_mex');
```

Create `target/matlab` first. Adapt the static library name and system link flags on other platforms. Add `matlab/src`, `matlab/generated` and `target/matlab` to the MATLAB path, using the absolute `addpath` form above. This command needs your MATLAB licence and compiler setup. You can also run `checkcode`. Octave's `build_pkg` and `pkg` are for Octave only; MATLAB uses the directories directly.

## Quick start

The first program gets results. Its last call shows an error in the two-output form.

Source: [matlab/examples/example.m](https://github.com/ricemath/ricemath-fluid-friction/blob/main/matlab/examples/example.m).

```matlab
% Darcy friction and pressure drop through the native library.
% Copyright (c) 2026 Kevin J. Rice
fprintf('Laminar: %.12g\n', ricemath.fluidfriction.laminar(1000));
fprintf('Colebrook: %.12g\n', ricemath.fluidfriction.colebrook(1e5, 1e-4));
fprintf('Haaland single: %.12g\n', ricemath.fluidfriction.haaland(single(1e5), single(1e-4)));
fprintf('Default: %.12g\n', ricemath.fluidfriction.friction_factor(1e5, 1e-4));
fprintf('Pressure drop (Pa): %.12g\n', ...
        ricemath.fluidfriction.one_phase_dp(10, 1000, 1e-5, 0.1, 0, 1));
[value, err] = ricemath.fluidfriction.laminar(-1);
fprintf('Error: %s, %s: %s\n', err.kind_name, err.name, err.reason);
```

<!-- expected output of matlab/examples/example.m -->
```text
Laminar: 0.064
Colebrook: 0.0185138660775
Haaland single: 0.0182650573552
Default: 0.0185138660775
Pressure drop (Pa): 63.434473211
Error: invalid_input, re: must be finite and greater than 0
```

The second program shows an error that stops the program. The one-output form throws an exception. `try` and `catch` handle it.

```matlab
try
    ricemath.fluidfriction.laminar(-1);
catch exception
    fprintf('%s\n', exception.identifier);
end
```

Printed result:

```text
ricemath:fluidfriction:invalid_input
```

## Functions

All functions are in `ricemath.fluidfriction`. Click a name to go to its section. `ricemath.fluidfriction.version()` gives the version text. `ricemath.fluidfriction.functions()` gives a cell row of the 38 function names.

The C function `rm_friction_pipe_pressure_drop` has no form in MATLAB and Octave. It gives a record of several results; the single functions that it joins are in this language.

Not in this language: avci_karagoz_2009_propagate, avci_karagoz_2009_u, barr_1981_propagate, barr_1981_u, blasius_propagate, blasius_u, brkic_2011_1_propagate, brkic_2011_1_u, brkic_2011_2_propagate, brkic_2011_2_u, buzzelli_2008_propagate, buzzelli_2008_u, clamond_propagate, clamond_u, darcy_weisbach_propagate, darcy_weisbach_u, fang_2011_propagate, fang_2011_u, friction_factor_propagate, friction_factor_u, friction_factor_with_propagate, friction_factor_with_u, haaland_propagate, haaland_u, laminar_propagate, laminar_u, manadilli_1997_propagate, manadilli_1997_u, name, one_phase_dp_propagate, one_phase_dp_u, papaevangelo_2010_propagate, papaevangelo_2010_u, prandtl_von_karman_nikuradse_propagate, prandtl_von_karman_nikuradse_u, rao_kumar_2007_propagate, rao_kumar_2007_u, romeo_2002_propagate, romeo_2002_u, round_1980_propagate, round_1980_u, serghides_1_propagate, serghides_1_u, serghides_2_propagate, serghides_2_u, shacham_1980_propagate, shacham_1980_u, sonnad_goudar_2006_propagate, sonnad_goudar_2006_u, tsal_1989_propagate, tsal_1989_u, von_karman_propagate, von_karman_u, zigrang_sylvester_1_propagate, zigrang_sylvester_1_u, zigrang_sylvester_2_propagate, zigrang_sylvester_2_u

| Function | Group | What it gives |
|---|---|---|
| [`laminar`](#laminar) | Exact and limiting solutions | Tells you the friction factor for slow, smooth flow. |
| [`colebrook`](#colebrook) | Exact and limiting solutions | Tells you the friction factor for swirling flow in a pipe with a rough wall, from the standard Colebrook equation. |
| [`clamond`](#clamond) | Exact and limiting solutions | Tells you the friction factor for swirling flow. |
| [`blasius`](#blasius) | Exact and limiting solutions | Tells you the friction factor for swirling flow in a smooth pipe, with a simple formula. |
| [`prandtl_von_karman_nikuradse`](#prandtl_von_karman_nikuradse) | Exact and limiting solutions | Tells you the friction factor for swirling flow in a perfectly smooth pipe, from a well known equation. |
| [`von_karman`](#von_karman) | Exact and limiting solutions | Tells you the friction factor for a very rough pipe when the flow is extremely fast. |
| [`moody`](#moody) | Explicit formulas, 1947 to 1973 | Tells you the friction factor for swirling flow in a rough pipe, with the formula of Moody (1947). |
| [`alshul_1952`](#alshul_1952) | Explicit formulas, 1947 to 1973 | Tells you the friction factor for swirling flow in a rough pipe, with the formula of Alshul (1952). |
| [`wood_1966`](#wood_1966) | Explicit formulas, 1947 to 1973 | Tells you the friction factor for swirling flow in a rough pipe, with the formula of Wood (1966). |
| [`churchill_1973`](#churchill_1973) | Explicit formulas, 1947 to 1973 | Tells you the friction factor for swirling flow in a rough pipe, with the formula of Churchill (1973). |
| [`eck_1973`](#eck_1973) | Explicit formulas, 1947 to 1973 | Tells you the friction factor for swirling flow in a rough pipe, with the formula of Eck (1973). |
| [`jain_1976`](#jain_1976) | Explicit formulas, 1976 to 1980 | Tells you the friction factor for swirling flow in a rough pipe, with the formula of Jain (1976). |
| [`swamee_jain_1976`](#swamee_jain_1976) | Explicit formulas, 1976 to 1980 | Tells you the friction factor for swirling flow in a rough pipe, with the formula of Swamee and Jain (1976). |
| [`churchill_1977`](#churchill_1977) | Explicit formulas, 1976 to 1980 | Tells you the friction factor for swirling flow in a rough pipe, with the formula of Churchill (1977). |
| [`chen_1979`](#chen_1979) | Explicit formulas, 1976 to 1980 | Tells you the friction factor for swirling flow in a rough pipe, with the formula of Chen (1979). |
| [`round_1980`](#round_1980) | Explicit formulas, 1976 to 1980 | Tells you the friction factor for swirling flow in a rough pipe, with the formula of Round (1980). |
| [`shacham_1980`](#shacham_1980) | Explicit formulas, 1980 to 1983 | Tells you the friction factor for swirling flow in a rough pipe, with the formula of Shacham (1980). |
| [`barr_1981`](#barr_1981) | Explicit formulas, 1980 to 1983 | Tells you the friction factor for swirling flow in a rough pipe, with the formula of Barr (1981). |
| [`zigrang_sylvester_1`](#zigrang_sylvester_1) | Explicit formulas, 1980 to 1983 | Tells you the friction factor for swirling flow in a rough pipe, with the formula of Zigrang and Sylvester (1982), first formula. |
| [`zigrang_sylvester_2`](#zigrang_sylvester_2) | Explicit formulas, 1980 to 1983 | Tells you the friction factor for swirling flow in a rough pipe, with the formula of Zigrang and Sylvester (1982), second formula. |
| [`haaland`](#haaland) | Explicit formulas, 1980 to 1983 | Tells you the friction factor for swirling flow in a rough pipe, with the formula of Haaland (1983). |
| [`serghides_1`](#serghides_1) | Explicit formulas, 1984 to 2002 | Tells you the friction factor for swirling flow in a rough pipe, with the formula of Serghides (1984), first formula. |
| [`serghides_2`](#serghides_2) | Explicit formulas, 1984 to 2002 | Tells you the friction factor for swirling flow in a rough pipe, with the formula of Serghides (1984), second formula. |
| [`tsal_1989`](#tsal_1989) | Explicit formulas, 1984 to 2002 | Tells you the friction factor for swirling flow in a rough pipe, with the formula of Tsal (1989). |
| [`manadilli_1997`](#manadilli_1997) | Explicit formulas, 1984 to 2002 | Tells you the friction factor for swirling flow in a rough pipe, with the formula of Manadilli (1997). |
| [`romeo_2002`](#romeo_2002) | Explicit formulas, 1984 to 2002 | Tells you the friction factor for swirling flow in a rough pipe, with the formula of Romeo (2002). |
| [`sonnad_goudar_2006`](#sonnad_goudar_2006) | Explicit formulas, 2006 to 2009 | Tells you the friction factor for swirling flow in a rough pipe, with the formula of Sonnad and Goudar (2006). |
| [`rao_kumar_2007`](#rao_kumar_2007) | Explicit formulas, 2006 to 2009 | Tells you the friction factor for swirling flow in a rough pipe, with the formula of Rao and Kumar (2007). |
| [`buzzelli_2008`](#buzzelli_2008) | Explicit formulas, 2006 to 2009 | Tells you the friction factor for swirling flow in a rough pipe, with the formula of Buzzelli (2008). |
| [`avci_karagoz_2009`](#avci_karagoz_2009) | Explicit formulas, 2006 to 2009 | Tells you the friction factor for swirling flow in a rough pipe, with the formula of Avci and Karagoz (2009). |
| [`papaevangelo_2010`](#papaevangelo_2010) | Explicit formulas, 2010 to 2011 | Tells you the friction factor for swirling flow in a rough pipe, with the formula of Papaevangelo (2010). |
| [`brkic_2011_1`](#brkic_2011_1) | Explicit formulas, 2010 to 2011 | Tells you the friction factor for swirling flow in a rough pipe, with the formula of Brkic (2011), first formula. |
| [`brkic_2011_2`](#brkic_2011_2) | Explicit formulas, 2010 to 2011 | Tells you the friction factor for swirling flow in a rough pipe, with the formula of Brkic (2011), second formula. |
| [`fang_2011`](#fang_2011) | Explicit formulas, 2010 to 2011 | Tells you the friction factor for swirling flow in a rough pipe, with the formula of Fang (2011). |
| [`friction_factor`](#friction_factor) | Choosing a method | Tells you the friction factor when you do not care which formula is used. |
| [`friction_factor_with`](#friction_factor_with) | Choosing a method | Tells you the friction factor with the method that you pick. |
| [`darcy_weisbach`](#darcy_weisbach) | Pressure drop | Tells you how much pressure the fluid loses along a pipe, when you already know the friction factor and the speed. |
| [`one_phase_dp`](#one_phase_dp) | Pressure drop | Tells you how much pressure a single liquid or gas loses along a round pipe, when you know how much flows and what the fluid is. |

### `laminar`

- **In plain words:** Tells you the friction factor for slow, smooth flow. You need it when the Reynolds number is below about 2040.
- **Call:**
  ```matlab
  value = ricemath.fluidfriction.laminar(re);
  [value, err] = ricemath.fluidfriction.laminar(re);
  ```
- **Inputs:** Each input is a full, real `double` or `single` array. Sizes of 1 broadcast.

  | Name | Type | Unit | Meaning | Limits |
  |---|---|---|---|---|
  | `re` | `double` or `single` array | none | the Reynolds number | It must be a finite number greater than 0. |
- **Result:** The Darcy friction factor, a number with no unit, greater than 0. In MATLAB and Octave it is an array that has the broadcast size of the inputs. Its unit is none (no unit). It is `double`, or `single` when any input is `single`.
- **Errors:**
  - `ricemath:fluidfriction:invalid_input`: `re` is not a finite number or is 0 or less. Correct the input that `err.name` names.
  - `ricemath:fluidfriction:no_value`: the formula gives no positive finite number. Change the inputs so that the result is a positive finite number.
  - Any bad array type or size gives `ricemath:fluidfriction:invalid_input` too.
- **Example:** The first line uses `double`. The second line uses `single`.

  ```matlab
  fprintf('%.12g\n', ricemath.fluidfriction.laminar(1000));
  fprintf('%.12g\n', ricemath.fluidfriction.laminar(single(1000)));
  ```

  Printed result:

  ```text
  0.064
  0.0640000030398
  ```
- **Method:** It divides 64 by the Reynolds number.

### `colebrook`

- **In plain words:** Tells you the friction factor for swirling flow in a pipe with a rough wall, from the standard Colebrook equation. Use it when you want the exact answer and not an estimate.
- **Call:**
  ```matlab
  value = ricemath.fluidfriction.colebrook(re, ed);
  [value, err] = ricemath.fluidfriction.colebrook(re, ed);
  ```
- **Inputs:** Each input is a full, real `double` or `single` array. Sizes of 1 broadcast.

  | Name | Type | Unit | Meaning | Limits |
  |---|---|---|---|---|
  | `re` | `double` or `single` array | none | the Reynolds number | It must be a finite number greater than 0. |
  | `ed` | `double` or `single` array | none | the relative roughness (roughness divided by diameter) | It must be a finite number of 0 or more. |
- **Result:** The Darcy friction factor, a number with no unit, greater than 0. In MATLAB and Octave it is an array that has the broadcast size of the inputs. Its unit is none (no unit). It is `double`, or `single` when any input is `single`.
- **Errors:**
  - `ricemath:fluidfriction:invalid_input`: `re` or `ed` is not a finite number, `re` is 0 or less, or `ed` is less than 0. Correct the input that `err.name` names.
  - `ricemath:fluidfriction:no_value`: the formula gives no positive finite number. Change the inputs so that the result is a positive finite number.
  - Any bad array type or size gives `ricemath:fluidfriction:invalid_input` too.
- **Example:** The first line uses `double`. The second line uses `single`.

  ```matlab
  fprintf('%.12g\n', ricemath.fluidfriction.colebrook(100000, 0.0001));
  fprintf('%.12g\n', ricemath.fluidfriction.colebrook(single(100000), single(0.0001)));
  ```

  Printed result:

  ```text
  0.0185138660775
  0.0185138657689
  ```
- **Method:** It solves the Colebrook equation with the Lambert W function.

### `clamond`

- **In plain words:** Tells you the friction factor for swirling flow. It is almost as exact as `colebrook` and it is faster. It is the best choice for most work.
- **Call:**
  ```matlab
  value = ricemath.fluidfriction.clamond(re, ed);
  [value, err] = ricemath.fluidfriction.clamond(re, ed);
  ```
- **Inputs:** Each input is a full, real `double` or `single` array. Sizes of 1 broadcast.

  | Name | Type | Unit | Meaning | Limits |
  |---|---|---|---|---|
  | `re` | `double` or `single` array | none | the Reynolds number | It must be a finite number greater than 0. |
  | `ed` | `double` or `single` array | none | the relative roughness (roughness divided by diameter) | It must be a finite number of 0 or more. |
- **Result:** The Darcy friction factor, a number with no unit, greater than 0. In MATLAB and Octave it is an array that has the broadcast size of the inputs. Its unit is none (no unit). It is `double`, or `single` when any input is `single`.
- **Errors:**
  - `ricemath:fluidfriction:invalid_input`: `re` or `ed` is not a finite number, `re` is 0 or less, or `ed` is less than 0. Correct the input that `err.name` names.
  - `ricemath:fluidfriction:no_value`: the formula gives no positive finite number. Change the inputs so that the result is a positive finite number.
  - Any bad array type or size gives `ricemath:fluidfriction:invalid_input` too.
- **Example:** The first line uses `double`. The second line uses `single`.

  ```matlab
  fprintf('%.12g\n', ricemath.fluidfriction.clamond(100000, 0.0001));
  fprintf('%.12g\n', ricemath.fluidfriction.clamond(single(100000), single(0.0001)));
  ```

  Printed result:

  ```text
  0.0185138660775
  0.0185138639063
  ```
- **Method:** It solves the Colebrook equation with a short, fast series of steps (the method of Clamond).

### `blasius`

- **In plain words:** Tells you the friction factor for swirling flow in a smooth pipe, with a simple formula. Use it when the wall is very smooth.
- **Call:**
  ```matlab
  value = ricemath.fluidfriction.blasius(re);
  [value, err] = ricemath.fluidfriction.blasius(re);
  ```
- **Inputs:** Each input is a full, real `double` or `single` array. Sizes of 1 broadcast.

  | Name | Type | Unit | Meaning | Limits |
  |---|---|---|---|---|
  | `re` | `double` or `single` array | none | the Reynolds number | It must be a finite number greater than 0. The formula was made for 3000 to 200000. |
- **Result:** The Darcy friction factor, a number with no unit, greater than 0. It ignores the roughness. In MATLAB and Octave it is an array that has the broadcast size of the inputs. Its unit is none (no unit). It is `double`, or `single` when any input is `single`.
- **Errors:**
  - `ricemath:fluidfriction:invalid_input`: `re` is not a finite number or is 0 or less. Correct the input that `err.name` names.
  - `ricemath:fluidfriction:no_value`: the formula gives no positive finite number. Change the inputs so that the result is a positive finite number.
  - Any bad array type or size gives `ricemath:fluidfriction:invalid_input` too.
- **Example:** The first line uses `double`. The second line uses `single`.

  ```matlab
  fprintf('%.12g\n', ricemath.fluidfriction.blasius(10000));
  fprintf('%.12g\n', ricemath.fluidfriction.blasius(single(10000)));
  ```

  Printed result:

  ```text
  0.03164
  0.0316400006413
  ```
- **Method:** It divides 0.3164 by the fourth root of the Reynolds number.

### `prandtl_von_karman_nikuradse`

- **In plain words:** Tells you the friction factor for swirling flow in a perfectly smooth pipe, from a well known equation. Use it when you need a smooth-pipe value that is more exact than `blasius`.
- **Call:**
  ```matlab
  value = ricemath.fluidfriction.prandtl_von_karman_nikuradse(re);
  [value, err] = ricemath.fluidfriction.prandtl_von_karman_nikuradse(re);
  ```
- **Inputs:** Each input is a full, real `double` or `single` array. Sizes of 1 broadcast.

  | Name | Type | Unit | Meaning | Limits |
  |---|---|---|---|---|
  | `re` | `double` or `single` array | none | the Reynolds number | It must be a finite number greater than 0. |
- **Result:** The Darcy friction factor, a number with no unit, greater than 0. It ignores the roughness. In MATLAB and Octave it is an array that has the broadcast size of the inputs. Its unit is none (no unit). It is `double`, or `single` when any input is `single`.
- **Errors:**
  - `ricemath:fluidfriction:invalid_input`: `re` is not a finite number or is 0 or less. Correct the input that `err.name` names.
  - `ricemath:fluidfriction:no_value`: the formula gives no positive finite number. Change the inputs so that the result is a positive finite number.
  - Any bad array type or size gives `ricemath:fluidfriction:invalid_input` too.
- **Example:** The first line uses `double`. The second line uses `single`.

  ```matlab
  fprintf('%.12g\n', ricemath.fluidfriction.prandtl_von_karman_nikuradse(100000));
  fprintf('%.12g\n', ricemath.fluidfriction.prandtl_von_karman_nikuradse(single(100000)));
  ```

  Printed result:

  ```text
  0.0179897730843
  0.0179897733033
  ```
- **Method:** It solves the Prandtl-von Karman-Nikuradse equation with the Lambert W function.

### `von_karman`

- **In plain words:** Tells you the friction factor for a very rough pipe when the flow is extremely fast. At that point only the roughness matters, and the speed does not.
- **Call:**
  ```matlab
  value = ricemath.fluidfriction.von_karman(ed);
  [value, err] = ricemath.fluidfriction.von_karman(ed);
  ```
- **Inputs:** Each input is a full, real `double` or `single` array. Sizes of 1 broadcast.

  | Name | Type | Unit | Meaning | Limits |
  |---|---|---|---|---|
  | `ed` | `double` or `single` array | none | the relative roughness (roughness divided by diameter) | It must be a finite number of 0 or more. The value 0 gives no result. |
- **Result:** The Darcy friction factor, a number with no unit, greater than 0. In MATLAB and Octave it is an array that has the broadcast size of the inputs. Its unit is none (no unit). It is `double`, or `single` when any input is `single`.
- **Errors:**
  - `ricemath:fluidfriction:invalid_input`: `ed` is not a finite number or is less than 0. Correct the input that `err.name` names.
  - `ricemath:fluidfriction:no_value`: the formula gives no positive finite number, for example when `ed` is 0. Change the inputs so that the result is a positive finite number.
  - Any bad array type or size gives `ricemath:fluidfriction:invalid_input` too.
- **Example:** The first line uses `double`. The second line uses `single`.

  ```matlab
  fprintf('%.12g\n', ricemath.fluidfriction.von_karman(0.0001));
  fprintf('%.12g\n', ricemath.fluidfriction.von_karman(single(0.0001)));
  ```

  Printed result:

  ```text
  0.0119797970833
  0.011979797855
  ```
- **Method:** It uses the von Karman equation, which depends only on the relative roughness.

### `moody`

- **In plain words:** Tells you the friction factor for swirling flow in a rough pipe, with the formula of Moody (1947). You need it when you want to compare this formula with others, or to repeat a published result.
- **Call:**
  ```matlab
  value = ricemath.fluidfriction.moody(re, ed);
  [value, err] = ricemath.fluidfriction.moody(re, ed);
  ```
- **Inputs:** Each input is a full, real `double` or `single` array. Sizes of 1 broadcast.

  | Name | Type | Unit | Meaning | Limits |
  |---|---|---|---|---|
  | `re` | `double` or `single` array | none | the Reynolds number | It must be a finite number greater than 0. Best range: 4000 to 100 million; roughness 0 to below 0.01. |
  | `ed` | `double` or `single` array | none | the relative roughness (roughness divided by diameter) | It must be a finite number of 0 or more. |
- **Result:** The Darcy friction factor, a number with no unit, greater than 0. In MATLAB and Octave it is an array that has the broadcast size of the inputs. Its unit is none (no unit). It is `double`, or `single` when any input is `single`.
- **Errors:**
  - `ricemath:fluidfriction:invalid_input`: `re` or `ed` is not a finite number, `re` is 0 or less, or `ed` is less than 0. Correct the input that `err.name` names.
  - `ricemath:fluidfriction:no_value`: the formula gives no positive finite number. Change the inputs so that the result is a positive finite number.
  - Any bad array type or size gives `ricemath:fluidfriction:invalid_input` too.
- **Example:** The first line uses `double`. The second line uses `single`.

  ```matlab
  fprintf('%.12g\n', ricemath.fluidfriction.moody(100000, 0.0001));
  fprintf('%.12g\n', ricemath.fluidfriction.moody(single(100000), single(0.0001)));
  ```

  Printed result:

  ```text
  0.0180918566681
  0.0180918555707
  ```
- **Method:** It uses the formula of Moody (1947), written as one expression.

### `alshul_1952`

- **In plain words:** Tells you the friction factor for swirling flow in a rough pipe, with the formula of Alshul (1952). You need it when you want to compare this formula with others, or to repeat a published result.
- **Call:**
  ```matlab
  value = ricemath.fluidfriction.alshul_1952(re, ed);
  [value, err] = ricemath.fluidfriction.alshul_1952(re, ed);
  ```
- **Inputs:** Each input is a full, real `double` or `single` array. Sizes of 1 broadcast.

  | Name | Type | Unit | Meaning | Limits |
  |---|---|---|---|---|
  | `re` | `double` or `single` array | none | the Reynolds number | It must be a finite number greater than 0. The author gave no range. |
  | `ed` | `double` or `single` array | none | the relative roughness (roughness divided by diameter) | It must be a finite number of 0 or more. |
- **Result:** The Darcy friction factor, a number with no unit, greater than 0. In MATLAB and Octave it is an array that has the broadcast size of the inputs. Its unit is none (no unit). It is `double`, or `single` when any input is `single`.
- **Errors:**
  - `ricemath:fluidfriction:invalid_input`: `re` or `ed` is not a finite number, `re` is 0 or less, or `ed` is less than 0. Correct the input that `err.name` names.
  - `ricemath:fluidfriction:no_value`: the formula gives no positive finite number. Change the inputs so that the result is a positive finite number.
  - Any bad array type or size gives `ricemath:fluidfriction:invalid_input` too.
- **Example:** The first line uses `double`. The second line uses `single`.

  ```matlab
  fprintf('%.12g\n', ricemath.fluidfriction.alshul_1952(100000, 0.0001));
  fprintf('%.12g\n', ricemath.fluidfriction.alshul_1952(single(100000), single(0.0001)));
  ```

  Printed result:

  ```text
  0.0183829978257
  0.0183829981834
  ```
- **Method:** It uses the formula of Alshul (1952), written as one expression.

### `wood_1966`

- **In plain words:** Tells you the friction factor for swirling flow in a rough pipe, with the formula of Wood (1966). You need it when you want to compare this formula with others, or to repeat a published result.
- **Call:**
  ```matlab
  value = ricemath.fluidfriction.wood_1966(re, ed);
  [value, err] = ricemath.fluidfriction.wood_1966(re, ed);
  ```
- **Inputs:** Each input is a full, real `double` or `single` array. Sizes of 1 broadcast.

  | Name | Type | Unit | Meaning | Limits |
  |---|---|---|---|---|
  | `re` | `double` or `single` array | none | the Reynolds number | It must be a finite number greater than 0. Best range: 4000 to 50 million; roughness 0.00001 to 0.04. |
  | `ed` | `double` or `single` array | none | the relative roughness (roughness divided by diameter) | It must be a finite number of 0 or more. |
- **Result:** The Darcy friction factor, a number with no unit, greater than 0. In MATLAB and Octave it is an array that has the broadcast size of the inputs. Its unit is none (no unit). It is `double`, or `single` when any input is `single`.
- **Errors:**
  - `ricemath:fluidfriction:invalid_input`: `re` or `ed` is not a finite number, `re` is 0 or less, or `ed` is less than 0. Correct the input that `err.name` names.
  - `ricemath:fluidfriction:no_value`: the formula gives no positive finite number. Change the inputs so that the result is a positive finite number.
  - Any bad array type or size gives `ricemath:fluidfriction:invalid_input` too.
- **Example:** The first line uses `double`. The second line uses `single`.

  ```matlab
  fprintf('%.12g\n', ricemath.fluidfriction.wood_1966(100000, 0.0001));
  fprintf('%.12g\n', ricemath.fluidfriction.wood_1966(single(100000), single(0.0001)));
  ```

  Printed result:

  ```text
  0.0215875705601
  0.0215875692666
  ```
- **Method:** It uses the formula of Wood (1966), written as one expression.

### `churchill_1973`

- **In plain words:** Tells you the friction factor for swirling flow in a rough pipe, with the formula of Churchill (1973). You need it when you want to compare this formula with others, or to repeat a published result.
- **Call:**
  ```matlab
  value = ricemath.fluidfriction.churchill_1973(re, ed);
  [value, err] = ricemath.fluidfriction.churchill_1973(re, ed);
  ```
- **Inputs:** Each input is a full, real `double` or `single` array. Sizes of 1 broadcast.

  | Name | Type | Unit | Meaning | Limits |
  |---|---|---|---|---|
  | `re` | `double` or `single` array | none | the Reynolds number | It must be a finite number greater than 0. The author gave no range. |
  | `ed` | `double` or `single` array | none | the relative roughness (roughness divided by diameter) | It must be a finite number of 0 or more. |
- **Result:** The Darcy friction factor, a number with no unit, greater than 0. In MATLAB and Octave it is an array that has the broadcast size of the inputs. Its unit is none (no unit). It is `double`, or `single` when any input is `single`.
- **Errors:**
  - `ricemath:fluidfriction:invalid_input`: `re` or `ed` is not a finite number, `re` is 0 or less, or `ed` is less than 0. Correct the input that `err.name` names.
  - `ricemath:fluidfriction:no_value`: the formula gives no positive finite number. Change the inputs so that the result is a positive finite number.
  - Any bad array type or size gives `ricemath:fluidfriction:invalid_input` too.
- **Example:** The first line uses `double`. The second line uses `single`.

  ```matlab
  fprintf('%.12g\n', ricemath.fluidfriction.churchill_1973(100000, 0.0001));
  fprintf('%.12g\n', ricemath.fluidfriction.churchill_1973(single(100000), single(0.0001)));
  ```

  Printed result:

  ```text
  0.0184670869448
  0.018467085436
  ```
- **Method:** It uses the formula of Churchill (1973), written as one expression.

### `eck_1973`

- **In plain words:** Tells you the friction factor for swirling flow in a rough pipe, with the formula of Eck (1973). You need it when you want to compare this formula with others, or to repeat a published result.
- **Call:**
  ```matlab
  value = ricemath.fluidfriction.eck_1973(re, ed);
  [value, err] = ricemath.fluidfriction.eck_1973(re, ed);
  ```
- **Inputs:** Each input is a full, real `double` or `single` array. Sizes of 1 broadcast.

  | Name | Type | Unit | Meaning | Limits |
  |---|---|---|---|---|
  | `re` | `double` or `single` array | none | the Reynolds number | It must be a finite number greater than 0. The author gave no range. |
  | `ed` | `double` or `single` array | none | the relative roughness (roughness divided by diameter) | It must be a finite number of 0 or more. |
- **Result:** The Darcy friction factor, a number with no unit, greater than 0. In MATLAB and Octave it is an array that has the broadcast size of the inputs. Its unit is none (no unit). It is `double`, or `single` when any input is `single`.
- **Errors:**
  - `ricemath:fluidfriction:invalid_input`: `re` or `ed` is not a finite number, `re` is 0 or less, or `ed` is less than 0. Correct the input that `err.name` names.
  - `ricemath:fluidfriction:no_value`: the formula gives no positive finite number. Change the inputs so that the result is a positive finite number.
  - Any bad array type or size gives `ricemath:fluidfriction:invalid_input` too.
- **Example:** The first line uses `double`. The second line uses `single`.

  ```matlab
  fprintf('%.12g\n', ricemath.fluidfriction.eck_1973(100000, 0.0001));
  fprintf('%.12g\n', ricemath.fluidfriction.eck_1973(single(100000), single(0.0001)));
  ```

  Printed result:

  ```text
  0.0177566697349
  0.0177566688508
  ```
- **Method:** It uses the formula of Eck (1973), written as one expression.

### `jain_1976`

- **In plain words:** Tells you the friction factor for swirling flow in a rough pipe, with the formula of Jain (1976). You need it when you want to compare this formula with others, or to repeat a published result.
- **Call:**
  ```matlab
  value = ricemath.fluidfriction.jain_1976(re, ed);
  [value, err] = ricemath.fluidfriction.jain_1976(re, ed);
  ```
- **Inputs:** Each input is a full, real `double` or `single` array. Sizes of 1 broadcast.

  | Name | Type | Unit | Meaning | Limits |
  |---|---|---|---|---|
  | `re` | `double` or `single` array | none | the Reynolds number | It must be a finite number greater than 0. Best range: 5000 to 10 million; roughness 0.00004 to 0.05. |
  | `ed` | `double` or `single` array | none | the relative roughness (roughness divided by diameter) | It must be a finite number of 0 or more. |
- **Result:** The Darcy friction factor, a number with no unit, greater than 0. In MATLAB and Octave it is an array that has the broadcast size of the inputs. Its unit is none (no unit). It is `double`, or `single` when any input is `single`.
- **Errors:**
  - `ricemath:fluidfriction:invalid_input`: `re` or `ed` is not a finite number, `re` is 0 or less, or `ed` is less than 0. Correct the input that `err.name` names.
  - `ricemath:fluidfriction:no_value`: the formula gives no positive finite number. Change the inputs so that the result is a positive finite number.
  - Any bad array type or size gives `ricemath:fluidfriction:invalid_input` too.
- **Example:** The first line uses `double`. The second line uses `single`.

  ```matlab
  fprintf('%.12g\n', ricemath.fluidfriction.jain_1976(100000, 0.0001));
  fprintf('%.12g\n', ricemath.fluidfriction.jain_1976(single(100000), single(0.0001)));
  ```

  Printed result:

  ```text
  0.0184365603127
  0.0184365622699
  ```
- **Method:** It uses the formula of Jain (1976), written as one expression.

### `swamee_jain_1976`

- **In plain words:** Tells you the friction factor for swirling flow in a rough pipe, with the formula of Swamee and Jain (1976). You need it when you want to compare this formula with others, or to repeat a published result.
- **Call:**
  ```matlab
  value = ricemath.fluidfriction.swamee_jain_1976(re, ed);
  [value, err] = ricemath.fluidfriction.swamee_jain_1976(re, ed);
  ```
- **Inputs:** Each input is a full, real `double` or `single` array. Sizes of 1 broadcast.

  | Name | Type | Unit | Meaning | Limits |
  |---|---|---|---|---|
  | `re` | `double` or `single` array | none | the Reynolds number | It must be a finite number greater than 0. Best range: 5000 to 100 million; roughness 0.000001 to 0.05. |
  | `ed` | `double` or `single` array | none | the relative roughness (roughness divided by diameter) | It must be a finite number of 0 or more. |
- **Result:** The Darcy friction factor, a number with no unit, greater than 0. In MATLAB and Octave it is an array that has the broadcast size of the inputs. Its unit is none (no unit). It is `double`, or `single` when any input is `single`.
- **Errors:**
  - `ricemath:fluidfriction:invalid_input`: `re` or `ed` is not a finite number, `re` is 0 or less, or `ed` is less than 0. Correct the input that `err.name` names.
  - `ricemath:fluidfriction:no_value`: the formula gives no positive finite number. Change the inputs so that the result is a positive finite number.
  - Any bad array type or size gives `ricemath:fluidfriction:invalid_input` too.
- **Example:** The first line uses `double`. The second line uses `single`.

  ```matlab
  fprintf('%.12g\n', ricemath.fluidfriction.swamee_jain_1976(100000, 0.0001));
  fprintf('%.12g\n', ricemath.fluidfriction.swamee_jain_1976(single(100000), single(0.0001)));
  ```

  Printed result:

  ```text
  0.0184524244319
  0.018452424556
  ```
- **Method:** It uses the formula of Swamee and Jain (1976), written as one expression.

### `churchill_1977`

- **In plain words:** Tells you the friction factor for swirling flow in a rough pipe, with the formula of Churchill (1977). You need it when you want to compare this formula with others, or to repeat a published result.
- **Call:**
  ```matlab
  value = ricemath.fluidfriction.churchill_1977(re, ed);
  [value, err] = ricemath.fluidfriction.churchill_1977(re, ed);
  ```
- **Inputs:** Each input is a full, real `double` or `single` array. Sizes of 1 broadcast.

  | Name | Type | Unit | Meaning | Limits |
  |---|---|---|---|---|
  | `re` | `double` or `single` array | none | the Reynolds number | It must be a finite number greater than 0. The author gave no range. |
  | `ed` | `double` or `single` array | none | the relative roughness (roughness divided by diameter) | It must be a finite number of 0 or more. |
- **Result:** The Darcy friction factor, a number with no unit, greater than 0. In MATLAB and Octave it is an array that has the broadcast size of the inputs. Its unit is none (no unit). It is `double`, or `single` when any input is `single`.
- **Errors:**
  - `ricemath:fluidfriction:invalid_input`: `re` or `ed` is not a finite number, `re` is 0 or less, or `ed` is less than 0. Correct the input that `err.name` names.
  - `ricemath:fluidfriction:no_value`: the formula gives no positive finite number. Change the inputs so that the result is a positive finite number.
  - Any bad array type or size gives `ricemath:fluidfriction:invalid_input` too.
- **Example:** The first line uses `double`. The second line uses `single`.

  ```matlab
  fprintf('%.12g\n', ricemath.fluidfriction.churchill_1977(100000, 0.0001));
  fprintf('%.12g\n', ricemath.fluidfriction.churchill_1977(single(100000), single(0.0001)));
  ```

  Printed result:

  ```text
  0.0184626245663
  0.0184626244009
  ```
- **Method:** It uses the formula of Churchill (1977), written as one expression.

### `chen_1979`

- **In plain words:** Tells you the friction factor for swirling flow in a rough pipe, with the formula of Chen (1979). You need it when you want to compare this formula with others, or to repeat a published result.
- **Call:**
  ```matlab
  value = ricemath.fluidfriction.chen_1979(re, ed);
  [value, err] = ricemath.fluidfriction.chen_1979(re, ed);
  ```
- **Inputs:** Each input is a full, real `double` or `single` array. Sizes of 1 broadcast.

  | Name | Type | Unit | Meaning | Limits |
  |---|---|---|---|---|
  | `re` | `double` or `single` array | none | the Reynolds number | It must be a finite number greater than 0. Best range: 4000 to 400 million; roughness 0.0000001 to 0.05. |
  | `ed` | `double` or `single` array | none | the relative roughness (roughness divided by diameter) | It must be a finite number of 0 or more. |
- **Result:** The Darcy friction factor, a number with no unit, greater than 0. In MATLAB and Octave it is an array that has the broadcast size of the inputs. Its unit is none (no unit). It is `double`, or `single` when any input is `single`.
- **Errors:**
  - `ricemath:fluidfriction:invalid_input`: `re` or `ed` is not a finite number, `re` is 0 or less, or `ed` is less than 0. Correct the input that `err.name` names.
  - `ricemath:fluidfriction:no_value`: the formula gives no positive finite number. Change the inputs so that the result is a positive finite number.
  - Any bad array type or size gives `ricemath:fluidfriction:invalid_input` too.
- **Example:** The first line uses `double`. The second line uses `single`.

  ```matlab
  fprintf('%.12g\n', ricemath.fluidfriction.chen_1979(100000, 0.0001));
  fprintf('%.12g\n', ricemath.fluidfriction.chen_1979(single(100000), single(0.0001)));
  ```

  Printed result:

  ```text
  0.0185528175075
  0.0185528174043
  ```
- **Method:** It uses the formula of Chen (1979), written as one expression.

### `round_1980`

- **In plain words:** Tells you the friction factor for swirling flow in a rough pipe, with the formula of Round (1980). You need it when you want to compare this formula with others, or to repeat a published result.
- **Call:**
  ```matlab
  value = ricemath.fluidfriction.round_1980(re, ed);
  [value, err] = ricemath.fluidfriction.round_1980(re, ed);
  ```
- **Inputs:** Each input is a full, real `double` or `single` array. Sizes of 1 broadcast.

  | Name | Type | Unit | Meaning | Limits |
  |---|---|---|---|---|
  | `re` | `double` or `single` array | none | the Reynolds number | It must be a finite number greater than 0. Best range: 4000 to 400 million; roughness 0 to 0.05. |
  | `ed` | `double` or `single` array | none | the relative roughness (roughness divided by diameter) | It must be a finite number of 0 or more. |
- **Result:** The Darcy friction factor, a number with no unit, greater than 0. In MATLAB and Octave it is an array that has the broadcast size of the inputs. Its unit is none (no unit). It is `double`, or `single` when any input is `single`.
- **Errors:**
  - `ricemath:fluidfriction:invalid_input`: `re` or `ed` is not a finite number, `re` is 0 or less, or `ed` is less than 0. Correct the input that `err.name` names.
  - `ricemath:fluidfriction:no_value`: the formula gives no positive finite number. Change the inputs so that the result is a positive finite number.
  - Any bad array type or size gives `ricemath:fluidfriction:invalid_input` too.
- **Example:** The first line uses `double`. The second line uses `single`.

  ```matlab
  fprintf('%.12g\n', ricemath.fluidfriction.round_1980(100000, 0.0001));
  fprintf('%.12g\n', ricemath.fluidfriction.round_1980(single(100000), single(0.0001)));
  ```

  Printed result:

  ```text
  0.0183147539124
  0.018314756453
  ```
- **Method:** It uses the formula of Round (1980), written as one expression.

### `shacham_1980`

- **In plain words:** Tells you the friction factor for swirling flow in a rough pipe, with the formula of Shacham (1980). You need it when you want to compare this formula with others, or to repeat a published result.
- **Call:**
  ```matlab
  value = ricemath.fluidfriction.shacham_1980(re, ed);
  [value, err] = ricemath.fluidfriction.shacham_1980(re, ed);
  ```
- **Inputs:** Each input is a full, real `double` or `single` array. Sizes of 1 broadcast.

  | Name | Type | Unit | Meaning | Limits |
  |---|---|---|---|---|
  | `re` | `double` or `single` array | none | the Reynolds number | It must be a finite number greater than 0. Best range: 4000 to 400 million. |
  | `ed` | `double` or `single` array | none | the relative roughness (roughness divided by diameter) | It must be a finite number of 0 or more. |
- **Result:** The Darcy friction factor, a number with no unit, greater than 0. In MATLAB and Octave it is an array that has the broadcast size of the inputs. Its unit is none (no unit). It is `double`, or `single` when any input is `single`.
- **Errors:**
  - `ricemath:fluidfriction:invalid_input`: `re` or `ed` is not a finite number, `re` is 0 or less, or `ed` is less than 0. Correct the input that `err.name` names.
  - `ricemath:fluidfriction:no_value`: the formula gives no positive finite number. Change the inputs so that the result is a positive finite number.
  - Any bad array type or size gives `ricemath:fluidfriction:invalid_input` too.
- **Example:** The first line uses `double`. The second line uses `single`.

  ```matlab
  fprintf('%.12g\n', ricemath.fluidfriction.shacham_1980(100000, 0.0001));
  fprintf('%.12g\n', ricemath.fluidfriction.shacham_1980(single(100000), single(0.0001)));
  ```

  Printed result:

  ```text
  0.018606412151
  0.0186064112931
  ```
- **Method:** It uses the formula of Shacham (1980), written as one expression.

### `barr_1981`

- **In plain words:** Tells you the friction factor for swirling flow in a rough pipe, with the formula of Barr (1981). You need it when you want to compare this formula with others, or to repeat a published result.
- **Call:**
  ```matlab
  value = ricemath.fluidfriction.barr_1981(re, ed);
  [value, err] = ricemath.fluidfriction.barr_1981(re, ed);
  ```
- **Inputs:** Each input is a full, real `double` or `single` array. Sizes of 1 broadcast.

  | Name | Type | Unit | Meaning | Limits |
  |---|---|---|---|---|
  | `re` | `double` or `single` array | none | the Reynolds number | It must be a finite number greater than 0. The author gave no range. |
  | `ed` | `double` or `single` array | none | the relative roughness (roughness divided by diameter) | It must be a finite number of 0 or more. |
- **Result:** The Darcy friction factor, a number with no unit, greater than 0. In MATLAB and Octave it is an array that has the broadcast size of the inputs. Its unit is none (no unit). It is `double`, or `single` when any input is `single`.
- **Errors:**
  - `ricemath:fluidfriction:invalid_input`: `re` or `ed` is not a finite number, `re` is 0 or less, or `ed` is less than 0. Correct the input that `err.name` names.
  - `ricemath:fluidfriction:no_value`: the formula gives no positive finite number. Change the inputs so that the result is a positive finite number.
  - Any bad array type or size gives `ricemath:fluidfriction:invalid_input` too.
- **Example:** The first line uses `double`. The second line uses `single`.

  ```matlab
  fprintf('%.12g\n', ricemath.fluidfriction.barr_1981(100000, 0.0001));
  fprintf('%.12g\n', ricemath.fluidfriction.barr_1981(single(100000), single(0.0001)));
  ```

  Printed result:

  ```text
  0.0184983603278
  0.018498359248
  ```
- **Method:** It uses the formula of Barr (1981), written as one expression.

### `zigrang_sylvester_1`

- **In plain words:** Tells you the friction factor for swirling flow in a rough pipe, with the formula of Zigrang and Sylvester (1982), first formula. You need it when you want to compare this formula with others, or to repeat a published result.
- **Call:**
  ```matlab
  value = ricemath.fluidfriction.zigrang_sylvester_1(re, ed);
  [value, err] = ricemath.fluidfriction.zigrang_sylvester_1(re, ed);
  ```
- **Inputs:** Each input is a full, real `double` or `single` array. Sizes of 1 broadcast.

  | Name | Type | Unit | Meaning | Limits |
  |---|---|---|---|---|
  | `re` | `double` or `single` array | none | the Reynolds number | It must be a finite number greater than 0. Best range: 4000 to 100 million; roughness 0.00004 to 0.05. |
  | `ed` | `double` or `single` array | none | the relative roughness (roughness divided by diameter) | It must be a finite number of 0 or more. |
- **Result:** The Darcy friction factor, a number with no unit, greater than 0. In MATLAB and Octave it is an array that has the broadcast size of the inputs. Its unit is none (no unit). It is `double`, or `single` when any input is `single`.
- **Errors:**
  - `ricemath:fluidfriction:invalid_input`: `re` or `ed` is not a finite number, `re` is 0 or less, or `ed` is less than 0. Correct the input that `err.name` names.
  - `ricemath:fluidfriction:no_value`: the formula gives no positive finite number. Change the inputs so that the result is a positive finite number.
  - Any bad array type or size gives `ricemath:fluidfriction:invalid_input` too.
- **Example:** The first line uses `double`. The second line uses `single`.

  ```matlab
  fprintf('%.12g\n', ricemath.fluidfriction.zigrang_sylvester_1(100000, 0.0001));
  fprintf('%.12g\n', ricemath.fluidfriction.zigrang_sylvester_1(single(100000), single(0.0001)));
  ```

  Printed result:

  ```text
  0.018646892426
  0.0186468902975
  ```
- **Method:** It uses the formula of Zigrang and Sylvester (1982), first formula, written as one expression.

### `zigrang_sylvester_2`

- **In plain words:** Tells you the friction factor for swirling flow in a rough pipe, with the formula of Zigrang and Sylvester (1982), second formula. You need it when you want to compare this formula with others, or to repeat a published result.
- **Call:**
  ```matlab
  value = ricemath.fluidfriction.zigrang_sylvester_2(re, ed);
  [value, err] = ricemath.fluidfriction.zigrang_sylvester_2(re, ed);
  ```
- **Inputs:** Each input is a full, real `double` or `single` array. Sizes of 1 broadcast.

  | Name | Type | Unit | Meaning | Limits |
  |---|---|---|---|---|
  | `re` | `double` or `single` array | none | the Reynolds number | It must be a finite number greater than 0. Best range: 4000 to 100 million; roughness 0.00004 to 0.05. |
  | `ed` | `double` or `single` array | none | the relative roughness (roughness divided by diameter) | It must be a finite number of 0 or more. |
- **Result:** The Darcy friction factor, a number with no unit, greater than 0. In MATLAB and Octave it is an array that has the broadcast size of the inputs. Its unit is none (no unit). It is `double`, or `single` when any input is `single`.
- **Errors:**
  - `ricemath:fluidfriction:invalid_input`: `re` or `ed` is not a finite number, `re` is 0 or less, or `ed` is less than 0. Correct the input that `err.name` names.
  - `ricemath:fluidfriction:no_value`: the formula gives no positive finite number. Change the inputs so that the result is a positive finite number.
  - Any bad array type or size gives `ricemath:fluidfriction:invalid_input` too.
- **Example:** The first line uses `double`. The second line uses `single`.

  ```matlab
  fprintf('%.12g\n', ricemath.fluidfriction.zigrang_sylvester_2(100000, 0.0001));
  fprintf('%.12g\n', ricemath.fluidfriction.zigrang_sylvester_2(single(100000), single(0.0001)));
  ```

  Printed result:

  ```text
  0.0185002131236
  0.0185002144426
  ```
- **Method:** It uses the formula of Zigrang and Sylvester (1982), second formula, written as one expression.

### `haaland`

- **In plain words:** Tells you the friction factor for swirling flow in a rough pipe, with the formula of Haaland (1983). You need it when you want to compare this formula with others, or to repeat a published result.
- **Call:**
  ```matlab
  value = ricemath.fluidfriction.haaland(re, ed);
  [value, err] = ricemath.fluidfriction.haaland(re, ed);
  ```
- **Inputs:** Each input is a full, real `double` or `single` array. Sizes of 1 broadcast.

  | Name | Type | Unit | Meaning | Limits |
  |---|---|---|---|---|
  | `re` | `double` or `single` array | none | the Reynolds number | It must be a finite number greater than 0. Best range: 4000 to 100 million; roughness 0.000001 to 0.05. |
  | `ed` | `double` or `single` array | none | the relative roughness (roughness divided by diameter) | It must be a finite number of 0 or more. |
- **Result:** The Darcy friction factor, a number with no unit, greater than 0. In MATLAB and Octave it is an array that has the broadcast size of the inputs. Its unit is none (no unit). It is `double`, or `single` when any input is `single`.
- **Errors:**
  - `ricemath:fluidfriction:invalid_input`: `re` or `ed` is not a finite number, `re` is 0 or less, or `ed` is less than 0. Correct the input that `err.name` names.
  - `ricemath:fluidfriction:no_value`: the formula gives no positive finite number. Change the inputs so that the result is a positive finite number.
  - Any bad array type or size gives `ricemath:fluidfriction:invalid_input` too.
- **Example:** The first line uses `double`. The second line uses `single`.

  ```matlab
  fprintf('%.12g\n', ricemath.fluidfriction.haaland(100000, 0.0001));
  fprintf('%.12g\n', ricemath.fluidfriction.haaland(single(100000), single(0.0001)));
  ```

  Printed result:

  ```text
  0.0182650530148
  0.0182650573552
  ```
- **Method:** It uses the formula of Haaland (1983), written as one expression.

### `serghides_1`

- **In plain words:** Tells you the friction factor for swirling flow in a rough pipe, with the formula of Serghides (1984), first formula. You need it when you want to compare this formula with others, or to repeat a published result.
- **Call:**
  ```matlab
  value = ricemath.fluidfriction.serghides_1(re, ed);
  [value, err] = ricemath.fluidfriction.serghides_1(re, ed);
  ```
- **Inputs:** Each input is a full, real `double` or `single` array. Sizes of 1 broadcast.

  | Name | Type | Unit | Meaning | Limits |
  |---|---|---|---|---|
  | `re` | `double` or `single` array | none | the Reynolds number | It must be a finite number greater than 0. The author gave no range. |
  | `ed` | `double` or `single` array | none | the relative roughness (roughness divided by diameter) | It must be a finite number of 0 or more. |
- **Result:** The Darcy friction factor, a number with no unit, greater than 0. In MATLAB and Octave it is an array that has the broadcast size of the inputs. Its unit is none (no unit). It is `double`, or `single` when any input is `single`.
- **Errors:**
  - `ricemath:fluidfriction:invalid_input`: `re` or `ed` is not a finite number, `re` is 0 or less, or `ed` is less than 0. Correct the input that `err.name` names.
  - `ricemath:fluidfriction:no_value`: the formula gives no positive finite number. Change the inputs so that the result is a positive finite number.
  - Any bad array type or size gives `ricemath:fluidfriction:invalid_input` too.
- **Example:** The first line uses `double`. The second line uses `single`.

  ```matlab
  fprintf('%.12g\n', ricemath.fluidfriction.serghides_1(100000, 0.0001));
  fprintf('%.12g\n', ricemath.fluidfriction.serghides_1(single(100000), single(0.0001)));
  ```

  Printed result:

  ```text
  0.0185135898318
  0.0185135900974
  ```
- **Method:** It uses the formula of Serghides (1984), first formula, written as one expression.

### `serghides_2`

- **In plain words:** Tells you the friction factor for swirling flow in a rough pipe, with the formula of Serghides (1984), second formula. You need it when you want to compare this formula with others, or to repeat a published result.
- **Call:**
  ```matlab
  value = ricemath.fluidfriction.serghides_2(re, ed);
  [value, err] = ricemath.fluidfriction.serghides_2(re, ed);
  ```
- **Inputs:** Each input is a full, real `double` or `single` array. Sizes of 1 broadcast.

  | Name | Type | Unit | Meaning | Limits |
  |---|---|---|---|---|
  | `re` | `double` or `single` array | none | the Reynolds number | It must be a finite number greater than 0. The author gave no range. |
  | `ed` | `double` or `single` array | none | the relative roughness (roughness divided by diameter) | It must be a finite number of 0 or more. |
- **Result:** The Darcy friction factor, a number with no unit, greater than 0. In MATLAB and Octave it is an array that has the broadcast size of the inputs. Its unit is none (no unit). It is `double`, or `single` when any input is `single`.
- **Errors:**
  - `ricemath:fluidfriction:invalid_input`: `re` or `ed` is not a finite number, `re` is 0 or less, or `ed` is less than 0. Correct the input that `err.name` names.
  - `ricemath:fluidfriction:no_value`: the formula gives no positive finite number. Change the inputs so that the result is a positive finite number.
  - Any bad array type or size gives `ricemath:fluidfriction:invalid_input` too.
- **Example:** The first line uses `double`. The second line uses `single`.

  ```matlab
  fprintf('%.12g\n', ricemath.fluidfriction.serghides_2(100000, 0.0001));
  fprintf('%.12g\n', ricemath.fluidfriction.serghides_2(single(100000), single(0.0001)));
  ```

  Printed result:

  ```text
  0.0184863775607
  0.0184863768518
  ```
- **Method:** It uses the formula of Serghides (1984), second formula, written as one expression.

### `tsal_1989`

- **In plain words:** Tells you the friction factor for swirling flow in a rough pipe, with the formula of Tsal (1989). You need it when you want to compare this formula with others, or to repeat a published result.
- **Call:**
  ```matlab
  value = ricemath.fluidfriction.tsal_1989(re, ed);
  [value, err] = ricemath.fluidfriction.tsal_1989(re, ed);
  ```
- **Inputs:** Each input is a full, real `double` or `single` array. Sizes of 1 broadcast.

  | Name | Type | Unit | Meaning | Limits |
  |---|---|---|---|---|
  | `re` | `double` or `single` array | none | the Reynolds number | It must be a finite number greater than 0. Best range: 4000 to 100 million; roughness 0 to 0.05. |
  | `ed` | `double` or `single` array | none | the relative roughness (roughness divided by diameter) | It must be a finite number of 0 or more. |
- **Result:** The Darcy friction factor, a number with no unit, greater than 0. In MATLAB and Octave it is an array that has the broadcast size of the inputs. Its unit is none (no unit). It is `double`, or `single` when any input is `single`.
- **Errors:**
  - `ricemath:fluidfriction:invalid_input`: `re` or `ed` is not a finite number, `re` is 0 or less, or `ed` is less than 0. Correct the input that `err.name` names.
  - `ricemath:fluidfriction:no_value`: the formula gives no positive finite number. Change the inputs so that the result is a positive finite number.
  - Any bad array type or size gives `ricemath:fluidfriction:invalid_input` too.
- **Example:** The first line uses `double`. The second line uses `single`.

  ```matlab
  fprintf('%.12g\n', ricemath.fluidfriction.tsal_1989(100000, 0.0001));
  fprintf('%.12g\n', ricemath.fluidfriction.tsal_1989(single(100000), single(0.0001)));
  ```

  Printed result:

  ```text
  0.0183829978257
  0.0183829981834
  ```
- **Method:** It uses the formula of Tsal (1989), written as one expression.

### `manadilli_1997`

- **In plain words:** Tells you the friction factor for swirling flow in a rough pipe, with the formula of Manadilli (1997). You need it when you want to compare this formula with others, or to repeat a published result.
- **Call:**
  ```matlab
  value = ricemath.fluidfriction.manadilli_1997(re, ed);
  [value, err] = ricemath.fluidfriction.manadilli_1997(re, ed);
  ```
- **Inputs:** Each input is a full, real `double` or `single` array. Sizes of 1 broadcast.

  | Name | Type | Unit | Meaning | Limits |
  |---|---|---|---|---|
  | `re` | `double` or `single` array | none | the Reynolds number | It must be a finite number greater than 0. Best range: 5245 to 100 million; roughness 0 to 0.05. |
  | `ed` | `double` or `single` array | none | the relative roughness (roughness divided by diameter) | It must be a finite number of 0 or more. |
- **Result:** The Darcy friction factor, a number with no unit, greater than 0. In MATLAB and Octave it is an array that has the broadcast size of the inputs. Its unit is none (no unit). It is `double`, or `single` when any input is `single`.
- **Errors:**
  - `ricemath:fluidfriction:invalid_input`: `re` or `ed` is not a finite number, `re` is 0 or less, or `ed` is less than 0. Correct the input that `err.name` names.
  - `ricemath:fluidfriction:no_value`: the formula gives no positive finite number. Change the inputs so that the result is a positive finite number.
  - Any bad array type or size gives `ricemath:fluidfriction:invalid_input` too.
- **Example:** The first line uses `double`. The second line uses `single`.

  ```matlab
  fprintf('%.12g\n', ricemath.fluidfriction.manadilli_1997(100000, 0.0001));
  fprintf('%.12g\n', ricemath.fluidfriction.manadilli_1997(single(100000), single(0.0001)));
  ```

  Printed result:

  ```text
  0.0185696464972
  0.0185696519911
  ```
- **Method:** It uses the formula of Manadilli (1997), written as one expression.

### `romeo_2002`

- **In plain words:** Tells you the friction factor for swirling flow in a rough pipe, with the formula of Romeo (2002). You need it when you want to compare this formula with others, or to repeat a published result.
- **Call:**
  ```matlab
  value = ricemath.fluidfriction.romeo_2002(re, ed);
  [value, err] = ricemath.fluidfriction.romeo_2002(re, ed);
  ```
- **Inputs:** Each input is a full, real `double` or `single` array. Sizes of 1 broadcast.

  | Name | Type | Unit | Meaning | Limits |
  |---|---|---|---|---|
  | `re` | `double` or `single` array | none | the Reynolds number | It must be a finite number greater than 0. Best range: 3000 to 150 million; roughness 0 to 0.05. |
  | `ed` | `double` or `single` array | none | the relative roughness (roughness divided by diameter) | It must be a finite number of 0 or more. |
- **Result:** The Darcy friction factor, a number with no unit, greater than 0. In MATLAB and Octave it is an array that has the broadcast size of the inputs. Its unit is none (no unit). It is `double`, or `single` when any input is `single`.
- **Errors:**
  - `ricemath:fluidfriction:invalid_input`: `re` or `ed` is not a finite number, `re` is 0 or less, or `ed` is less than 0. Correct the input that `err.name` names.
  - `ricemath:fluidfriction:no_value`: the formula gives no positive finite number. Change the inputs so that the result is a positive finite number.
  - Any bad array type or size gives `ricemath:fluidfriction:invalid_input` too.
- **Example:** The first line uses `double`. The second line uses `single`.

  ```matlab
  fprintf('%.12g\n', ricemath.fluidfriction.romeo_2002(100000, 0.0001));
  fprintf('%.12g\n', ricemath.fluidfriction.romeo_2002(single(100000), single(0.0001)));
  ```

  Printed result:

  ```text
  0.0185302912197
  0.0185302905738
  ```
- **Method:** It uses the formula of Romeo (2002), written as one expression.

### `sonnad_goudar_2006`

- **In plain words:** Tells you the friction factor for swirling flow in a rough pipe, with the formula of Sonnad and Goudar (2006). You need it when you want to compare this formula with others, or to repeat a published result.
- **Call:**
  ```matlab
  value = ricemath.fluidfriction.sonnad_goudar_2006(re, ed);
  [value, err] = ricemath.fluidfriction.sonnad_goudar_2006(re, ed);
  ```
- **Inputs:** Each input is a full, real `double` or `single` array. Sizes of 1 broadcast.

  | Name | Type | Unit | Meaning | Limits |
  |---|---|---|---|---|
  | `re` | `double` or `single` array | none | the Reynolds number | It must be a finite number greater than 0. Best range: 4000 to 100 million; roughness 0.000001 to 0.05. |
  | `ed` | `double` or `single` array | none | the relative roughness (roughness divided by diameter) | It must be a finite number of 0 or more. |
- **Result:** The Darcy friction factor, a number with no unit, greater than 0. In MATLAB and Octave it is an array that has the broadcast size of the inputs. Its unit is none (no unit). It is `double`, or `single` when any input is `single`.
- **Errors:**
  - `ricemath:fluidfriction:invalid_input`: `re` or `ed` is not a finite number, `re` is 0 or less, or `ed` is less than 0. Correct the input that `err.name` names.
  - `ricemath:fluidfriction:no_value`: the formula gives no positive finite number. Change the inputs so that the result is a positive finite number.
  - Any bad array type or size gives `ricemath:fluidfriction:invalid_input` too.
- **Example:** The first line uses `double`. The second line uses `single`.

  ```matlab
  fprintf('%.12g\n', ricemath.fluidfriction.sonnad_goudar_2006(100000, 0.0001));
  fprintf('%.12g\n', ricemath.fluidfriction.sonnad_goudar_2006(single(100000), single(0.0001)));
  ```

  Printed result:

  ```text
  0.0185971269898
  0.0185971278697
  ```
- **Method:** It uses the formula of Sonnad and Goudar (2006), written as one expression.

### `rao_kumar_2007`

- **In plain words:** Tells you the friction factor for swirling flow in a rough pipe, with the formula of Rao and Kumar (2007). You need it when you want to compare this formula with others, or to repeat a published result.
- **Call:**
  ```matlab
  value = ricemath.fluidfriction.rao_kumar_2007(re, ed);
  [value, err] = ricemath.fluidfriction.rao_kumar_2007(re, ed);
  ```
- **Inputs:** Each input is a full, real `double` or `single` array. Sizes of 1 broadcast.

  | Name | Type | Unit | Meaning | Limits |
  |---|---|---|---|---|
  | `re` | `double` or `single` array | none | the Reynolds number | It must be a finite number greater than 0. The author gave no range. |
  | `ed` | `double` or `single` array | none | the relative roughness (roughness divided by diameter) | It must be a finite number of 0 or more. |
- **Result:** The Darcy friction factor, a number with no unit, greater than 0. In MATLAB and Octave it is an array that has the broadcast size of the inputs. Its unit is none (no unit). It is `double`, or `single` when any input is `single`.
- **Errors:**
  - `ricemath:fluidfriction:invalid_input`: `re` or `ed` is not a finite number, `re` is 0 or less, or `ed` is less than 0. Correct the input that `err.name` names.
  - `ricemath:fluidfriction:no_value`: the formula gives no positive finite number. Change the inputs so that the result is a positive finite number.
  - Any bad array type or size gives `ricemath:fluidfriction:invalid_input` too.
- **Example:** The first line uses `double`. The second line uses `single`.

  ```matlab
  fprintf('%.12g\n', ricemath.fluidfriction.rao_kumar_2007(100000, 0.0001));
  fprintf('%.12g\n', ricemath.fluidfriction.rao_kumar_2007(single(100000), single(0.0001)));
  ```

  Printed result:

  ```text
  0.011977593346
  0.0119775924832
  ```
- **Method:** It uses the formula of Rao and Kumar (2007), written as one expression.

### `buzzelli_2008`

- **In plain words:** Tells you the friction factor for swirling flow in a rough pipe, with the formula of Buzzelli (2008). You need it when you want to compare this formula with others, or to repeat a published result.
- **Call:**
  ```matlab
  value = ricemath.fluidfriction.buzzelli_2008(re, ed);
  [value, err] = ricemath.fluidfriction.buzzelli_2008(re, ed);
  ```
- **Inputs:** Each input is a full, real `double` or `single` array. Sizes of 1 broadcast.

  | Name | Type | Unit | Meaning | Limits |
  |---|---|---|---|---|
  | `re` | `double` or `single` array | none | the Reynolds number | It must be a finite number greater than 0. The author gave no range. |
  | `ed` | `double` or `single` array | none | the relative roughness (roughness divided by diameter) | It must be a finite number of 0 or more. |
- **Result:** The Darcy friction factor, a number with no unit, greater than 0. In MATLAB and Octave it is an array that has the broadcast size of the inputs. Its unit is none (no unit). It is `double`, or `single` when any input is `single`.
- **Errors:**
  - `ricemath:fluidfriction:invalid_input`: `re` or `ed` is not a finite number, `re` is 0 or less, or `ed` is less than 0. Correct the input that `err.name` names.
  - `ricemath:fluidfriction:no_value`: the formula gives no positive finite number. Change the inputs so that the result is a positive finite number.
  - Any bad array type or size gives `ricemath:fluidfriction:invalid_input` too.
- **Example:** The first line uses `double`. The second line uses `single`.

  ```matlab
  fprintf('%.12g\n', ricemath.fluidfriction.buzzelli_2008(100000, 0.0001));
  fprintf('%.12g\n', ricemath.fluidfriction.buzzelli_2008(single(100000), single(0.0001)));
  ```

  Printed result:

  ```text
  0.0185139484014
  0.0185139477253
  ```
- **Method:** It uses the formula of Buzzelli (2008), written as one expression.

### `avci_karagoz_2009`

- **In plain words:** Tells you the friction factor for swirling flow in a rough pipe, with the formula of Avci and Karagoz (2009). You need it when you want to compare this formula with others, or to repeat a published result.
- **Call:**
  ```matlab
  value = ricemath.fluidfriction.avci_karagoz_2009(re, ed);
  [value, err] = ricemath.fluidfriction.avci_karagoz_2009(re, ed);
  ```
- **Inputs:** Each input is a full, real `double` or `single` array. Sizes of 1 broadcast.

  | Name | Type | Unit | Meaning | Limits |
  |---|---|---|---|---|
  | `re` | `double` or `single` array | none | the Reynolds number | It must be a finite number greater than 0. The author gave no range. |
  | `ed` | `double` or `single` array | none | the relative roughness (roughness divided by diameter) | It must be a finite number of 0 or more. |
- **Result:** The Darcy friction factor, a number with no unit, greater than 0. In MATLAB and Octave it is an array that has the broadcast size of the inputs. Its unit is none (no unit). It is `double`, or `single` when any input is `single`.
- **Errors:**
  - `ricemath:fluidfriction:invalid_input`: `re` or `ed` is not a finite number, `re` is 0 or less, or `ed` is less than 0. Correct the input that `err.name` names.
  - `ricemath:fluidfriction:no_value`: the formula gives no positive finite number. Change the inputs so that the result is a positive finite number.
  - Any bad array type or size gives `ricemath:fluidfriction:invalid_input` too.
- **Example:** The first line uses `double`. The second line uses `single`.

  ```matlab
  fprintf('%.12g\n', ricemath.fluidfriction.avci_karagoz_2009(100000, 0.0001));
  fprintf('%.12g\n', ricemath.fluidfriction.avci_karagoz_2009(single(100000), single(0.0001)));
  ```

  Printed result:

  ```text
  0.0185705806107
  0.0185705777258
  ```
- **Method:** It uses the formula of Avci and Karagoz (2009), written as one expression.

### `papaevangelo_2010`

- **In plain words:** Tells you the friction factor for swirling flow in a rough pipe, with the formula of Papaevangelo (2010). You need it when you want to compare this formula with others, or to repeat a published result.
- **Call:**
  ```matlab
  value = ricemath.fluidfriction.papaevangelo_2010(re, ed);
  [value, err] = ricemath.fluidfriction.papaevangelo_2010(re, ed);
  ```
- **Inputs:** Each input is a full, real `double` or `single` array. Sizes of 1 broadcast.

  | Name | Type | Unit | Meaning | Limits |
  |---|---|---|---|---|
  | `re` | `double` or `single` array | none | the Reynolds number | It must be a finite number greater than 0. Best range: 10000 to 10 million; roughness 0.00001 to 0.001. |
  | `ed` | `double` or `single` array | none | the relative roughness (roughness divided by diameter) | It must be a finite number of 0 or more. |
- **Result:** The Darcy friction factor, a number with no unit, greater than 0. In MATLAB and Octave it is an array that has the broadcast size of the inputs. Its unit is none (no unit). It is `double`, or `single` when any input is `single`.
- **Errors:**
  - `ricemath:fluidfriction:invalid_input`: `re` or `ed` is not a finite number, `re` is 0 or less, or `ed` is less than 0. Correct the input that `err.name` names.
  - `ricemath:fluidfriction:no_value`: the formula gives no positive finite number. Change the inputs so that the result is a positive finite number.
  - Any bad array type or size gives `ricemath:fluidfriction:invalid_input` too.
- **Example:** The first line uses `double`. The second line uses `single`.

  ```matlab
  fprintf('%.12g\n', ricemath.fluidfriction.papaevangelo_2010(100000, 0.0001));
  fprintf('%.12g\n', ricemath.fluidfriction.papaevangelo_2010(single(100000), single(0.0001)));
  ```

  Printed result:

  ```text
  0.0185251284215
  0.0185251273215
  ```
- **Method:** It uses the formula of Papaevangelo (2010), written as one expression.

### `brkic_2011_1`

- **In plain words:** Tells you the friction factor for swirling flow in a rough pipe, with the formula of Brkic (2011), first formula. You need it when you want to compare this formula with others, or to repeat a published result.
- **Call:**
  ```matlab
  value = ricemath.fluidfriction.brkic_2011_1(re, ed);
  [value, err] = ricemath.fluidfriction.brkic_2011_1(re, ed);
  ```
- **Inputs:** Each input is a full, real `double` or `single` array. Sizes of 1 broadcast.

  | Name | Type | Unit | Meaning | Limits |
  |---|---|---|---|---|
  | `re` | `double` or `single` array | none | the Reynolds number | It must be a finite number greater than 0. The author gave no range. |
  | `ed` | `double` or `single` array | none | the relative roughness (roughness divided by diameter) | It must be a finite number of 0 or more. |
- **Result:** The Darcy friction factor, a number with no unit, greater than 0. In MATLAB and Octave it is an array that has the broadcast size of the inputs. Its unit is none (no unit). It is `double`, or `single` when any input is `single`.
- **Errors:**
  - `ricemath:fluidfriction:invalid_input`: `re` or `ed` is not a finite number, `re` is 0 or less, or `ed` is less than 0. Correct the input that `err.name` names.
  - `ricemath:fluidfriction:no_value`: the formula gives no positive finite number. Change the inputs so that the result is a positive finite number.
  - Any bad array type or size gives `ricemath:fluidfriction:invalid_input` too.
- **Example:** The first line uses `double`. The second line uses `single`.

  ```matlab
  fprintf('%.12g\n', ricemath.fluidfriction.brkic_2011_1(100000, 0.0001));
  fprintf('%.12g\n', ricemath.fluidfriction.brkic_2011_1(single(100000), single(0.0001)));
  ```

  Printed result:

  ```text
  0.0181245587414
  0.0181245580316
  ```
- **Method:** It uses the formula of Brkic (2011), first formula, written as one expression.

### `brkic_2011_2`

- **In plain words:** Tells you the friction factor for swirling flow in a rough pipe, with the formula of Brkic (2011), second formula. You need it when you want to compare this formula with others, or to repeat a published result.
- **Call:**
  ```matlab
  value = ricemath.fluidfriction.brkic_2011_2(re, ed);
  [value, err] = ricemath.fluidfriction.brkic_2011_2(re, ed);
  ```
- **Inputs:** Each input is a full, real `double` or `single` array. Sizes of 1 broadcast.

  | Name | Type | Unit | Meaning | Limits |
  |---|---|---|---|---|
  | `re` | `double` or `single` array | none | the Reynolds number | It must be a finite number greater than 0. The author gave no range. |
  | `ed` | `double` or `single` array | none | the relative roughness (roughness divided by diameter) | It must be a finite number of 0 or more. |
- **Result:** The Darcy friction factor, a number with no unit, greater than 0. In MATLAB and Octave it is an array that has the broadcast size of the inputs. Its unit is none (no unit). It is `double`, or `single` when any input is `single`.
- **Errors:**
  - `ricemath:fluidfriction:invalid_input`: `re` or `ed` is not a finite number, `re` is 0 or less, or `ed` is less than 0. Correct the input that `err.name` names.
  - `ricemath:fluidfriction:no_value`: the formula gives no positive finite number. Change the inputs so that the result is a positive finite number.
  - Any bad array type or size gives `ricemath:fluidfriction:invalid_input` too.
- **Example:** The first line uses `double`. The second line uses `single`.

  ```matlab
  fprintf('%.12g\n', ricemath.fluidfriction.brkic_2011_2(100000, 0.0001));
  fprintf('%.12g\n', ricemath.fluidfriction.brkic_2011_2(single(100000), single(0.0001)));
  ```

  Printed result:

  ```text
  0.0186197454107
  0.0186197441071
  ```
- **Method:** It uses the formula of Brkic (2011), second formula, written as one expression.

### `fang_2011`

- **In plain words:** Tells you the friction factor for swirling flow in a rough pipe, with the formula of Fang (2011). You need it when you want to compare this formula with others, or to repeat a published result.
- **Call:**
  ```matlab
  value = ricemath.fluidfriction.fang_2011(re, ed);
  [value, err] = ricemath.fluidfriction.fang_2011(re, ed);
  ```
- **Inputs:** Each input is a full, real `double` or `single` array. Sizes of 1 broadcast.

  | Name | Type | Unit | Meaning | Limits |
  |---|---|---|---|---|
  | `re` | `double` or `single` array | none | the Reynolds number | It must be a finite number greater than 0. Best range: 3000 to 100 million; roughness 0 to 0.05. |
  | `ed` | `double` or `single` array | none | the relative roughness (roughness divided by diameter) | It must be a finite number of 0 or more. |
- **Result:** The Darcy friction factor, a number with no unit, greater than 0. In MATLAB and Octave it is an array that has the broadcast size of the inputs. Its unit is none (no unit). It is `double`, or `single` when any input is `single`.
- **Errors:**
  - `ricemath:fluidfriction:invalid_input`: `re` or `ed` is not a finite number, `re` is 0 or less, or `ed` is less than 0. Correct the input that `err.name` names.
  - `ricemath:fluidfriction:no_value`: the formula gives no positive finite number. Change the inputs so that the result is a positive finite number.
  - Any bad array type or size gives `ricemath:fluidfriction:invalid_input` too.
- **Example:** The first line uses `double`. The second line uses `single`.

  ```matlab
  fprintf('%.12g\n', ricemath.fluidfriction.fang_2011(100000, 0.0001));
  fprintf('%.12g\n', ricemath.fluidfriction.fang_2011(single(100000), single(0.0001)));
  ```

  Printed result:

  ```text
  0.018481390683
  0.0184813886881
  ```
- **Method:** It uses the formula of Fang (2011), written as one expression.

### `friction_factor`

- **In plain words:** Tells you the friction factor when you do not care which formula is used. It uses the smooth-flow formula for slow flow and the Clamond solution for fast flow.
- **Call:**
  ```matlab
  value = ricemath.fluidfriction.friction_factor(re, ed);
  [value, err] = ricemath.fluidfriction.friction_factor(re, ed);
  ```
- **Inputs:** Each input is a full, real `double` or `single` array. Sizes of 1 broadcast.

  | Name | Type | Unit | Meaning | Limits |
  |---|---|---|---|---|
  | `re` | `double` or `single` array | none | the Reynolds number | It must be a finite number greater than 0. |
  | `ed` | `double` or `single` array | none | the relative roughness (roughness divided by diameter) | It must be a finite number of 0 or more. |
- **Result:** The Darcy friction factor, a number with no unit, greater than 0. In MATLAB and Octave it is an array that has the broadcast size of the inputs. Its unit is none (no unit). It is `double`, or `single` when any input is `single`.
- **Errors:**
  - `ricemath:fluidfriction:invalid_input`: `re` or `ed` is not a finite number, `re` is 0 or less, or `ed` is less than 0. Correct the input that `err.name` names.
  - `ricemath:fluidfriction:no_value`: the formula gives no positive finite number. Change the inputs so that the result is a positive finite number.
  - Any bad array type or size gives `ricemath:fluidfriction:invalid_input` too.
- **Example:** The first line uses `double`. The second line uses `single`.

  ```matlab
  fprintf('%.12g\n', ricemath.fluidfriction.friction_factor(100000, 0.0001));
  fprintf('%.12g\n', ricemath.fluidfriction.friction_factor(single(100000), single(0.0001)));
  ```

  Printed result:

  ```text
  0.0185138660775
  0.0185138639063
  ```
- **Method:** It calls `friction_factor_with` with the Clamond method.

### `friction_factor_with`

- **In plain words:** Tells you the friction factor with the method that you pick. Use it when you want to compare methods or to repeat the work of a book.
- **Call:**
  ```matlab
  value = ricemath.fluidfriction.friction_factor_with(method, re, ed);
  [value, err] = ricemath.fluidfriction.friction_factor_with(method, re, ed);
  ```
- **Inputs:** Each input is a full, real `double` or `single` array. Sizes of 1 broadcast.

  | Name | Type | Unit | Meaning | Limits |
  |---|---|---|---|---|
  | `method` | `double` or `single` array | none | the method ID | A whole number from 0 to 33 (see the list below) |
  | `re` | `double` or `single` array | none | the Reynolds number | It must be a finite number greater than 0. |
  | `ed` | `double` or `single` array | none | the relative roughness (roughness divided by diameter) | It must be a finite number of 0 or more. The function checks both inputs, even when the method does not use `ed`. |

  Method IDs: 0 laminar, 1 colebrook, 2 clamond, 3 blasius, 4 prandtl_von_karman_nikuradse, 5 von_karman, 6 moody, 7 alshul_1952, 8 wood_1966, 9 churchill_1973, 10 eck_1973, 11 jain_1976, 12 swamee_jain_1976, 13 churchill_1977, 14 chen_1979, 15 round_1980, 16 shacham_1980, 17 barr_1981, 18 zigrang_sylvester_1, 19 zigrang_sylvester_2, 20 haaland, 21 serghides_1, 22 serghides_2, 23 tsal_1989, 24 manadilli_1997, 25 romeo_2002, 26 sonnad_goudar_2006, 27 rao_kumar_2007, 28 buzzelli_2008, 29 avci_karagoz_2009, 30 papaevangelo_2010, 31 brkic_2011_1, 32 brkic_2011_2, 33 fang_2011.
- **Result:** The Darcy friction factor, a number with no unit, greater than 0. Below the Reynolds number 2040 every method gives the laminar value. In MATLAB and Octave it is an array that has the broadcast size of the inputs. Its unit is none (no unit). It is `double`, or `single` when any input is `single`.
- **Errors:**
  - `ricemath:fluidfriction:invalid_input`: `re` or `ed` is not a finite number, `re` is 0 or less, or `ed` is less than 0. Correct the input that `err.name` names.
  - `ricemath:fluidfriction:no_value`: the formula gives no positive finite number. Change the inputs so that the result is a positive finite number.
  - `ricemath:fluidfriction:unknown_method`: `method` is a whole number outside 0 to 33. Use an ID from the list above.
  - Any bad array type or size gives `ricemath:fluidfriction:invalid_input` too.
- **Example:** The first line uses `double`. The second line uses `single`.

  ```matlab
  fprintf('%.12g\n', ricemath.fluidfriction.friction_factor_with(12, 100000, 0.0001));
  fprintf('%.12g\n', ricemath.fluidfriction.friction_factor_with(single(12), single(100000), single(0.0001)));
  ```

  Printed result:

  ```text
  0.0184524244319
  0.018452424556
  ```
- **Method:** It checks the inputs, uses the laminar formula below 2040, and calls the chosen function above it.

### `darcy_weisbach`

- **In plain words:** Tells you how much pressure the fluid loses along a pipe, when you already know the friction factor and the speed.
- **Call:**
  ```matlab
  value = ricemath.fluidfriction.darcy_weisbach(fd, l, d, rho, v);
  [value, err] = ricemath.fluidfriction.darcy_weisbach(fd, l, d, rho, v);
  ```
- **Inputs:** Each input is a full, real `double` or `single` array. Sizes of 1 broadcast.

  | Name | Type | Unit | Meaning | Limits |
  |---|---|---|---|---|
  | `fd` | `double` or `single` array | none | the Darcy friction factor | It must be finite and greater than 0. |
  | `l` | `double` or `single` array | m | the pipe length in m | It must be finite and greater than 0. |
  | `d` | `double` or `single` array | m | the inside diameter in m | It must be finite and greater than 0. |
  | `rho` | `double` or `single` array | kg/m3 | the fluid density in kg/m3 | It must be finite and greater than 0. |
  | `v` | `double` or `single` array | m/s | the mean speed in m/s | It must be finite and 0 or more. |
- **Result:** The pressure drop in Pa, greater than 0. In MATLAB and Octave it is an array that has the broadcast size of the inputs. Its unit is Pa. It is `double`, or `single` when any input is `single`.
- **Errors:**
  - `ricemath:fluidfriction:invalid_input`: `fd`, `l`, `d` or `rho` is not finite or is 0 or less, or `v` is not finite or is less than 0. Correct the input that `err.name` names.
  - `ricemath:fluidfriction:no_value`: the result is not positive and finite, for example when `v` is 0. Change the inputs so that the result is a positive finite number.
  - Any bad array type or size gives `ricemath:fluidfriction:invalid_input` too.
- **Example:** The first line uses `double`. The second line uses `single`.

  ```matlab
  fprintf('%.12g\n', ricemath.fluidfriction.darcy_weisbach(0.02, 100, 0.1, 1000, 2));
  fprintf('%.12g\n', ricemath.fluidfriction.darcy_weisbach(single(0.02), single(100), single(0.1), single(1000), single(2)));
  ```

  Printed result:

  ```text
  40000
  40000
  ```
- **Method:** It multiplies the friction factor, the length divided by the diameter, and half of the density times the speed squared.

### `one_phase_dp`

- **In plain words:** Tells you how much pressure a single liquid or gas loses along a round pipe, when you know how much flows and what the fluid is.
- **Call:**
  ```matlab
  value = ricemath.fluidfriction.one_phase_dp(m, rho, mu, d, roughness, l);
  [value, err] = ricemath.fluidfriction.one_phase_dp(m, rho, mu, d, roughness, l);
  ```
- **Inputs:** Each input is a full, real `double` or `single` array. Sizes of 1 broadcast.

  | Name | Type | Unit | Meaning | Limits |
  |---|---|---|---|---|
  | `m` | `double` or `single` array | kg/s | the mass flow in kg/s | It must be finite and greater than 0. |
  | `rho` | `double` or `single` array | kg/m3 | the fluid density in kg/m3 | It must be finite and greater than 0. |
  | `mu` | `double` or `single` array | Pa s | the dynamic viscosity in Pa s | It must be finite and greater than 0. |
  | `d` | `double` or `single` array | m | the inside diameter in m | It must be finite and greater than 0. |
  | `roughness` | `double` or `single` array | m | the wall roughness in m (not divided by the diameter) | It must be finite and 0 or more. Use 0 for a smooth pipe. |
  | `l` | `double` or `single` array | m | the pipe length in m | It must be finite and greater than 0. |
- **Result:** The pressure drop in Pa, greater than 0. In MATLAB and Octave it is an array that has the broadcast size of the inputs. Its unit is Pa. It is `double`, or `single` when any input is `single`.
- **Errors:**
  - `ricemath:fluidfriction:invalid_input`: An input is outside its range. Correct the input that `err.name` names.
  - `ricemath:fluidfriction:no_value`: a value that the function works out, such as the speed, is not finite, or when the result is not positive and finite. Change the inputs so that the result is a positive finite number.
  - Any bad array type or size gives `ricemath:fluidfriction:invalid_input` too.
- **Example:** The first line uses `double`. The second line uses `single`.

  ```matlab
  fprintf('%.12g\n', ricemath.fluidfriction.one_phase_dp(10, 1000, 0.001, 0.1, 1e-05, 100));
  fprintf('%.12g\n', ricemath.fluidfriction.one_phase_dp(single(10), single(1000), single(0.001), single(0.1), single(1e-05), single(100)));
  ```

  Printed result:

  ```text
  14359.405024
  14359.40625
  ```
- **Method:** It works out the speed and the Reynolds number, finds the friction factor with `friction_factor`, and then uses `darcy_weisbach`.

### Laminar ducts

Use these plain calls for fully developed laminar flow. Use `single` inputs
when you need f32 arithmetic, or request `[value, err]` to receive error details.

| MATLAB call | C function | Inputs and result |
|---|---|---|
| `ricemath.fluidfriction.rectangular_laminar_product(aspect_ratio)` | `rm_friction_rectangular_laminar_product` | Finite shorter/longer side ratio in [0, 1]; dimensionless Darcy factor times Reynolds number. Zero means parallel plates. |
| `ricemath.fluidfriction.annular_laminar_product(radius_ratio)` | `rm_friction_annular_laminar_product` | Finite inner/outer radius ratio in [0, 1); dimensionless Darcy factor times Reynolds number. Zero means a round pipe. |
| `ricemath.fluidfriction.rectangular_hydraulic_diameter(width, height)` | `rm_friction_rectangular_hydraulic_diameter` | Positive finite sides in one length unit; hydraulic diameter in that unit. |
| `ricemath.fluidfriction.annular_hydraulic_diameter(inner_radius, outer_radius)` | `rm_friction_annular_hydraulic_diameter` | Finite radii with 0 <= inner < outer in one length unit; hydraulic diameter in that unit. |

Divide a product by Reynolds number based on hydraulic diameter for the Darcy
factor. Invalid geometry raises `invalid_input`. An unrepresentable positive
diameter raises `no_value`.

```matlab
fprintf('%.6f\n', ricemath.fluidfriction.rectangular_laminar_product(0.5));
fprintf('%.6f\n', ricemath.fluidfriction.annular_laminar_product(0.5));
fprintf('%.6f m\n', ricemath.fluidfriction.rectangular_hydraulic_diameter(0.1, 0.2));
fprintf('%.6f m\n', ricemath.fluidfriction.annular_hydraulic_diameter(0.05, 0.1));
```

<!-- expected output of MATLAB duct example -->
```text
62.192225
95.250161
0.133333 m
0.100000 m
```

## Measured inputs

A call with plain numbers is unchanged: the same signature, the same result bits, the same errors.
To carry a measurement error, give any input as a scalar struct with the fields `value` and
`std_dev`. Plain numbers and structs may be mixed, in argument order. The result is a struct.

```matlab
plain = ricemath.fluidfriction.colebrook(1e5, 1e-4)
measured = ricemath.fluidfriction.colebrook(struct('value', 1e5, 'std_dev', 1e3), 1e-4)
```

| Call | Returns |
| --- | --- |
| `colebrook(1e5, 1e-4)` | the number `0.0185` (unchanged) |
| `colebrook(struct('value', 1e5, 'std_dev', 1e3), 1e-4)` | a struct with `value` (the same bits as the plain call), `std_dev`, `gradient` and `unavailable` |

Rules:

- A plain number is exact: it adds no deviation. Measured inputs are independent of each other. The
  `std_dev` has the unit of its `value`.
- `std_dev` must be finite and not negative. A bad `std_dev`, a struct array, an out-of-range value or
  a core error raises an error; the message names `std_dev` for a bad deviation.
- `gradient` holds one partial derivative for each input, in argument order. It is the way to
  propagate correlated inputs: combine the gradients with your own covariance matrix.
- When the value is within two standard deviations of an input limit, or near a corner or seam, the
  result is complete and the warning `ricemath:fluidfriction:near_limit` is issued. When a seam leaves
  no output, the call fails with the identifier `ricemath:fluidfriction:unavailable`.
- A function with no measured form (the laminar product functions) rejects a struct.

An `Uncertain` handle of the RiceMath uncertainty package that is stored as a plain `double` cannot be recognized: the gateway sees only the number, so the deviation is lost. Pass a struct instead.

## Errors

Each function has two forms:

```matlab
value = ricemath.fluidfriction.colebrook(re, ed);
[value, err] = ricemath.fluidfriction.colebrook(re, ed);
```

- One output: the function throws an exception when the calculation fails. Catch it with `try` and `catch`. Read `exception.identifier`.
- Two outputs: the function does not throw for a calculation error. It gives `value = []` and a struct `err`. On success, `err = []`.
- If one element of an array fails, the whole result is discarded. The first failure in column-major order is reported.

| Identifier | Cause |
|---|---|
| `ricemath:fluidfriction:invalid_input` | An input is out of range or not finite. A bad array type, a bad size or a bad call gives this error too, in both forms. |
| `ricemath:fluidfriction:no_value` | The inputs are valid, but the formula gives no positive finite result. For example, `v = 0` in `darcy_weisbach`. |
| `ricemath:fluidfriction:unknown_method` | The method ID is a whole number outside 0 to 33. |
| `ricemath:fluidfriction:null_pointer`, `panic`, `unknown_error` | An unexpected status from the native library. |

The fields of `err` are:

| Field | Meaning |
|---|---|
| `status` | The complete numeric status. The low byte is the kind. Higher bytes show the input position when it is known. |
| `kind_name` | The name of the kind, for example `invalid_input` or `no_value`. |
| `name` | The name of the bad input, for example `re`. Only for `invalid_input`. |
| `reason` | The reason, for example `must be finite and greater than 0`. For `invalid_input` and `no_value`. |
| `message` | A readable text. The exception of the one-output form uses it. |

A failure to load the MEX file is a host error. It is not a calculation error.

## Number types

- Every numeric input must be a full, real `double` or `single` array. Sparse, complex and integer-class arrays give `invalid_input`.
- Scalars and arrays of size 1 broadcast against the other inputs. Other sizes must be equal.
- If any input is `single`, all inputs and the result are `single`. Otherwise they are `double`.
- Each `single` item rounds by itself. Expect a relative error of a few `single` epsilon (about 1.2e-7). Very large or very small `re` or `ed` can overflow or underflow. The library then reports an error.
- The `method` input is a floating point array of whole-number IDs. It is not an integer-class array.
- The functions do not check the validity range of a correlation. They check only that the inputs are finite and in the general limits.
- Both dispatchers (`friction_factor` and `friction_factor_with`) use the laminar formula below Re = 2040. Above it, `friction_factor` uses Clamond.

## Accuracy

The library was compared with two independent references on test inputs. The first reference is a calculation with 60 digits (the `mpmath` package). The second reference is the `fluids` package in double precision. The full results are in the [validation report](https://github.com/ricemath/ricemath-fluid-friction/blob/main/docs/validation-report.json).

- Double precision: 4,484 test inputs. The largest error against the 60-digit reference is 13.6 machine-epsilon units (one unit is the size of the smallest relative step of a `double`, about 2.2e-16). The largest relative difference from `fluids` is 1.09e-14.
- Single precision: the largest error against the 60-digit reference is 9.9 machine-epsilon units (one unit is about 1.2e-7). The largest relative difference from `fluids` is 1.19e-06.
- These values hold for the test inputs. They are not a bound for all inputs.
- The MATLAB and Octave functions and the Excel functions give the same bits as the Rust core. A test replays the core results through each binding and compares every bit.

## Release notes

Newest first. The full list is in [CHANGELOG.md](https://github.com/ricemath/ricemath-fluid-friction/blob/main/CHANGELOG.d/_frame.md).

- The MATLAB and Octave functions can be built from a checkout. The Octave package archive is `ricemath-fluidfriction-0.1.2.tar.gz`.
- 0.1.1 (2026-12-08): the Rust core, that the MEX file calls, is on crates.io as `ricemath-fluid-friction` 0.1.1.
- 0.1.0 (2026-12-08): first release of the Rust core, with all 38 functions.

## Help

To report a fault or ask a question, use the [issues page](https://github.com/ricemath/ricemath-fluid-friction/issues).

## Technical notes

> **Scope.** The scope statement of release 0.1 lists other languages and the Python package as later work, outside the 0.1 core crate. This binding is an extra layer over the core contract and is not part of the 0.1 scope statement; that statement is unchanged. Inputs are dimensionless (`re`, `ed = roughness / diameter`). For `f32` each item rounds separately: expect a relative error of a few `f32::EPSILON`, and large `re` or `ed` can overflow or underflow, which the core reports as an error.

### Status

The gate builds and tests with Octave. MATLAB compilation and `checkcode` are owner steps (D54). No MATLAB licence is available to the gate. No File Exchange upload is part of this work.

### C exports and calls

The C column lists the f64 export. Append `_f32` for single precision. Each C value export takes an output pointer after the listed inputs. MATLAB returns the numeric array directly.

| C export (f64) | MATLAB call | Arguments in order | Result |
|---|---|---|---|
| `rm_friction_alshul_1952` | `ricemath.fluidfriction.alshul_1952(re, ed)` | `re, ed` | Darcy factor array |
| `rm_friction_avci_karagoz_2009` | `ricemath.fluidfriction.avci_karagoz_2009(re, ed)` | `re, ed` | Darcy factor array |
| `rm_friction_barr_1981` | `ricemath.fluidfriction.barr_1981(re, ed)` | `re, ed` | Darcy factor array |
| `rm_friction_blasius` | `ricemath.fluidfriction.blasius(re)` | `re` | Darcy factor array |
| `rm_friction_brkic_2011_1` | `ricemath.fluidfriction.brkic_2011_1(re, ed)` | `re, ed` | Darcy factor array |
| `rm_friction_brkic_2011_2` | `ricemath.fluidfriction.brkic_2011_2(re, ed)` | `re, ed` | Darcy factor array |
| `rm_friction_buzzelli_2008` | `ricemath.fluidfriction.buzzelli_2008(re, ed)` | `re, ed` | Darcy factor array |
| `rm_friction_chen_1979` | `ricemath.fluidfriction.chen_1979(re, ed)` | `re, ed` | Darcy factor array |
| `rm_friction_churchill_1973` | `ricemath.fluidfriction.churchill_1973(re, ed)` | `re, ed` | Darcy factor array |
| `rm_friction_churchill_1977` | `ricemath.fluidfriction.churchill_1977(re, ed)` | `re, ed` | Darcy factor array |
| `rm_friction_clamond` | `ricemath.fluidfriction.clamond(re, ed)` | `re, ed` | Darcy factor array |
| `rm_friction_colebrook` | `ricemath.fluidfriction.colebrook(re, ed)` | `re, ed` | Darcy factor array |
| `rm_friction_darcy_weisbach` | `ricemath.fluidfriction.darcy_weisbach(fd, l, d, rho, v)` | `fd, l, d, rho, v` | Pressure drop array (Pa) |
| `rm_friction_eck_1973` | `ricemath.fluidfriction.eck_1973(re, ed)` | `re, ed` | Darcy factor array |
| `rm_friction_fang_2011` | `ricemath.fluidfriction.fang_2011(re, ed)` | `re, ed` | Darcy factor array |
| `rm_friction_friction_factor_with` | `ricemath.fluidfriction.friction_factor_with(method, re, ed)` | `method, re, ed` | Darcy factor array |
| `rm_friction_friction_factor` | `ricemath.fluidfriction.friction_factor(re, ed)` | `re, ed` | Darcy factor array |
| `rm_friction_haaland` | `ricemath.fluidfriction.haaland(re, ed)` | `re, ed` | Darcy factor array |
| `rm_friction_jain_1976` | `ricemath.fluidfriction.jain_1976(re, ed)` | `re, ed` | Darcy factor array |
| `rm_friction_laminar` | `ricemath.fluidfriction.laminar(re)` | `re` | Darcy factor array |
| `rm_friction_manadilli_1997` | `ricemath.fluidfriction.manadilli_1997(re, ed)` | `re, ed` | Darcy factor array |
| `rm_friction_moody` | `ricemath.fluidfriction.moody(re, ed)` | `re, ed` | Darcy factor array |
| `rm_friction_one_phase_dp` | `ricemath.fluidfriction.one_phase_dp(m, rho, mu, d, roughness, l)` | `m, rho, mu, d, roughness, l` | Pressure drop array (Pa) |
| `rm_friction_papaevangelo_2010` | `ricemath.fluidfriction.papaevangelo_2010(re, ed)` | `re, ed` | Darcy factor array |
| `rm_friction_prandtl_von_karman_nikuradse` | `ricemath.fluidfriction.prandtl_von_karman_nikuradse(re)` | `re` | Darcy factor array |
| `rm_friction_rao_kumar_2007` | `ricemath.fluidfriction.rao_kumar_2007(re, ed)` | `re, ed` | Darcy factor array |
| `rm_friction_romeo_2002` | `ricemath.fluidfriction.romeo_2002(re, ed)` | `re, ed` | Darcy factor array |
| `rm_friction_round_1980` | `ricemath.fluidfriction.round_1980(re, ed)` | `re, ed` | Darcy factor array |
| `rm_friction_serghides_1` | `ricemath.fluidfriction.serghides_1(re, ed)` | `re, ed` | Darcy factor array |
| `rm_friction_serghides_2` | `ricemath.fluidfriction.serghides_2(re, ed)` | `re, ed` | Darcy factor array |
| `rm_friction_shacham_1980` | `ricemath.fluidfriction.shacham_1980(re, ed)` | `re, ed` | Darcy factor array |
| `rm_friction_sonnad_goudar_2006` | `ricemath.fluidfriction.sonnad_goudar_2006(re, ed)` | `re, ed` | Darcy factor array |
| `rm_friction_swamee_jain_1976` | `ricemath.fluidfriction.swamee_jain_1976(re, ed)` | `re, ed` | Darcy factor array |
| `rm_friction_tsal_1989` | `ricemath.fluidfriction.tsal_1989(re, ed)` | `re, ed` | Darcy factor array |
| `rm_friction_von_karman` | `ricemath.fluidfriction.von_karman(ed)` | `ed` | Darcy factor array |
| `rm_friction_wood_1966` | `ricemath.fluidfriction.wood_1966(re, ed)` | `re, ed` | Darcy factor array |
| `rm_friction_zigrang_sylvester_1` | `ricemath.fluidfriction.zigrang_sylvester_1(re, ed)` | `re, ed` | Darcy factor array |
| `rm_friction_zigrang_sylvester_2` | `ricemath.fluidfriction.zigrang_sylvester_2(re, ed)` | `re, ed` | Darcy factor array |

| Other C export or gateway command | MATLAB call | Arguments | Result |
|---|---|---|---|
| `rm_friction_version` | `ricemath.fluidfriction.version()` | none | Version character vector; optional `err = []` |
| Gateway `functions` command | `ricemath.fluidfriction.functions()` | none | Cell row of the 38 value function names; optional `err = []` |

The C status and method helpers are used inside the binding or documented in the C API. There are no MATLAB wrappers for those helpers or for the Rust batch API. IDs 0 through 33 follow the [C method table](https://github.com/ricemath/ricemath-fluid-friction/blob/main/docs/c-api.md#methods).

### Bits

`matlab/tests/test_replay.m` replays native Rust fixture results through every value function and dispatcher method in both precisions. Successful values must have the same IEEE bits as the core, and failures the same complete status, input name and reason. The gate generates that input file using `wasm/examples/fixture_results.rs` and supplies it as `RICEMATH_FLUID_FRICTION_RESULTS`. These checks establish binding parity for the fixture inputs; formula accuracy is checked separately by the core's independent oracle routes and [validation report](validation-report.json).

### Lint and tests

Run `nice -n 10 tools/gate.sh` from the repository root. Its MATLAB steps run:

- `python3 -I tools/matlab/gen_mex.py --check` to compare generated wrappers
  and gateway tables with the C header.
- `mh_style`, `mh_lint`, and `mh_metric --ci` over `matlab/` (single worker).
  Generated files are checked by regeneration and excluded from miss_hit.
- GCC with warnings as errors and its analyzer, clang-tidy, and cppcheck on
  the MEX gateway C file.
- The MEX build above, native fixture-result generation, and every
  `matlab/tests/test_*.m` through `matlab/tests/run_tests.m` in Octave.

The focused test invocation after generating the fixture results is:

```sh
RICEMATH_FLUID_FRICTION_RESULTS="$PWD/target/matlab/fixture_results.tsv" octave --no-gui --no-window-system --norc --quiet --eval "addpath('matlab/src', 'matlab/generated', 'target/matlab', 'matlab/tests'); exit(run_tests())"
```

`test_docs.m` compares both the script text and captured output to this guide, reports the differing output line, and checks every `--list` function has an API row. It also runs the example of each function section and compares the printed result with the page. A mutation test changes an output line to prove the comparison fails. `test_pkg.m` builds, installs, loads, calls and uninstalls a package using a temporary prefix, package list and child-process configuration; cleanup also runs on failure. The installed gateway must resolve inside that prefix. The Octave tests must finish within one minute.

A MATLAB lint exception must use `% mh:ignore_style -- <reason>` or `%| pragma Justify(mh_metric, "<metric>", "<reason>");`. The gateway C lint exceptions use the repository's configured C lint rules.

Not in this language: alshul_1952_propagate, alshul_1952_u, avci_karagoz_2009_propagate, avci_karagoz_2009_u, blasius_propagate, blasius_u, brkic_2011_1_propagate, brkic_2011_1_u, brkic_2011_2_propagate, brkic_2011_2_u, chen_1979_propagate, chen_1979_u, churchill_1973_propagate, churchill_1973_u, churchill_1977_propagate, churchill_1977_u, clamond_propagate, clamond_u, colebrook_propagate, colebrook_u, darcy_weisbach_propagate, darcy_weisbach_u, eck_1973_propagate, eck_1973_u, fang_2011_propagate, fang_2011_u, friction_factor_propagate, friction_factor_u, friction_factor_with_propagate, friction_factor_with_u, jain_1976_propagate, jain_1976_u, laminar_propagate, laminar_u, moody_propagate, moody_u, one_phase_dp_propagate, one_phase_dp_u, papaevangelo_2010_propagate, papaevangelo_2010_u, prandtl_von_karman_nikuradse_propagate, prandtl_von_karman_nikuradse_u, swamee_jain_1976_propagate, swamee_jain_1976_u, von_karman_propagate, von_karman_u, wood_1966_propagate, wood_1966_u

---
**[justanyone.com](https://justanyone.com)** is the home page of Kevin J. Rice, who makes this library.

Copyright (c) 2026 Kevin J. Rice. Licensed under the [MIT licence](https://github.com/ricemath/ricemath-fluid-friction/blob/main/LICENSE-MIT) or the [Apache Licence 2.0](https://github.com/ricemath/ricemath-fluid-friction/blob/main/LICENSE-APACHE), at your option.

<!-- user-page -->

### Method metadata

`ricemath.fluidfriction.method_count()` returns the C `rm_friction_method_count`.
`ricemath.fluidfriction.method_name(method)` returns the C `rm_friction_method_name`
for a zero-based identifier. Invalid, fractional, nonfinite, or nonscalar identifiers
raise `ricemath:fluidfriction:invalid_input`. A second output is empty on success.
