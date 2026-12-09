# MATLAB and Octave

> **Scope.** PLAN.md (scope of release 0.1) lists other languages and the Python package as later work, outside the 0.1 core crate. This binding is an extra layer over the core contract and is not part of the 0.1 scope statement; PLAN.md is unchanged. Inputs are dimensionless (`re`, `ed = roughness / diameter`). For `f32` each item rounds separately: expect a relative error of a few `f32::EPSILON`, and large `re` or `ed` can overflow or underflow, which the core reports as an error.

## Status

The `ricemath.fluidfriction` functions are not published. They call the Rust core through the C library and one MEX gateway. The gate builds and tests with Octave; MATLAB compilation and `checkcode` are owner steps (D54). No MATLAB licence is available to the gate. No File Exchange upload is part of this work.

## Build with Octave

From the repository root, with Rust, Cargo, Octave >= 8.0.0, its development headers, a C compiler and Python 3 (for package indexing) installed, run the same Linux build commands as the gate:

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

## Build with MATLAB

First build the release C library with Cargo as above. For Linux MATLAB, run this command from the repository root:

```matlab
mex('-R2018a', '-Icapi/include', '-Imatlab/src', '-Imatlab/generated', ...
    'matlab/src/mex_core.c', 'target/release/libricemath_fluid_friction_capi.a', ...
    '-ldl', '-lpthread', '-lm', '-outdir', 'target/matlab', ...
    '-output', 'ricemath_fluidfriction_mex');
```

Create `target/matlab` first. Adapt the static library name and system link flags on other platforms. Add `matlab/src`, `matlab/generated` and `target/matlab` to the MATLAB path, using the absolute `addpath` form above. This command is not run by the gate; it needs the owner's MATLAB licence and compiler setup. The owner also runs `checkcode` (D54). Octave's `build_pkg` and `pkg` are for Octave only; MATLAB uses the directories directly.

## API

Every call below is in `ricemath.fluidfriction`. The C column lists the f64 export; append `_f32` for single precision. Each C value export takes an output pointer after the listed inputs; MATLAB returns the numeric array directly. All listed numeric inputs must be full, real `double` or `single` arrays. Scalar and singleton dimensions broadcast. If any input is `single`, all inputs and the result use single precision; otherwise they use double. The `method` input is a floating point array of integer method IDs, not an integer-class array. IDs 0 through 33 follow the [C method table](c-api.md#methods).

`re` is Reynolds number and `ed` is roughness / diameter, both dimensionless. Friction results are dimensionless Darcy factors. Pressure results are in Pa: `m` is mass flow (kg/s), `rho` density (kg/m³), `mu` viscosity (Pa s), `d`, `roughness`, `l` lengths (m), `v` velocity (m/s), and `fd` a Darcy factor. Finite positive inputs are required except `ed`, `roughness` and `v` may be zero. Zero velocity produces `no_value`. Correlation validity ranges are in [spec/](../spec/); they are not enforced as input limits. Both dispatchers select laminar below Re = 2040. Otherwise the default uses Clamond.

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

The C status and method helpers are used internally or documented in the C API; there are no MATLAB wrappers for those helpers or the Rust batch API.

Each numeric function has two forms:

```octave
value = ricemath.fluidfriction.colebrook(re, ed);
[value, err] = ricemath.fluidfriction.colebrook(re, ed);
```

The one-output form throws on a calculation error. Identifiers are `ricemath:fluidfriction:invalid_input`, `ricemath:fluidfriction:no_value`, `ricemath:fluidfriction:unknown_method`; unexpected native statuses use the same prefix plus `null_pointer`, `panic`, or `unknown_error`. The two-output form returns `value = []` and an error struct for a C error, or the value and `err = []` on success. Any failing element discards the whole result; the first failure is selected in column-major order. Error fields:

| Field | Meaning |
|---|---|
| `status` | Complete numeric C status; low byte is the kind, higher bytes encode input position where known |
| `kind_name` | C status name, such as `invalid_input` or `no_value` |
| `name` | Invalid input parameter name, present for `invalid_input` only, including derived `re` or `ed` |
| `reason` | Core domain or no-value reason, present for `invalid_input` and `no_value` |
| `message` | Readable explanation; also used by the one-output exception |

Invalid array types, incompatible dimensions, malformed calls and invalid method representations still throw `ricemath:fluidfriction:invalid_input` in either form. A valid integer outside the supported method IDs returns `unknown_method`. MEX loading failures are host errors rather than calculation error structs.

## Bits

`matlab/tests/test_replay.m` replays native Rust fixture results through every value function and dispatcher method in both precisions. Successful values must have the same IEEE bits as the core, and failures the same complete status, input name and reason. The gate generates that input file using `wasm/examples/fixture_results.rs` and supplies it as `RICEMATH_FLUID_FRICTION_RESULTS`. These checks establish binding parity for the fixture inputs; formula accuracy is checked separately by the core's independent oracle routes and [validation report](validation-report.json).

## Lint and tests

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

`test_docs.m` compares both the script text and captured output to this guide, reports the differing output line, and checks every `--list` function has an API row. A mutation test changes an output line to prove the comparison fails. `test_pkg.m` builds, installs, loads, calls and uninstalls a package using a temporary prefix, package list and child-process configuration; cleanup also runs on failure. The installed gateway must resolve inside that prefix. The Octave tests must finish within one minute.

A MATLAB lint exception must use `% mh:ignore_style -- <reason>` or `%| pragma Justify(mh_metric, "<metric>", "<reason>");`. The gateway C lint exceptions use the repository's configured C lint rules.

## Example

Source: [matlab/examples/example.m](../matlab/examples/example.m). Numeric output uses `%.12g`; the last call demonstrates the two-output error form.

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
