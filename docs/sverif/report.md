SVERIF report, 2026-12-02; evaluated base 723467a39511e533e837466c789a308dd05681b5. Grade C: one demonstrated valid-domain Colebrook failure; sampled main-range results pass. No protected implementation was repaired. Grouped table cells apply the stated verdict/evidence to each listed statement; SKIPPED means incomplete verification, never a pass.

Commands: `cargo test --offline -j 2 --test sverif`: 4 passed, 0 failed, 1 ignored, 0.01s. `cargo test --offline -j 2 --test sverif -- --ignored`: exit 101, 0 passed, 1 failed, 0.00s; `colebrook_below_domain_limit` reports `ed=3.69999999999999973e0: Err(NoValue { reason: "the Colebrook equation has no solution (ed >= 3.7)" })`.

F1 (C, D2.2): at Re=100000 and ed=f64 predecessor of 3.7, mathematical ed<3.7 has a positive finite root. `formulas.colebrook_mp(100000., float.fromhex('0x1.d999999999999p+1'), 60)` gives 255594101762889844818382361194498.1331161; actual is NoValue as above. Ignored Rust test proves the contradiction without hard-coded reference digits.
F2 (B, D2.13): `spec/clamond.yaml:formula_tex` literally contains `missing`; the other three notation defects are specified in the table. Correct scalar samples do not repair these contracts.
F3 (B, D6.3/D6.4/D6.7): `src/limits.rs:blasius` has no f32 accuracy statement; per-item provenance and binding/release scope remain incomplete.
F4 (B, SKIPPED rows): fresh X, full upstream inventory and exhaustive boundary/property/tolerance verification remain incomplete. This row adds available O and contract tests; no unseen result is claimed correct.
F5 (B, D1.45): `src/lib.rs` scopes an unsafe-code lint exception to SIMD; `src/simd/mod.rs` calls unsafe architecture kernels. This violates the frozen no-unsafe statement independently of scalar numerical correctness. Requires a compliant implementation, not an ADR exception.
F6 (B, D5.4/D5.7/D5.8/D5.12): cgo replay selects only Clamond for explicit dispatch and samples named errors rather than covering every method/function. C `capi/tests/replay.rs`, wasm `tools/wasm-replay/replay.mjs`, Go `go/replay_test.go`, ctypes `python/tests/test_replay.py` and pyo3 `python/pyo3/tests/test_replay.py` have no omitted scalar declaration established; their independent fresh cross-binding checks remain unproved. NoValue is represented in each route; not every function has a dedicated variant witness.

Generation: `PYTHONPATH=/tmp/oracle-density-deps python3 tools/sverif/fresh_points.py`; dependency location is session-only, never required by the generator or gate. All 452 rows cover 38 APIs per type with at least five distinct inputs each; numeric comparison found no friction-fixture reuse. Protected-path diff against the base is empty.

Tools: cached mpmath 1.3.0/numpy 2.3.5 enabled generation without downloads. SKIPPED: pinned fluids clone unavailable; network prohibited. SKIPPED: cargo public-api unavailable; used src/lib.rs pub use declarations, 38 specs and binding declarations. `cargo llvm-cov --offline -j 2 --summary-only` succeeds: 98.64% lines (1030 total, 14 missed), 98.82% regions, 99.13% functions; this run preceded the pressure-scaling addition. Coverage is not correctness evidence. CodeGraph status matched this checkout, but its index contained no source symbols. Gate skips: Excel generator, manifest and add-in builder absent; all attempted binding test suites pass.

| Statement IDs | Verdict | Evidence |
|---|---|---|
| D1.1, D1.2, D1.3, D1.4, D1.5, D1.6, D1.7, D1.8, D1.9, D1.10, D1.11, D1.12, D1.13, D1.14, D1.15, D1.16, D1.17, D1.18, D1.19, D1.20, D1.21, D1.22, D1.23, D1.24, D1.25, D1.26, D1.27, D1.28, D1.29, D1.30, D1.31, D1.32, D1.33, D1.34, D1.35, D1.36, D1.37, D1.38 | yes | 38 specs and fresh O replay compile all scalar signatures for f64/f32; tests/sverif.rs: fresh_f64/fresh_f32. Explicit dispatcher selects Clamond here; all methods covered by public_contracts_both_types. |
| D1.39, D1.40 | yes | src/dispatch.rs: threshold 2040, Method::ALL/name; src/float.rs: private sealed trait; src/input.rs: non_exhaustive Error, Display/core::error::Error. C replay checks metadata. |
| D1.41, D1.42 | yes | PLAN.md exclusions explicitly classify ft_Crane, roughness_Farshad, transmission_factor, friction_factor_methods, tol and fast options. |
| D1.43 | SKIPPED | Pinned fluids source unavailable; full upstream inventory cannot be independently classified. F4. |
| D1.44 | yes | rg -n 'todo!|unimplemented!|panic!' src/ finds no stubs; check_specs: 38 specs, 38 public functions implemented. |
| D1.45 | no | F5: src/lib.rs:29–40 permits unsafe SIMD despite the stated core prohibition. libm-only manifest and no-default-features checks pass; test-only Vec does not imply library allocation. |
| D2.1, D2.3, D2.4, D2.5, D2.6, D2.7, D2.8, D2.9, D2.10, D2.11 | SKIPPED | O passes for all 38 functions, six samples per friction function/type and five per pressure function/type; X unavailable. TSV has 452 rows. Fresh pressure uses independent gen_fixtures.dp_formula and exact Darcy composition. F4. |
| D2.2 | no | F1: fresh valid-domain input immediately below 3.7 has a finite independent oracle root, but returns NoValue; ignored colebrook_below_domain_limit fails. Ordinary generated O samples pass. |
| D2.12 | SKIPPED | Existing tests/colebrook.rs checks residuals and fixture extremes; fresh high-argument closed-form/bisection comparison not completed. F4. |
| D2.13 | no | F2: Clamond formula_tex is missing; Colebrook closed form lacks denominator square, smooth numerator is incomplete, Zigrang 1 leaves A5 undefined. formulas.py defines A5=ed/3.7+13/Re and independent Colebrook root; no silent spec edit. |
| D2.14 | yes | Fresh O matches Darcy formulas; formulas.py explicitly multiplies Fanning formulas by four. All outputs pass fixture k allowances, ruling out a factor-of-four mismatch at these points. |
| D2.15 | SKIPPED | formulas.py uses ln(5.02/ln(10)); smooth oracle solves the equation with 2.51, never rounded 0.8. Wrong-constant alternatives not explicitly replayed. F4. |
| D3.1 | SKIPPED | Full empirical adjacent-endpoint matrix remains unproved (F4); the separate valid-domain endpoint failure is F1, D2.2. |
| D3.2 | SKIPPED | public_contracts_both_types covers 2039.75, 2040, 2040.25; adjacent representable neighbors are not newly covered. F4. |
| D3.3, D3.4, D3.5, D3.6 | yes | tests/sverif.rs: public_contracts_both_types adds all-method invalid ed below/above transition and negative infinities. Existing tests/edge_inputs.rs: re_special_values, ed_special_values cover direct functions, signed zeros and NoValue singularities. |
| D3.7, D3.8 | SKIPPED | Existing edge_inputs covers smallest subnormal and common roughness cases, not every empirical maximum and largest subnormal with independent O. F4. |
| D3.9, D3.10, D3.11 | yes | tests/edge_inputs.rs: re_special_values, ed_special_values, colebrook_extremes checks finite extremes and no panic; colebrook tests cover no-solution and overflow errors. This does not prove the valid predecessor, F1. |
| D3.12 | SKIPPED | Fresh O passes sampled f32 inputs and existing edge tests classify extremes; comprehensive paired overflow/cancellation witnesses not completed. F4. |
| D3.13 | yes | tests/colebrook.rs and src/input.rs tests demonstrate both variants, names, Display; Error implements core::error::Error. |
| D3.14 | SKIPPED | Fresh Tsal samples straddle independently calculated threshold; exact rounded equality and adjacent inputs not established. F4. |
| D3.15, D3.16, D3.17 | yes | tests/pressure.rs checks per-argument domains and zero velocity NoValue; tests/edge_inputs.rs: pressure_special_values covers overflow/underflow. src/pressure.rs documents propagated derived InvalidInput. All-method laminar invalid-ed test added. |
| D3.18 | SKIPPED | Fresh O samples include out-of-range cases and fixtures evaluate beyond bounds; fresh outside points for every bounded spec not completed. F4. |
| D4.1 | yes | tests/sverif.rs: public_contracts_both_types checks fd*Re=64 with 2 eps relative allowance; tests/properties.rs adds fixed-seed identities. |
| D4.2, D4.3, D4.4, D4.5, D4.6 | SKIPPED | Existing tests/properties.rs checks monotonicity and limits using fixture k; complete fresh independent-O segment selection and combined-error proof not completed. F4. |
| D4.7, D4.8, D4.9 | yes | tests/sverif.rs: pressure_scaling_both_types independently varies length, velocity, factor, density and diameter; exact binary inputs avoid representational ambiguity. Existing properties adds more scales. |
| D4.10, D4.11, D4.12 | yes | fresh_f64/fresh_f32 pressure oracle uses 60-digit pi and composed equation at laminar/turbulent flows. public_contracts_both_types checks all 34 direct-method mappings at 2040 and interior, plus below-threshold override. |
| D5.1, D5.2, D5.3, D5.5, D5.6 | SKIPPED | Declarations expose all 38 scalar functions; C/wasm/Python replay checks core bits and status for both precisions, Go replay checks O/X/P. C replay and wasm replay (18810 equal-bit calls) pass; Go and cgo race tests pass. ctypes tests: 94 passed; pyo3 tests: 30 passed. Gate completes successfully. Fresh cross-binding O/X not performed. F6. |
| D5.4, D5.7, D5.8, D5.12 | no | F6: cgo TestAgreement covers all scalar functions but only Clamond for friction_factor_with; TestInputErrors samples Colebrook, pressure and dispatcher errors. Every other method and many per-function InvalidInput names lack replay coverage; no missing exported function established. |
| D5.9, D5.10, D5.11 | yes | capi/tests/replay.rs: invoke/expected_pair preserves sentinel on errors; invalid_inputs tests named status encoding. capi/tests/smoke.c/functions.c and replay metadata test null output, unknown methods, helper names/count/threshold. |
| D6.1, D6.2, D6.5, D6.6 | yes | Read scalar rustdoc: dimensionless re/ed/Darcy, pressure SI units, applicability/domain limits and 2040 dispatch stated. check_fn_docs succeeds; gate compiles doctests. Rust tests/doc_examples.rs covers guide examples. |
| D6.3, D6.4 | no | F3: public docs lack per-item f32 rounding/accuracy guidance (e.g. blasius); laminar/dispatch lack local citation provenance. Specs retain via/direct/missing metadata. D45 text remains unavailable; no attribution invented. |
| D6.7 | no | F3: PLAN.md defers other languages and Python, while current bindings and their docs exist. A single explicit release-scope reconciliation was not found; owner should resolve the scope wording. |
| D7.1, D7.2, D7.3 | yes | Read formulas.py/gen_fixtures.py: MP at 60 digits; X pinned fluids; rounded f32 inputs precede MP conversion. check_fixtures: 6 files match MANIFEST. Fresh generator uses struct rounding before oracle evaluation. |
| D7.4, D7.5, D7.6 | SKIPPED | Read common replay O/X/P bounds and generator k=power-of-two ceiling of 4*max error, minima16/64, band=1.1*oracle gap rounded upward; COMMON_RANGE tags unstated ranges. Exhaustive assertion audit and independent representative k/band recomputation not completed. F4. |
| D7.7 | yes | Only new exclusion is colebrook_below_domain_limit, explicitly tied to C finding F1 and demonstrated failing. Missing target/tool checks are skipped, never counted as successful coverage. |
| D7.8 | SKIPPED | Generator rejects every function/input tuple reused from either precision fixture after rounding. All 38 APIs have fresh O values; X is explicitly unavailable. F4. |
| D7.9 | yes | Review recheck at 2d1253e035e2e308d3aec90b5485c8dee2bb930f: `mkdir -p target/sverif-tmp target/sverif-cache`, then `TMPDIR="$PWD/target/sverif-tmp" XDG_CACHE_HOME="$PWD/target/sverif-cache" nice -n 10 bash tools/gate.sh`: exit 0, final line GATE GREEN. Go staticcheck/golangci-lint: 0 issues; process-local temporary/cache directories avoid the reported shared lint lock without changing project settings. Focused SVERIF rerun: 4 passed, 1 ignored (0.04s); ignored F1 fails as documented (exit 101, 0.00s). |
| D7.10 | yes | Four new nonignored Rust tests complete together in 0.01s; ignored regression fails in 0.00s. Tests read only repository references, with no service, database, board, log or Petri access. |

## Recheck 1 (2026-12-06; base 34ad3902c0e677d734f864c96327521cddfbb77c)

Commands: `cargo test --offline --test sverif`: 8 passed, 0 failed, 0 ignored, 0.20s. No `#[ignore]` remains in tests/sverif.rs. `bash tools/gate.sh`: exit 0, last line GATE GREEN. mpmath is not importable by `python3 -I`; the fallback interpreter was not run in this session, so no oracle digits were regenerated and tests/sverif/generated/fresh_points.tsv is unchanged.

| Finding | Status | Evidence |
|---|---|---|
| F1 (D2.2) | closed | colebrook_below_domain_limit and colebrook_below_domain_limit_f32 pass, no longer ignored. |
| F2 (D2.13) | closed | spec/clamond.yaml formula_tex now defines f_1, x_1, x_2 and f_0 and states its provenance; gate spec checks pass. The Colebrook and Zigrang notation rows were not re-audited symbol by symbol here. |
| F3 (D6.3, D6.4, D6.7) | open, B | src/limits.rs blasius now has an f32 per-item accuracy statement. Many spec citations (for example spec/blasius.yaml, spec/clamond.yaml) still have locator "missing"; no locator is invented. PLAN.md scope wording is unchanged and was not edited here. |
| F4 (D1.43, D2.x, D3.x, D4.x, D7.4 to D7.8) | open, B | Pinned fluids source is still unavailable, so fresh X and the upstream inventory stay SKIPPED. tests boundary_matrix and independent_routes pass and cover adjacent boundaries and Tsal equality; they close the boundary part of D3.1, D3.2, D3.14. The other SKIPPED rows were not re-proved. |
| F5 (D1.45) | closed | core_safety_contract passes. |
| F6 (D5.x) | closed | go/cgo/frictioncgo_test.go has TestAllMethods, TestScalarErrorReplay and TestFreshPrecisionPoints; the gate runs the binding suites and ends GATE GREEN. |

Rows D2.1 to D2.12, D2.15, D3.7, D3.8, D3.12, D3.18, D4.2 to D4.6, D5.1 to D5.6 and D7.4 to D7.8 keep SKIPPED (source or exhaustive proof missing); D1.45, D2.2, D5.4, D5.7, D5.8 and D5.12 are now yes through the closed findings above. D2.13 is yes; D6.3, D6.4 and D6.7 stay no.

SVERIF: B 2026-12-06 34ad3902c0e677d734f864c96327521cddfbb77c

## Recheck 2: fresh inputs and extreme diagnostics (2026-12-06)

F4 remains open. No pinned fluids checkout was available locally, and this task prohibits network access. No new X result or upstream inventory is claimed. The generator now avoids duplicate rounded unary inputs; `independent_routes` requires all six friction inputs (five pressure inputs) to be distinct and requires X fields when the artifact identifies the pinned upstream commit. The historical table above describes earlier runs; its SKIPPED source-dependent entries are not closed by this recheck.

Generation: `PYTHONPATH=target/sverif-deps nice -n 10 python3 tools/sverif/fresh_points.py`, using offline cached mpmath 1.3.0 and numpy 2.5.5. Dependencies are optional generation tools; replay requires neither. The default generator writes only fresh_points.tsv; `--auxiliary` explicitly requests the older boundary and derivation artifacts, which this task did not change. Existing representative k/band and implicit/closed-form checks still run in `independent_routes`; they are sampled evidence, not an exhaustive proof.

`boundary_matrix` additionally exercises maximum and largest-subnormal Reynolds/roughness inputs on every one of the 35 direct friction APIs in both types (264 generated records). Available finite float references are compared with independent O using the larger of the fixture k and an independently generated F8 power-of-two allowance. Missing real or floating references are exercised without claiming O agreement; NoValue is accepted only for independent floating failures or output overflow. Pressure extremes and explicit-dispatch extremes are not newly covered. A scaled implicit Colebrook solve handles subnormal Reynolds inputs without changing the protected oracle's bisection floor.

The strict boundary criterion is not met: Moody at largest f64 subnormal Reynolds input has finite O but returns NoValue after intermediate overflow. Brkic 2011-1 at largest f32 subnormal Reynolds input returns about 0.0142086763 versus O about 0.00113039986; its independent float formula has no value. At largest f64 subnormal Reynolds input, Brkic 2011-1 returns a finite value while the real oracle is undefined. These findings were observed with strict assertions before the diagnostic exclusions above were added. No implementation was changed and no test was ignored. D3.7/D3.8 remain incomplete; diagnostic execution must not be read as universal O agreement.

Validation: all eight focused tests passed, with zero ignored tests; the final full-gate result is recorded below. Fail-first runs demonstrated duplicate unary inputs and absent extreme rows before generation. Each generated extreme input is checked against the exact maximum or largest-subnormal bit pattern for its type. Pinned artifacts require at least one fresh O/X pair for each API; Darcy-Weisbach's X is an independent float64 composition because fluids has no standalone entry for it.

After eliminating repeated fixture parsing, the final focused command `nice -n 10 cargo test --offline -j 2 --test sverif` reports 8 passed, 0 failed, 0 ignored in 0.28 s. Final workspace clippy with the gate's lint configuration and warnings denied passes; Ruff passes.

## Recheck 3 (2026-12-06; base 1d28643220ce9daf1e75d881f605817e3a924117)

Commands: `cargo test --offline --test sverif`: 9 passed, 0 failed, 0 ignored. No `#[ignore]` remains in tests/sverif.rs, so no test turns on an open finding. `python3 -I -c 'import mpmath'` fails; `~/.venvs/sverif/bin/python -I tools/sverif/fresh_points.py` now runs (the generator accepted only mpmath 1.3.0 and now accepts 1.3 or newer; the box has 1.4.1). The regenerated tests/sverif/generated/fresh_points.tsv differs from the old file only in the header version field, so every oracle digit is unchanged.

| Finding | Status | Evidence |
|---|---|---|
| F1, F2, F5, F6 | closed | Unchanged since recheck 1; all focused tests pass. |
| F3 (D6.3, D6.4, D6.7) | open, B | 71 spec citation locators are still "missing" (for example spec/blasius.yaml, spec/brkic_2011_1.yaml). Fix row R2-1 did not read them, and none is invented. |
| F4 (D1.43, D2.x, D3.x, D4.x, D7.4 to D7.8) | open, B | The pinned fluids source is still unavailable (header says `fluids none`), so fresh X and the upstream inventory stay SKIPPED. The oracle O digits regenerate identically with mpmath 1.4.1. The strict extreme-input mismatches noted in Recheck 2 (Moody f64 subnormal, Brkic 2011-1) are not fixed here; the code is not changed in this row. |

Fix row R3-2 (fresh X source): no clone of fluids at commit 7737f7051109d4de62cfccfc38af37a9214c3103 is on this box, `import fluids` fails, and the row may not use the network to fetch one. The generator was not run with `--fluids-src`, and fresh_points.tsv is unchanged (header `fluids none`). `cargo test --offline --test sverif -- independent_routes boundary_matrix`: 2 passed. The pinned-source assertion in `independent_routes` (38 APIs with fresh O and X) runs when the header names the pinned commit. F4 and its SKIPPED rows stay open until a run has the pinned source.

SKIPPED rows keep SKIPPED: X source missing (D1.43, D2.1 to D2.12, D2.15, D3.1, D3.2, D3.7, D3.8, D3.12, D3.14, D3.18, D4.2 to D4.6, D5.1 to D5.6, D7.4 to D7.8). D6.3, D6.4 and D6.7 stay no. Grade is the lowest open grade: B.

SVERIF: B 2026-12-06 1d28643220ce9daf1e75d881f605817e3a924117

## Fix row R3-2, round 2: fresh X from the pinned source (2026-12-06; commit 32757b50bcd9d297d13451d1ce09ce3bc75789d2)

Source: a read-only clean checkout of fluids at commit 7737f7051109d4de62cfccfc38af37a9214c3103 (the generator checks the commit with `git rev-parse HEAD`, checks that `fluids/friction.py` has no edits, and checks that the module came from that path). Command: `python3 -I tools/sverif/fresh_points.py --fluids-src <checkout> --auxiliary`. No network was used and nothing was written to the checkout. The generator change: an upstream `TypeError` (Fang_2011 gives `log` a complex argument at a boundary input) is now recorded as a missing X (`-`), the same as `ValueError`. Before this change the run stopped.

Commit 32757b50bcd9d297d13451d1ce09ce3bc75789d2 regenerates tests/sverif/generated/fresh_points.tsv, boundaries.tsv and derivations.tsv. All three headers now say `fluids 7737f7051109d4de62cfccfc38af37a9214c3103`. The only change in derivations.tsv is the header. `cargo test --offline --test sverif`: 9 passed, 0 failed, 0 ignored. In `independent_routes`, the pinned-source assertion now runs: all 38 APIs have fresh O and X points with distinct rounded inputs in both types, and each result is in tolerance of O and of X. `boundary_matrix` passes on the regenerated boundaries.tsv.

Upstream inventory: the pinned `fluids.friction` defines 70 public functions. All 30 straight-pipe Darcy methods in `fluids.friction.fmethods` map to a generator route. The 35 mapped upstream names (30 methods, plus `friction_factor`, `friction_laminar`, `Blasius`, `von_Karman`, `Prandtl_von_Karman_Nikuradse`), plus `one_phase_dP` and a float64 Darcy-Weisbach composition, cover the 38 APIs. The unmapped functions are curved-pipe, helical, plate, roughness lookup, other pressure terms and method-list helpers. None of them is a straight-pipe Darcy friction factor, so they are out of scope.

| Row | Verdict | Evidence |
|---|---|---|
| D1.43 | yes | Upstream inventory above, from the pinned source. Commit 32757b50bcd9d297d13451d1ce09ce3bc75789d2. |
| D2.1, D2.3, D2.4, D2.5, D2.6, D2.7, D2.8, D2.9, D2.10, D2.11 | yes | Fresh X is now present for all 38 APIs in both types, and `independent_routes` checks each result against O and X. Commit 32757b50bcd9d297d13451d1ce09ce3bc75789d2. |
| D7.8 | yes | All 38 APIs have fresh O and X values on inputs that are not reused from either fixture after rounding (the generator rejects a reused input). Commit 32757b50bcd9d297d13451d1ce09ce3bc75789d2. |

F4 stays open, B, only for its exhaustive-proof rows. These rows do not depend on the X source, and this row did not re-prove them: D2.12, D2.15, D3.1, D3.2, D3.7, D3.8, D3.12, D3.14, D3.18, D4.2 to D4.6 and D7.4 to D7.6. D5.1 to D5.6 stay SKIPPED under F6 (cross-binding O/X). D6.3, D6.4 and D6.7 stay no. Grade is the lowest open grade: B.

SVERIF: B 2026-12-06 32757b50bcd9d297d13451d1ce09ce3bc75789d2

## Recheck 4, after fix rows R3-1 and R3-2 (2026-12-07; base 42b48799b212e8ebac83bce03af613fa48d35b1d)

Commands: `cargo test --offline --test sverif`: 9 passed, 0 failed, 1 ignored. `cargo test --offline --test sverif -- --ignored`: exit 101; `strict_extreme_agreement` fails for `f64 brkic_2011_1 re=2.225073858507201e-308` and `f32 brkic_2011_1 re=1.1754942106924411e-38` (both ed=2.37e-4). The fix rows left no `#[ignore]`; this row adds that one ignored test for the new finding F7. `python3 -I -c 'import mpmath'` fails; the oracle was not regenerated here because fix row R3-2 regenerated it from the pinned source (all headers name fluids 7737f7051109d4de62cfccfc38af37a9214c3103), so fresh_points.tsv is unchanged.

| Finding | Status | Evidence |
|---|---|---|
| F1, F2, F5, F6 | closed | Unchanged; colebrook_below_domain_limit, colebrook_below_domain_limit_f32, core_safety_contract and specification_contracts pass. |
| F3, part D6.3 | closed | Fix row R3-1: no locator is the bare word missing; 71 citations not read directly carry `not read: no locator`, and specification_contracts enforces it. No locator is invented, so provenance is explicit. |
| F3 (D6.4, D6.7) | open, B | D6.4: a scan of the `///` block above each public function finds no f32 rounding/accuracy statement for colebrook, friction_factor, moody, wood_1966, eck_1973, jain_1976, swamee_jain_1976, churchill_1977, chen_1979, round_1980, laminar, clamond, prandtl_von_karman_nikuradse, von_karman, darcy_weisbach and one_phase_dp. D6.7: PLAN.md still defers other languages and Python while bindings exist; owner wording, not changed here. |
| F4 (exhaustive rows) | open, B | X and the upstream inventory are closed by R3-2 (D1.43, D2.1, D2.3 to D2.11, D7.8 yes). Not re-proved in this row: D2.12, D2.15, D3.1, D3.2, D3.7, D3.12, D3.14, D3.18, D4.2 to D4.6, D5.1 to D5.6 (fresh cross-binding O/X), D7.4 to D7.6. They keep SKIPPED. |
| F7 (C, D3.8) | open, C | New. Brkic 2011-1 at the largest subnormal Reynolds number: in f32 it returns a finite value far from O; in f64 it returns a finite value where O has no real value. D3.8 accepts NoValue there but not a wrong finite value. Ignored test strict_extreme_agreement fails as shown above. Moody's f64 subnormal NoValue (intermediate overflow) is accepted by D3.8. The code is not changed in this row. |

Statement changes: D6.3 is now yes. D3.8 is now no (F7). D6.4 and D6.7 stay no. The rows listed under F4 stay SKIPPED. Grade is the lowest open grade: C.

SVERIF: C 2026-12-07 42b48799b212e8ebac83bce03af613fa48d35b1d

2026-12-25: finding F7 is closed. `brkic_2011_1` returns NoValue where beta is lost at the largest subnormal Reynolds number (Rust, Go, Ada); the test `strict_extreme_agreement` in `tests/sverif.rs` runs without `#[ignore]` and passes.

## Recheck 5, after repair rows SVERIF-FIX-R4-* and the new duct and uncertainty functions (2026-12-26; base 535e4b1a35731c9ef24877961e8dbc88007eebb9)

Commands: `cargo test --offline --test sverif`: 13 passed, 0 failed, 4 ignored. `cargo test --offline --test sverif -- --ignored`: 4 failed, 0 passed (`f32_accuracy_documented` F3, `duct_f32_documented` F8, `duct_spec_locators` F9, `duct_binding_statement_true` F10), as required. `python3 -I -c 'import mpmath'` works (mpmath 1.3.0). Public function names: 43 at 42b48799b212, 63 now (20 new, listed in docs/sverif/dod.md). Definitions D1.46 to D7.13 (30 statements) were written before any new function body was read. No line outside docs/sverif, tests/sverif.rs, tools/sverif/fresh_points.py and tests/sverif/generated/fresh_points.tsv is changed.

Fresh points: `python3 -I tools/sverif/fresh_points.py --scope-added` replaces the rows of the 10 new families in tests/sverif/generated/fresh_points.tsv (84 rows, both types, mpmath at 60 digits; uncertainty rows use mpmath numeric derivatives). The old 489 rows are kept, so the file has 573 rows; the limit of 400 rows was not met because shrinking the old rows needs the pinned fluids source, which is not on this box. None of the new inputs is in tests/fixtures/ (those files hold only friction and pressure rows with other inputs). The old `fresh` test skips the new families; `scope_added_fresh_points` checks them.

Closed findings re-read:

| Finding | Status | Evidence |
|---|---|---|
| F7 (D3.8) | closed | `strict_extreme_agreement` passes without ignore. Two more inputs of the same kind pass in `brkic_subnormal_other_inputs`: f64 1e-310, 4.9e-324, 1e-315 and f32 1e-40, 1.4e-45, 5e-39 give NoValue or a finite value. |
| F1, F2, F5, F6 | closed | Unchanged; `colebrook_below_domain_limit`, `colebrook_below_domain_limit_f32`, `core_safety_contract` and `specification_contracts` pass. |
| F3 (D6.4) | open, B | R4-2 did not land. `f32_accuracy_documented` (now `#[ignore = "F3"]`) finds no f32 statement in the rustdoc of colebrook, friction_factor, moody, wood_1966, eck_1973, jain_1976, swamee_jain_1976, churchill_1977, chen_1979, round_1980, laminar, clamond, prandtl_von_karman_nikuradse, von_karman, darcy_weisbach, one_phase_dp. blasius now passes. |
| F3 (D6.7) | open, B | Unchanged: PLAN.md still defers other languages and Python. |
| F4 | open, B | Not re-proved here: D1.43 stays yes; D2.12, D2.15, D3.1, D3.2, D3.7, D3.12, D3.14, D3.18, D4.2 to D4.6, D5.1 to D5.6 (fresh points are not replayed in any binding) and D7.4 to D7.6 stay SKIPPED, reason "not checked in this row". |

New findings:

F8 (B, D6.8): the rustdoc of the eight duct functions (plain, `_u`, `_propagate`) in src/duct_laminar.rs has no f32 statement. Input: the doc block. Expected: f32 rounding and accuracy. Found: none. Ignored test `duct_f32_documented`.
F9 (B, D6.9): the 12 duct spec files (spec/rectangular_*.yaml, spec/annular_*.yaml) have `locator: missing`; the 38 older specs were repaired by R3-1. Ignored test `duct_spec_locators`.
F10 (B, D5.13): src/lib.rs:10 says bindings for the duct functions are deferred, but capi/include/ricemath_fluid_friction.h declares `rm_friction_rectangular_laminar_product` and the other duct functions. Ignored test `duct_binding_statement_true`.

| Statement IDs | Verdict | Evidence |
|---|---|---|
| D1.1 to D1.45 (old) | unchanged from Recheck 4 | D1.43 yes; D1.45 yes after F5 closed; all others as in the tables above. |
| D2.1 to D2.15, D3.1 to D3.18, D4.1 to D4.12 (old) | as in Recheck 4 | `cargo test --offline --test sverif`: all not ignored tests pass; D3.8 is yes (F7 closed). D2.12, D2.15, D3.1, D3.2, D3.7, D3.12, D3.14, D3.18, D4.2 to D4.6 are SKIPPED: not checked in this row. |
| D5.1 to D5.12 (old) | SKIPPED | Not checked in this row; the fresh points are not replayed in a binding. |
| D6.1 to D6.3, D6.5, D6.6 | yes | As in Recheck 4. |
| D6.4, D6.7 | no | F3. |
| D7.1 to D7.3, D7.7 to D7.10 (old) | yes | `cargo test --offline --test sverif` passes; no whole-board read. D7.4 to D7.6 SKIPPED as above. |
| D1.46, D1.47, D1.48, D1.49 | yes | `scope_added_fresh_points` and `scope_added_edges_and_properties` call every plain and `_u` and `_propagate` form of the duct functions, Measured::new, exact, value and std_dev, friction_factor_u/_propagate, darcy_weisbach_u/_propagate. friction_factor_with_u, friction_factor_with_propagate, one_phase_dp_u and one_phase_dp_propagate are only named in src/pressure.rs and src/dispatch.rs; calling them is in D2.22 and D2.23. |
| D2.16, D2.17, D2.18, D2.19 | yes | `scope_added_fresh_points`: 5 or 6 fresh points per family in f32 and f64 agree with mpmath within 4 f32 ulp or 64 f64 ulp. |
| D2.20, D2.21 | yes | Same test: value bits equal the plain call (asserted in `unc`), std_dev and gradient within 1e-9 (f64) and 1e-5 (f32) of mpmath derivatives for the duct `_u` forms, darcy_weisbach_u and friction_factor_u. |
| D2.22 | SKIPPED | friction_factor_u and friction_factor_propagate pass at 3 fresh points per type. friction_factor_with_u and friction_factor_with_propagate: not checked in this row. |
| D2.23 | SKIPPED | one_phase_dp_u and one_phase_dp_propagate: not checked in this row. |
| D3.19, D3.20, D3.21, D3.22 | yes | `scope_added_edges_and_properties`: ends 0 and 1, 96, 64, 56.908, invalid values, subnormal and largest finite inputs, both types. |
| D3.23 | yes | Same test (k = 0.33329 and 0.33337 step below 1e-3) and fresh points at 0.3329 and 0.3337. |
| D3.24 | yes | Same test: BadStdDev for -1, NaN, infinity; zero deviations give std_dev 0 for rectangular_hydraulic_diameter_u. |
| D3.25 | SKIPPED | near_limit warnings: not checked in this row. |
| D3.26 | SKIPPED | Only annular_laminar_product_u and darcy_weisbach_u are shown to fail on an invalid nominal input; the other families: not checked in this row. |
| D4.13, D4.14, D4.15 | yes | Same test (swap bits, 21 ratios decreasing in (0, 96], u/propagate bit equality at every fresh point). |
| D4.16 | SKIPPED | std_dev 0 is checked for one family; the gradient with exact inputs: not checked in this row. |
| D5.13 | no | F10. |
| D6.8 | no | F8. |
| D6.9 | no | F9. |
| D7.11, D7.12, D7.13 | yes | tests/sverif.rs tests named above; header line 1 of the TSV names the generator, 2026-12-26 and mpmath 1.3.0; `cargo test --offline --test sverif` runs in 0.24 s. |

Statement changes: D3.8 is yes. D6.4 and D6.7 stay no. D6.8, D6.9 and D5.13 are no. SKIPPED statements of class D2 and D3 exist ("not checked in this row"), so grade A is not possible. The lowest open grade is B.

SVERIF: B 2026-12-26 535e4b1a35731c9ef24877961e8dbc88007eebb9

## Repair evidence (2027-01-01; no regrade)

The current disposition of every finding is recorded in `followups.md`, under
"Repair evidence, 2027-01-01". Earlier grades and SKIPPED rows above describe their
stated historical heads and do not constitute a new evaluation of this repair.

Fresh mpmath rows now cover uncertain explicit dispatch for all 34 methods and
one-phase pressure derivatives in both types, including laminar and turbulent flow.
Generated `properties.tsv` adds upper roughness and smooth/rough-limit points.
`scope_added_fresh_points`, `fresh_uncertain_contracts` and
`fresh_limit_and_overflow_proofs` exercise these additions. The inventory requirement
failed before regeneration and passes with the new independent data.

The C fresh replay compares native scalar and uncertain-record bits in both types.
The shared native emitter adds fresh scalar/duct records to existing wasm and Python
replays; `--uncertain` additionally emits the value, standard deviation and full gradient
for wasm. The new gate part `tools/gate.d/56-sverif.sh` exercises these records.
Go checks its O/X tolerance contract, with float64 uncertainty derivatives. See
`release-scope.md` for unsupported records and separately tested targets. Historical
D6.7 is resolved by that explicit scope statement; historical F8/F9/F10 repairs remain.

Limits retained explicitly: this focused run does not establish an exhaustive audit
of every assertion (D7.4), does not run the cgo or pyo3 wheel merge stages, and does not
invent unsupported Python gradient or Go float32 uncertainty interfaces. Finite endpoint
and property grids are evidence at those points, not proofs of every representable input.
The full gate is reserved for merge testing by the task's execution rules; no gate
success or new grade is claimed here.

## Independent recheck after the last fixes (2027-01-01)

Authorized task base: `34da17d5472d4f0a08d417009e0b108161ea6f9b`.
The evaluated checkout already retained repair commit
`81062c247a6774fb4e8ba0994e6a4689a4466e33` before this task started. Tests
cover that retained implementation, not an unmodified checkout of the older base.
The final marker identifies the authorized base as requested.
This section supersedes the verdicts above for this base; earlier tables and grades
are historical evidence, not the current statement table. No implementation,
fixture, tolerance, test selection or plan was changed by this recheck.

Grade **B**. F1, F3, F5, F6, F7, F8, F9 and F10 have the specific
closure evidence below. F2 remains open at B for incomplete Clamond notation;
F4 remains open at B for incomplete verification coverage.
Passing samples do not establish the missing blanket claims. No current C-grade
numerical failure was demonstrated. The full gate is reserved for the factory by
the session rules; D7.9 is pending, not a claimed `GATE GREEN` on this base.

### Commands and independent checks

All Cargo commands use `--offline --locked -j 2` and `nice -n 10`.
`python3 -I -c 'import mpmath; print(mpmath.__version__)'` prints `1.3.0`;
the fallback interpreter was unnecessary. No network or restricted source was used.

| Check | Result on the evaluated checkout with retained repairs |
|---|---|
| `mw-test --full tests/sverif.rs tests/validation_pages.rs` | Exit 0; 19 verification tests in 0.16 s, 7 page tests in 1.04 s; none ignored. |
| `cargo test --offline --locked -j 2 -p ricemath-fluid-friction-capi --test sverif --test replay` | Exit 0; 2 fresh tests in 0.01 s and 4 replay tests in 0.08 s. Explicit package selection was needed after the wrapper's combined cross-package invocation could not resolve `replay`. |
| `mw-test tests/sverif_go_samples.mjs` | Exit 0; one Node regression passes, including missing/stale-copy rejection, in 0.89 s. |
| `python3 -I tools/sverif/fresh_points.py --check-go` | Exit 0; Go's standalone independent samples match. |
| `python3 -I tools/check_fixtures.py` | Exit 0; 6 files match the unchanged fixture MANIFEST. |
| Independent regeneration below | Exact matches: 226 scope-added rows, 184 derivation rows, 280 property rows. Wrong-sign Clamond and rounded smooth-constant alternatives fail the generator's independent equation comparisons as intended. |
| C99 callers | `capi/tests/smoke.c` and `capi/tests/functions.c`, compiled with the gate's C99 warning/error flags and the freshly built release static library; exit 0: smoke reports 7 checks; functions reports 541 checks and 83 functions called. |
| wasm replay | Freshly built release wasm and native emitter, `--ducts --uncertain`; Node reports 19638 calls with equal bits for f64/f32 and 18 laminar identities. |
| cgo replay | From `go/`, `CGO_ENABLED=1 go test -tags ricemath_capi -count=1 -run 'Test(Agreement\|InputErrors\|AllMethods\|ScalarErrorReplay\|FreshPrecisionPoints)$' -v ./cgo`: all five tests pass in 0.122 s. |
| Pure Go fresh replay | From `go/`, `CGO_ENABLED=0 go test -count=1 -run 'TestSverifFresh$' -v ./...`: passes in 0.066 s. Go meets O/X tolerances; cgo reports 8095/9454 bit matches as diagnostic information, not a requirement for pure Go's standard-library math. |

Backend command details (all paths are repository-relative):

```sh
nice -n 10 cargo build --offline --locked -j 2 --release -p ricemath-fluid-friction-capi
nice -n 10 cargo build --offline --locked -j 2 --release --target wasm32-unknown-unknown -p ricemath-fluid-friction-wasm
mkdir -p target/sverif-recheck
nice -n 10 cargo run --offline --locked -j 2 --quiet -p ricemath-fluid-friction-wasm --example fixture_results -- --ducts --uncertain > target/sverif-recheck/uncertain.tsv
node tools/wasm-replay/replay.mjs target/wasm32-unknown-unknown/release/ricemath_fluid_friction_wasm.wasm < target/sverif-recheck/uncertain.tsv
nice -n 10 cargo run --offline --locked -j 2 --quiet -p ricemath-fluid-friction-wasm --example fixture_results -- --ducts > target/sverif-recheck/scalar.tsv
PYTHONPATH=python PYTHONDONTWRITEBYTECODE=1 RICEMATH_FLUID_FRICTION_LIB="$PWD/target/release/libricemath_fluid_friction_capi.so" RICEMATH_FLUID_FRICTION_RESULTS="$PWD/target/sverif-recheck/scalar.tsv" python3 -m pytest -q -p no:cacheprovider python/tests/test_replay.py
(cd python && nice -n 10 env CARGO_TARGET_DIR="$PWD/../target/sverif-recheck/pyo3" maturin build --offline --locked --release -j 2 -o ../target/sverif-recheck/wheels)
```

Extract the single wheel with Python's standard-library `zipfile` to
`target/sverif-recheck/wheel-site`. Repeating the replay with
`PYTHONPATH="$PWD/target/sverif-recheck/wheel-site"` selects the wheel; assert
`pyrmathfluidfriction._impl is pyrmathfluidfriction._native_pyo3` explicitly.
With the same PYTHONPATH and C-library variable, run
`python3 -m pytest -q -p no:cacheprovider python/tests/test_pyo3_parity.py`.
The initial wrapper invocation of the Python path collected zero Rust tests and
was rejected; only the actual pytest runs above count as Python evidence.
An initial maturin invocation naming pyproject.toml as a Cargo manifest failed;
the corrected build from `python/` above succeeded offline in 32.46 s.

For the C99 checks, for each name `smoke` and `functions`, run
`cc -std=c99 -Wall -Wextra -Werror -pedantic -I capi/include capi/tests/NAME.c target/release/libricemath_fluid_friction_capi.a -ldl -lpthread -lm -o target/sverif-recheck/NAME`,
then `target/sverif-recheck/NAME`. Both exited 0 with the counts above.

Independent regeneration was run without writing repository artifacts. Reproduce
from the repository root with `python3 -I -` and the following program. It calls
only the permitted Python oracle and verification generator, never the Rust crate.
It compares artifact bodies rather than generation dates.

```python
import importlib.util
from pathlib import Path
import sys
import tempfile
import mpmath as mp
root = Path.cwd()
sys.path.insert(0, str(root / "tools/oracle"))
spec = importlib.util.spec_from_file_location(
    "fresh_points", root / "tools/sverif/fresh_points.py")
g = importlib.util.module_from_spec(spec)
spec.loader.exec_module(g)
import formulas
mp.mp.dps = 60
actual = [line for line in
          (root / "tests/sverif/generated/fresh_points.tsv").read_text().splitlines()
          if line.split("\t")[0].split("@")[0] in g.NEW_FUNCTIONS]
assert actual == g.scope_added_rows(mp, formulas)
print("scope-added:", len(actual), "rows match")
actual = [part for line in
          (root / "tests/sverif/generated/derivations.tsv").read_text().splitlines()[2:]
          for part in line.split(";")]
assert sorted(actual) == sorted(g.derivations(formulas, mp)[1:])
print("derivations:", len(actual), "rows match; wrong constants rejected")
with tempfile.TemporaryDirectory(dir=root / "target") as directory:
    out = Path(directory)
    (out / "tests/sverif/generated").mkdir(parents=True)
    g.property_rows(out, mp, formulas)
    path = "tests/sverif/generated/properties.tsv"
    actual = (root / path).read_text().splitlines()[1:]
    assert actual == (out / path).read_text().splitlines()[1:]
    print("properties:", len(actual) - 1, "rows match")
```

### Current statement table

This table revisits every ID previously marked `no` or `SKIPPED`, including the
later duct and uncertainty additions. A `yes` is evidence for the stated finite
matrix or documented contract, not all representable inputs.

| Statement IDs | Verdict | Independent recheck evidence or remaining reason |
|---|---|---|
| D1.43 | SKIPPED, B limit | `importlib.util.find_spec('fluids')` returns None under `python3 -I`. The repository headers retain the pinned revision and historical inventory, but no pinned source checkout was supplied to independently repeat the 70-name inventory. Historical inventory is not a new source read. |
| D1.45 | yes | `core_safety_contract`; the default core forbids unsafe, and AGENTS.md explicitly permits opt-in SIMD boundary blocks. The original absolute prohibition was superseded by that owner exception, not silently weakened here. |
| D2.1, D2.3 to D2.11 | yes, stored O/X samples | `independent_routes` passes both types and requires all 38 APIs. Stored X is replayed, not independently regenerated from a newly read upstream source in this run. |
| D2.2 | yes | Both `colebrook_below_domain_limit` tests pass with finite positive roots; `independent_routes` covers ordinary O/X points. |
| D2.12 | yes, specified witnesses | `independent_routes` and `fresh_limit_and_overflow_proofs`; regeneration checks independent implicit/closed-form agreement at 100 digits for cancellation and exponential-overflow arguments; residual tests pass both types. |
| D2.13 | no, F2 B | Direct read: Colebrook has the squared denominator, smooth has the ln(10)^2/4 numerator, and Zigrang 1 defines A_5. Clamond still leaves the first correction producing f_1 unspecified: its formula defines f_0 and later expressions in f_1, and the following comment only calls f_1 the iterate after the first correction. `specification_contracts` checks citations, not formula completeness. Numerical agreement cannot close this notation gap. |
| D2.15 | yes | Regeneration executes wrong-sign Clamond and rounded-0.8 alternative assertions; 184 derivation rows match and `independent_routes` passes. |
| D2.22, D2.23 | yes | `scope_added_fresh_points` requires all 34 method `_u`/`_propagate` pairs at two points per type and one-phase pressure at three flows; 226 rows independently regenerated with rounded inputs and mpmath derivatives. |
| D3.1, D3.2, D3.14, D3.18 | yes, endpoint matrix | `boundary_matrix`: all 75 function/axis bounds at predecessor, bound and successor in each type; all methods around adjacent 2040; three Tsal branch cases. O/X and domain/result classes are checked, including outside-range points. |
| D3.7 | yes, sampled upper bounds | `boundary_matrix` checks spec maxima/neighbors; `fresh_limit_and_overflow_proofs` replays independent ed=0.05 and ed=1 values with no empirical-range rejection. |
| D3.8 | yes, generated extremes | `strict_extreme_agreement`, `boundary_matrix`, `brkic_subnormal_other_inputs` pass both types; no ignored regression remains. |
| D3.12 | SKIPPED, B | `fresh_limit_and_overflow_proofs` proves a paired f32-overflow/f64-finite laminar witness; `strict_extreme_agreement` checks extreme outcomes. These do not explicitly establish the requested fresh paired Churchill-power and Serghides-cancellation witnesses. |
| D3.24, D3.25, D3.26, D4.16 | yes, supported Rust families | `fresh_uncertain_contracts`: exact deviations, oracle gradients, nominal bits, invalid nominal inputs and named near-limit warnings; `scope_added_edges_and_properties` checks BadStdDev. Both types pass. |
| D4.2 | SKIPPED, B | `independent_routes` checks falling segments for its 31 derivation entries, with combined allowances. A fresh ordered-pair inventory covering every unary and dispatcher API is not asserted by that test. |
| D4.3, D4.4, D4.6 | yes, generated grid | `fresh_limit_and_overflow_proofs` checks independent grid values, high-Re rough limits, zero-ed smooth identity and Clamond/Colebrook combined allowances in both types. |
| D4.5 | SKIPPED, B | The 280 property rows independently regenerate and their O comparisons pass. The test does not explicitly assert the requested ordering of viscous contributions across increasing roughness; agreement at the sampled points alone does not close that clause. |
| D5.1 | yes | C fresh replay plus full scalar fixture replay: all 6 named Rust C tests pass, both types. C99 caller results below supplement the ABI check. |
| D5.2 | yes | Fresh native/wasm scalar and uncertainty replay: 19638 equal-bit calls, including duct values and full uncertainty records in both types. |
| D5.3 | yes, Go contract | `TestSverifFresh` passes independent O/X checks, both scalar types; uncertainty values/derivatives are float64 per `release-scope.md`. |
| D5.4 | yes | cgo's five named tests pass, including every method, scalar errors and precision-sensitive points; `TestAgreement` checks C against Go under the documented numerical allowance. |
| D5.5, D5.6 | yes | `python/tests/test_replay.py`: ctypes 18 passed in 0.50 s; freshly built/extracted pyo3 wheel 18 passed in 0.40 s. `python/tests/test_pyo3_parity.py`: 8 passed in 0.06 s; an explicit backend identity assertion passes. Both use the fresh native scalar/duct emitter. |
| D5.7, D5.8, D5.12 | SKIPPED for the blanket six-route claim, B | C and cgo error/method/precision suites and wasm records pass. This run does not prove the full fresh error/precision matrix for every uncertainty family in every binding; Python gradient records and Go float32 uncertainty records are not supported. See the narrower supported contracts in `release-scope.md`. |
| D5.9, D5.10, D5.11 | yes | Rust C replay tests pass; freshly compiled smoke/functions callers exit 0 with 7 and 541 checks, covering sentinel, null, method and helper ABI contracts. |
| D5.13 | SKIPPED for the blanket new-binding claim, B limit | `duct_binding_statement_true` proves the false deferral wording is gone. Fresh C and wasm uncertainty/duct replay pass; the frozen broad statement exceeds documented Python uncertainty support and Go precision support. No unsupported interface is claimed tested. |
| D6.3, D6.4, D6.7, D6.8, D6.9 | yes for the findings | `specification_contracts`, `f32_accuracy_documented`, `duct_f32_documented`, `duct_spec_locators` and `duct_binding_statement_true` pass. Read `release-scope.md`: current interfaces, unsupported records, numerical contracts and target limits are explicit. `sources_match_specs` passes; no unread locator is invented. |
| D7.4 | SKIPPED, B | Read common replay O/X/P equations and current SVERIF numeric assertions; fixture hashes match. No complete inventory tracing every numeric assertion in every test to its allowance was produced. Representative regeneration and passing tests do not prove this blanket audit. |
| D7.5 | yes, representative recomputation | Read `make_rows` and `_flags` in `tools/oracle/gen_fixtures.py`; independent `derivations` recomputes power-of-two k and rounded 1.1-times bands. 184 rows match exactly. No Rust result is used to set a band. |
| D7.6 | SKIPPED, B | Read `COMMON_RANGE`, `_function_rows`, `in_range` and common replay: default domain is 4e3..1e8 and ed=0..0.05; P is conditional on `in_range`. Fresh inside/outside domain-tag checks for every unstated-range spec were not separately established by the current derivation test. |
| D7.7, D7.8, D7.10 to D7.13 | yes, stated scope | All 19 verification tests run without ignores in 0.16 s; independent rows regenerate; standalone sample copy matches. Fresh scalar inventory rejects reused inputs. Unsupported/new-family X equivalents are explicitly absent, not fabricated. No test reads services, boards, logs or changes a Petri net. |
| D7.9 | SKIPPED, factory pending | Full-gate execution is explicitly prohibited in this session. Historical green gates are not evidence of a full gate on the evaluated base. |

### Finding dispositions

| Finding | Grade/status | Closure command or remaining evidence gap |
|---|---|---|
| F1 | closed | `mw-test --full tests/sverif.rs`: both below-domain-limit regressions pass. |
| F2 | open, B | D2.13: `spec/clamond.yaml:11` uses f_1 without an explicit first-correction equation; line 12 names the step but does not define it. Citation tests pass and numerical tests agree, but neither proves that missing contract. Other three original notation defects are corrected. |
| F3 | closed | Same command passes `f32_accuracy_documented` and citation checks; release scope was directly compared with the historical PLAN deferral and current declared bindings. |
| F4 | open, B | D1.43, D3.12, D4.2, D4.5, D5.7/D5.8/D5.12/D5.13, D7.4 and D7.6 retain the explicit limits above. D7.9 awaits factory execution. |
| F5 | closed | Same command passes `core_safety_contract`; explicit AGENTS.md SIMD exception read. |
| F6 | closed, original cgo finding | The five named cgo tests pass, including `TestAllMethods`, `TestScalarErrorReplay`, `TestFreshPrecisionPoints`; broader unproved cross-binding claims remain F4. |
| F7 | closed | Same focused Rust command passes `strict_extreme_agreement` and `brkic_subnormal_other_inputs`. |
| F8 | closed | Same command passes `duct_f32_documented`. |
| F9 | closed | Same command passes `duct_spec_locators` and `specification_contracts`; no bare missing locator remains in checked specs. |
| F10 | closed, original wording finding | Same command passes `duct_binding_statement_true`; fresh duct declarations replay through C/wasm. The broader all-binding uncertainty coverage remains F4, not a silently closed requirement. |

The lowest open findings are F2 and F4 at B. No prohibited source is needed to close the
remaining mathematical/test audits. Paid standards, unpublished D45 text and
unsupported binding records are not invented or counted as verified; source and
interface limits retain B wherever the frozen statement requires them.

SVERIF: B 2027-01-01 34da17d5472d4f0a08d417009e0b108161ea6f9b
