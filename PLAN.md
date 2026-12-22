# PLAN: ricemath-fluid-friction

Status 2026-11-30: all rows of release 0.1 are done; the owner publishes. Nothing is published.
The crate keeps `publish = false`; see `docs/RELEASE.md` for the first-publish checklist.
Plan source: the owner's `ricemathplan` directory (domains/fluid-fluids-aero.md row FLUID-1,
08-owner-decisions.md, 14-citations-and-validation.md).

## Scope of release 0.1

The Darcy friction factor of single-phase flow in a round pipe, for `f32` and `f64`, as fluids/friction.py
(fluids by Caleb Bell, MIT) holds it:

- Laminar flow, `64 / Re` (seed).
- The Colebrook equation, solved exactly with the Lambert W function (seed; design point F5).
- Clamond (2009), Blasius, the smooth-pipe law (Prandtl-von Karman-Nikuradse) and the rough-pipe limit
  (von Karman).
- The 28 explicit correlations of fluids: Moody, Alshul 1952, Wood 1966, Churchill 1973, Eck 1973, Jain
  1976, Swamee-Jain 1976, Churchill 1977, Chen 1979, Round 1980, Shacham 1980, Barr 1981, Zigrang-Sylvester
  1 and 2, Haaland, Serghides 1 and 2, Tsal 1989, Manadilli 1997, Romeo 2002, Sonnad-Goudar 2006, Rao-Kumar
  2007, Buzzelli 2008, Avci-Karagoz 2009, Papaevangelo 2010, Brkic 2011 1 and 2, Fang 2011.
- A dispatcher `friction_factor(re, ed)` (laminar below Re = 2040, else Clamond, as fluids) and
  `friction_factor_with(method, re, ed)`.
- The Darcy-Weisbach pressure drop `darcy_weisbach` and `one_phase_dp` (fluids `one_phase_dP`).

Owner rules: licence `MIT OR Apache-2.0`, copyright holder Kevin J. Rice; all transcendental math through
`libm`; `no_std` with the default feature `std`; no unsafe code; `publish = false` until the owner publishes;
no dependency on another ricemath crate.

Adjustment to the recommended scope, after a read of friction.py: friction.py holds 28 explicit
correlations, not 30 or more. These items of friction.py are not in 0.1: `ft_Crane` (it needs
`roughness_Farshad`, which is material data), `transmission_factor` (a one-line conversion), the range
filter `friction_factor_methods`, the numerical and mpmath options of `Colebrook` (`tol`), and the `fast`
option of `Clamond`.

Later, not in 0.1: material roughness tables (`_roughness`, `HHR_roughness`, `roughness_Farshad`; the data
have their own source terms: an owner check), curved pipes and helical coils, plate heat exchangers,
other non-round ducts, two-phase flow, the Python package (its own repository, per D25), other
languages, the platform matrix of the owner decision of 2026-11-28 (a row of its own after 0.1).

## Design points

| # | Point |
|---|---|
| F1 | A sealed trait `Float`, implemented for `f32` and `f64` only, with the operations the formulas need (`abs`, `sqrt`, `cbrt`, `ln`, `ln_1p`, `log10`, `exp`, `powf`, conversions). All of them except `abs` go through `libm`. |
| F2 | Signatures: `fn name<T: Float>(re: T, ed: T) -> Result<T, Error>`; `blasius`, `prandtl_von_karman_nikuradse` and `laminar` take `re` only, `von_karman` takes `ed` only. `re` is the Reynolds number, `ed` the relative roughness (roughness / diameter). The result is the Darcy friction factor. |
| F3 | `Error` is `InvalidInput { name, reason }` or `NoValue { reason }`, `#[non_exhaustive]`, with `Display` and `core::error::Error`. Input rules: `re` finite and `> 0`; `ed` finite and `>= 0`; else `InvalidInput` with the name of the input. When the formula has no positive finite value (a logarithm of 0, a division by 0, no solution), the function returns `NoValue`. The crate-internal helpers `check_re`, `check_ed`, `check_positive`, `check_non_negative` and `value` (`src/input.rs`) do this for every function. |
| F4 | Differences from fluids (written here, as the plan asks): fluids checks no input; for `Re <= 0`, `eD < 0` or NaN it raises a Python error or returns NaN, 0, a negative value or a complex value. This crate returns an `Error`. `Re = inf` is `InvalidInput` (fluids `friction_laminar(inf)` gives 0). Like fluids, no function checks its stated range: a correlation gives its formula value also outside it (the fixture marks the range, column `in_range`). |
| F5 | Colebrook exact: with `c = ln(10)/2`, `x = c Re / 2.51`, `a = ln(10) eD Re / 18.574`, `fd = c^2 / (a - W)^2`, `W = W0(x exp(a))`. The Lambert W is computed from the logarithm of its argument (`lambert::w0_exp(ln(x) + a)`), so it does not overflow. Difference from fluids: fluids computes `10^(eD Re / 9.287)` and changes to a numerical (secant) solution when that overflows; this crate has one closed form for all inputs. `a - W` is computed as `ln(W) - ln(x)` when `a >= W/2` (no cancellation). `ed >= 3.7` has no solution: `NoValue`. `ed * re` not finite: `NoValue`. |
| F6 | Clamond: the code of fluids uses the constant `0.7793974884556819...`; its comment says `log(log(10)/5.02)`, but that value is negative. The constant is `log(5.02/log(10))`. The oracle uses the exact constants. |
| F7 | Fixtures: `tests/fixtures/friction.tsv` (f64) and `friction_f32.tsv` (f32, inputs rounded to f32), one row per function and input, columns `function re ed in_range o o_dec x k band mono`; `pressure.tsv` and `pressure_f32.tsv` for the pressure drop. TSV with shortest round-trip decimal text. The inputs: a grid of Re (3e3 to 4e8) and eD (0 to 0.05) for every correlation, wider grids for Colebrook (Re 1 to 1e12, also 1e15, 1e20, 1e50; eD to 1), Clamond and laminar flow, the example input (1E5, 1E-4) of the fluids docstrings, and the Colebrook input of fluids `test_Colebrook_hard_regimes`. |
| F8 | Routes (exact rules in the fixture header and `tests/common/mod.rs`). O: `|y - o| <= k eps |o|`. X: `|y - x| <= k eps |x| + |x - o|`. k: the smallest power of two at least 4 times the largest error of a float evaluation of the formula (numpy, same type; f64: also fluids), at least 16 (64 for the implicit equations). P: band of the exact Colebrook value in the stated range, fall with Re where the oracle falls, rejection of bad inputs. |
| F9 | The bands of route P are measured by the generator (oracle against the Colebrook oracle, times 1.1), not taken from the papers (not read). A correlation with no stated range uses `4e3 <= Re <= 1e8`, `0 <= eD <= 0.05` for the band. |
| F10 | One public module per row (`limits`, `explicit_1947_1973`, `explicit_1976_1980`, `explicit_1980_1983`, `explicit_1984_2002`, `explicit_2006_2009`, `explicit_2010_2011`, `dispatch`, `pressure`), declared in the seed. A stub holds only its doc (row, signatures, spec names). Only `laminar` and `colebrook` are re-exported at the crate root now; the report row adds the other re-exports, so no function row edits `src/lib.rs`. No dev-dependency; `tests/common/mod.rs` switches off `dead_code` for itself only. |

## Rows

| Row (key tail) | Content | Depends on |
|---|---|---|
| seed | Shared API, laminar, colebrook, Lambert W, oracle, fixtures, stubs, specs, gate | - |
| LIMITS-CLAMOND-BLASIUS-SMOOTH-AND-ROUGH-PIPE | `limits`: clamond, blasius, prandtl_von_karman_nikuradse, von_karman | - |
| EXPLICIT-CORRELATIONS-1947-TO-1973 | moody, alshul_1952, wood_1966, churchill_1973, eck_1973 | - |
| EXPLICIT-CORRELATIONS-1976-TO-1980 | jain_1976, swamee_jain_1976, churchill_1977, chen_1979, round_1980 | - |
| EXPLICIT-CORRELATIONS-1980-TO-1983 | shacham_1980, barr_1981, zigrang_sylvester_1, zigrang_sylvester_2, haaland | - |
| EXPLICIT-CORRELATIONS-1984-TO-2002 | serghides_1, serghides_2, tsal_1989, manadilli_1997, romeo_2002 | - |
| EXPLICIT-CORRELATIONS-2006-TO-2009 | sonnad_goudar_2006, rao_kumar_2007, buzzelli_2008, avci_karagoz_2009 | - |
| EXPLICIT-CORRELATIONS-2010-TO-2011 | papaevangelo_2010, brkic_2011_1, brkic_2011_2, fang_2011 | - |
| FRICTION-FACTOR-DISPATCHER-AND-METHOD-CHOICE | `dispatch`: `Method`, friction_factor, friction_factor_with | the seven rows above |
| DARCY-WEISBACH-PRESSURE-DROP | `pressure`: darcy_weisbach, one_phase_dp | dispatcher row |
| ROOT-RE-EXPORTS-AND-VALIDATION-REPORT | Root re-exports, `examples/validation_report.rs`, `docs/validation-report.json`, gate step | pressure row |
| RELEASE-0-1-DRY-RUN | README function table, CHANGELOG, PLAN status, version 0.1.0, `docs/RELEASE.md`, package list (the owner publishes) | report row |
| C-LIBRARY-1 to -6 | C library `capi/`: C functions for every public function, header, C tests, fixture replay through C with equal bits, thread test, docs/c-api.md | ROOT-RE-EXPORTS-AND-VALIDATION-REPORT |
| WASM-1 to -5 | WebAssembly module `wasm/`, JavaScript wrapper `wasm/js/` with `.d.ts`, smoke test and types check, fixture replay under Node with equal bits, docs/wasm.md | C-LIBRARY-1 to -6 |

Each function row edits only its own module file and spec files and creates its own test file, so the seven
function rows run in parallel without conflicts.

## Not measured or not done in the seed

- The no_std build for `thumbv7em-none-eabihf` is a SKIPPED line in the gate: the target is not installed on
  the build hosts. `cargo test --no-default-features` runs the no_std mode on the host.
- The MSRV (1.85) is declared and kept by clippy's `incompatible_msrv` lint; no 1.85 toolchain build.
- No CI workflow file: adding one is an owner step.
- The f32 fixtures of Colebrook and Prandtl-von Karman-Nikuradse have no float reference evaluation (k is the
  minimum 64); the seed's `colebrook` meets them with a largest error of 8 eps.

## Lint standard v1

The clippy config directory is set by `tools/gate.sh` in this crate.

## Laminar duct extension

Implemented rectangular and concentric annular laminar friction products and hydraulic diameters
in `src/duct_laminar.rs`. These two non-round duct shapes are complete; the expansion note records
signatures and the separately deferred curved and turbulent flow work.
