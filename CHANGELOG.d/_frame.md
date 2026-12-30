# Release notes

## Unreleased

<!-- parts -->
- COBOL: `cobol/README.md` has one complete program (a Colebrook friction factor and one refused call with its status) with the output it gives. `tools/cobol/check_readme_program.py` compiles that program with `cobc -x -fstatic-call -I cobol/copy`, runs it and compares the output with the page; the COBOL step of `tools/gate.sh` runs it.
- Pages: Kotlin, PHP, Swift and Visual Basic have a page ("package is in preparation"); the Languages line links them, and `tools/gate.sh` has a step for each language that runs its `gate.sh` when it exists.
- Perl: `perl/LICENSE` has the full Apache-2.0 text in place of the web address, and `perl/t/21-dist.t` checks that `LICENSE` has both licence texts.
- C library: the shared library names itself (SONAME on Linux, install name `@rpath/` on macOS), so a program finds it where it is installed, not in the build folder. Released Mac archives no longer name a build machine folder.
- Licence: `NOTICE` ends with the licence texts of the crates that compiled packages contain (libm, pyo3 and more), written by `tools/third_party_notices.py --write`. The gate runs it with `--check`. `NOTICE` lists libm as MIT only, as its `Cargo.toml` says. The wheel (`python/`, `license-files` in `pyproject.toml`), the npm package and the C archive carry `LICENSE-MIT`, `LICENSE-APACHE` and `NOTICE`; the gate checks the wheel copies against the root files and checks that the npm and C archive steps copy them.
- CI: `release-ci.yml` runs every test of the C library package (`capi/tests/`) on the native, musl and emulated jobs. Before, the named list left out `measured_c`, `whole_task`, `c_release_workflow` and `release_ci_package`. The emulated jobs leave out `measured_c` by name (`LIB_CAPI_LEFT_OUT_EMULATED`, with the reason beside it). New check `tests/capi_test_jobs.rs` fails when a test file is in neither place.
- Build: `.cargo/config.toml` sets `CLIPPY_CONF_DIR`, so a plain `cargo clippy` uses the lint settings of `tools/lint`; `tools/lint/check_lints.py` checks the file.
- C: the test `helpers_decode_status_and_return_static_strings` compares the status names and the version as text (`CStr`), not as addresses of constants, so it passes where a compiler keeps two copies of one constant (Windows, macOS). It still checks that two calls with one status return the same address. Tests only; no library behaviour changes.
- C, WebAssembly, Python: `pipe_pressure_drop` in one call. C: `rm_friction_pipe_pressure_drop` and `_f32` with the records `rm_pipe_pressure_drop` and `rm_pipe_pressure_drop_f32`. WebAssembly: `ff.f64.pipe_pressure_drop({...})`, `ff.f32.pipe_pressure_drop({...})`. Python: `pipe_pressure_drop` and `pipe_pressure_drop_f32` with the frozen record `PipePressureDrop`. For the other languages that read the C header, the page names the single functions that it joins.
- Rust: new module `whole_task` with `pipe_pressure_drop` (velocity, Reynolds number, friction factor, pressure drop, head loss, gradient and hydraulic pumping power of a straight round pipe in one record) and `pipe_pressure_drop_u` (each output with its uncertainty, slopes through the whole chain). Not re-exported at the crate root; other languages follow later. Test: `tests/whole_task.rs`. `docs/uncertainty-scope.md` lists both as not in scope for the C forms (the result is a record).
- Package: `tools/gate.sh` and `release-ci.yml` now run `cargo test` in the unpacked crate package, as a user gets it. `include` in `Cargo.toml` leaves out the tests of the repository itself (documents, workflows, generators); the link test of `tests/doc_examples.rs` moved to `tests/repo_doc_links.rs`. No tolerance, reference value or source file changes.
- Rust API change (for release 0.2.0; the package version is unchanged): `uncertain::Measured`, `Uncertain`, `Warning`, `WarningKind`, `Unavailable` and `Field` are now the shared types of `ricemath-core` (`num_core::measured`), re-exported at the same paths, and `uncertain::Fraction` is new, so `Measured::from_fraction` works. `Measured::new` returns the shared `num_core::measured::UncertainError`; `UncertainError` of this library has `From` for it with the same texts. The private `Float` trait has `MeasuredFloat` as supertrait. Fields of `Measured` are read with `value()` and `std_dev()`. No result, warning or error text of any language changes. New test: `tests/shared_measured.rs`; new gate check: `tools/check_core_snapshot.py`.
- Gate (Ada): `ada/gate.sh` puts `$HOME/.local/opt/gnatcheck/gate-bin` first on PATH when it exists, so gnatcheck runs there. `ada/gnatcheck.rules` now uses the rule name `Metrics_Cyclomatic_Complexity:20` (the old name `Cyclomatic_Complexity` is not known). A gnatcheck exit code other than 0 fails the gate and prints the findings. When gprbuild is found, a missing AUnit (`aunit.gpr`) is an error that names AUnit, not a skip. The skip lines stay for a machine with no gprbuild or no gnatcheck.

- Repository: the two compiled Fortran module files `fortran/ricemath_fluid_friction.mod` and `fortran/ricemath_fluid_friction_c.mod` are no longer tracked. `tools/gate.sh` now fails on any tracked `fortran/**/*.mod` or `*.smod` file (its `SCRATCH_RE` check), and `.gitignore` ignores them. The Fortran build writes module files to `target/` through `-J` and `fpm --build-dir`, so no step needs the in-place files.
- CI: the GitHub `gate` workflow runs on push only for `main`, `dev-*`, `release/**` and tags, and on pull requests; task branches are gated locally before merge, so they no longer queue GitHub runs.
- `brkic_2011_1` (Rust, Go, Ada) returns NoValue, not a wrong finite value, where `re` is so small (the largest subnormal) that beta is lost in rounding; other results keep their bits. Test: `strict_extreme_agreement` in `tests/sverif.rs`, no longer ignored.
- JavaScript (WebAssembly): `rectangular_laminar_product` and `annular_laminar_product` take a `{ value, stdDev }` record and return the uncertain result (value, stdDev, gradient, warnings), as the other functions do. Plain calls do not change. New test: `wasm/tests/laminar_uncertain.mjs`, which checks the C uncertain header against the JavaScript functions.
- Excel XLL: `RECTANGULAR_LAMINAR_PRODUCT_U` and `ANNULAR_LAMINAR_PRODUCT_U` are new worksheet functions (value, std_dev, note). `tools/check_xll_uncertain.py` now runs in `tools/gate.sh`; the check lists no missing function and has no exception. `docs/excel-xll.md` has one plain and one `_U` example that the harness checks.
- Go: `tools/check_go_uncertain_coverage.py` now runs in `tools/gate.sh` and fails when a function with a C `_u` or `_propagate` form has no `<Name>U` or `<Name>Propagate` in `go/`. `docs/go.md` lists the `U` and `Propagate` form of each of the 42 functions. Plain calls do not change.
- Ada has measured forms for `Rectangular_Laminar_Product` and `Annular_Laminar_Product` (`Generic_Uncertain_Flow`, `Outcome`: value, standard deviation, gradient, note). Every function with a C `_u` or `_propagate` form now has an Ada form. A new check, `tools/check_ada_uncertain_coverage.py`, runs in `tools/gate.sh` and fails when one is missing. Plain calls do not change.
- Excel XLL: `tools/check_xll_uncertain.py` lists each function with a `_u` or `_propagate` form in the C header that has no `_U` worksheet function in `excel-xll/` (the f32 form counts with its f64 form). On this base the list is empty, so no function was added. Test: `tests/xll_uncertain_coverage.rs`.

- Ada has measured `(Re, Ed)` overloads with an optional correlation `Rho` (`Outcome_2`: value, standard deviation, gradient, note) for `Alshul_1952`, `Avci_Karagoz_2009`, `Barr_1981`, `Brkic_2011_1`, `Brkic_2011_2`, `Buzzelli_2008`, `Chen_1979`, `Churchill_1973`, `Churchill_1977`, `Clamond`, `Colebrook`, `Eck_1973`, `Fang_2011`, `Haaland` and `Jain_1976`. The gradient comes from finite differences of the plain call. Plain calls do not change.

- Ada has measured overloads for `Rectangular_Hydraulic_Diameter`, `Annular_Hydraulic_Diameter`, `Darcy_Weisbach`, `One_Phase_Dp`, `Friction_Factor` and `Friction_Factor_With` (package `Generic_Uncertain_Flow`): value, standard deviation, gradient and note, with an optional correlation. The plain calls do not change.

- Ada has measured overloads for `Prandtl_Von_Karman_Nikuradse` (one input, exact derivative) and `Manadilli_1997`, `Moody`, `Papaevangelo_2010`, `Rao_Kumar_2007`, `Romeo_2002`, `Round_1980`, `Serghides_1`, `Serghides_2`, `Shacham_1980`, `Sonnad_Goudar_2006`, `Swamee_Jain_1976`, `Tsal_1989`, `Wood_1966`, `Zigrang_Sylvester_1` and `Zigrang_Sylvester_2` (`Outcome_2`, same form as the first set).

- Python: `wheels.yml` builds a source package (no built C library inside) and wheels for free-threaded Python 3.14t, as `extra-` artifacts that `publish` does not take. The normal abi3 wheel does not change.

- C release: archives for Windows on ARM64 and for x86-64-v3 and x86-64-v4 (Linux and Windows, built without fused multiply-add and replayed against the normal results). Normal archives do not change.

- C#: every method that has a C `_propagate` form has an overload with the same name that takes one `Measured` per real input and returns an `UncertainResult` (`Value`, `StdDev`, `Gradient`, `Warnings`, `IsAvailable`). `Propagation.<Name>Propagate` takes spans and a correlation matrix. New error kinds: `BadStdDev`, `BadCorrelation`, `Unavailable`. Plain calls do not change. `csharp/README.md` and `docs/guide/numbers-with-an-uncertainty.md` show both calls.

- Java: `java/README.md` has a plain example first and a later section "Measured inputs" with both calls side by side. A new Java test replays `tests/data/uncertain_reference.tsv` through the overloads and the Propagate methods. Plain calls do not change.

- COBOL has `-U` entries (`cobol/copy/RMFFU.cpy`) that call the C `_propagate` functions with arrays by reference, and give the gradient, the note fields and the note text. Plain calls do not change. `tools/cobol/gen_u.py` writes the copybook; `cobol/example/uncertain_example.cob` and `cobol/test/uncertain.cob` use it.

- Java has, for every function with a C `_propagate` form, a same-name overload that takes one `Measured` per input and a `<name>Propagate` method that takes arrays and a correlation matrix (`double[]` and `float[]`). Both return an `UncertainResult`; an unavailable output raises `FluidFrictionException`. Plain signatures do not change. `tools/capi/gen_java_uncertain.py` generates the code.

- R accepts S3 uncertain inputs (class `errors`: numeric payload plus `attr(x, "errors")`) mixed with plain numbers, through the C `_propagate` functions. Plain calls do not change and the package has no Imports entry. A caller class may define `covariance(x, y)` to supply correlations. Condition classes: `ricemath_near_limit` (warning), `ricemath_bad_std_dev`, `ricemath_unavailable`, `ricemath_type_error`.

- Fortran has measured generics with the same name as each plain function that has a measured form (`measured`, `measured_result`, `note_text`, `note_kind`, `note_input`). They call the C `_propagate` functions and give the gradient and a note. Plain calls do not change. `tools/fortran/gen_measured.py` writes the generated parts.

- Ada has measured overloads (`Generic_Uncertain`: `Measured`, `Note`, `Image`) for `Laminar`, `Blasius` and `Von_Karman`, with derivatives written in Ada. Plain calls do not change. The other functions follow in a later change.

- The C library has measured calls `rm_friction_<name>_u` and `_f32_u` for every function with a Rust `_u` form (the optional header lists them). Inspect `note` after each call. `tools/capi/gen_measured.py` generates the declarations.

- The C library has an optional header `ricemath_fluid_friction_uncertain.h` with the `rm_measured` types and a `_propagate` function (f64 and `_f32`) for each Rust `_propagate` function, plus `rm_friction_note_text`. New status numbers: 7 bad std_dev, 8 bad correlation, 9 unavailable. The plain header does not change.

- Rust now has a `_u` form (measured numbers with a standard deviation) and a `_propagate` form (arrays, an optional correlation matrix and the gradient) for the correlations of 2006 to 2011, laminar, clamond, blasius, prandtl_von_karman_nikuradse, von_karman, friction_factor, friction_factor_with, darcy_weisbach and one_phase_dp. The plain calls do not change.

- The WebAssembly module and the Excel add-in now have rectangular_laminar_product, annular_laminar_product, rectangular_hydraulic_diameter, annular_hydraulic_diameter and laminar_transition_pipe.
- Go and Ada now have the four laminar duct functions (rectangular and annular products and hydraulic diameters), tested against the reference table.
- The Excel XLL now has the five duct functions: RECTANGULAR_LAMINAR_PRODUCT, ANNULAR_LAMINAR_PRODUCT, RECTANGULAR_HYDRAULIC_DIAMETER, ANNULAR_HYDRAULIC_DIAMETER and LAMINAR_TRANSITION_PIPE.

- Python duct calls now have checked examples, full native replay and concurrent-call coverage; MATLAB duct wrappers are generated from the C header.

- Rust now has laminar Darcy factor times Reynolds number and hydraulic diameter for rectangular ducts and concentric annuli.

- The SIMD kernels now need the `simd` feature. A default build uses the plain scalar code and forbids unsafe code.
- The C library in `capi/` is in this repository. Build it from a checkout. It has a header file, `capi/include/ricemath_fluid_friction.h`, and 83 functions.
- The Go, Perl, MATLAB and Octave, and Excel bindings are in this repository. Build them from a checkout. They are in no package registry.

## 0.1.2 - 2026-12-14

- Rust crate `ricemath-fluid-friction` 0.1.2 and Python package `pyrmathfluidfriction` 0.1.2.
- New pages. Each function has a section in plain words with its inputs, its result, its errors and an example.
- No change to the functions or their results.

## 0.1.1 - 2026-12-08

- Rust crate `ricemath-fluid-friction` 0.1.1 is on crates.io (2026-12-08).
- Python package `pyrmathfluidfriction` 0.1.1 is on PyPI (2026-12-11).
- JavaScript package `@ricemath/fluid-friction` 0.1.1 is on npm (2026-12-10). It runs the WebAssembly module and works with TypeScript.

## 0.1.0 - 2026-12-08

First release of the Rust crate.

- Shared API: the `Float` trait for `f32` and `f64`, the `Error` type, and checked inputs. The crate works without `std` and allocates nothing.
- Exact and limiting solutions: `laminar`, `colebrook` (with the Lambert W function), `clamond`, `blasius`,
  `prandtl_von_karman_nikuradse` and `von_karman`.
- Explicit correlations: `moody`, `alshul_1952`, `wood_1966`, `churchill_1973`, `eck_1973`,
  `jain_1976`, `swamee_jain_1976`, `churchill_1977`, `chen_1979`, `round_1980`,
  `shacham_1980`, `barr_1981`, `zigrang_sylvester_1`, `zigrang_sylvester_2`, `haaland`,
  `serghides_1`, `serghides_2`, `tsal_1989`, `manadilli_1997`, `romeo_2002`,
  `sonnad_goudar_2006`, `rao_kumar_2007`, `buzzelli_2008`, `avci_karagoz_2009`,
  `papaevangelo_2010`, `brkic_2011_1`, `brkic_2011_2` and `fang_2011`.
- Method choice and pressure drop: `friction_factor`, `friction_factor_with`, `Method`,
  `darcy_weisbach` and `one_phase_dp`. All functions are at the crate root.
- Results are the same on every platform, because all maths goes through `libm`.
- [The validation report](docs/validation-report.json) lists the measured errors of each function.
