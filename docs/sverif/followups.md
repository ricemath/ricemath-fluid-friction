KEY_TAIL: SVERIF-FIX-R5-1-F32-DOCS
TITLE: State f32 accuracy in the rustdoc of each public function
SIZE: m
DEPENDS_ON: none
TEXT:
F3 (D6.4), F8 (D6.8). Turns on the ignored tests f32_accuracy_documented and duct_f32_documented in tests/sverif.rs. The rustdoc of colebrook, friction_factor, moody, wood_1966, eck_1973, jain_1976, swamee_jain_1976, churchill_1977, chen_1979, round_1980, laminar, clamond, prandtl_von_karman_nikuradse, von_karman, darcy_weisbach, one_phase_dp and the eight duct functions in src/duct_laminar.rs has no f32 rounding and accuracy statement. Add one per item, and remove the two ignore attributes. Change no code line.
Files it may change: src/*.rs (doc comments only), tests/sverif.rs
Pass when: `tools/gate.sh` exits 0 and its last line is `GATE GREEN`.
CRITERIA:
1. Given each listed public function, when its rustdoc is read, then it states f32 rounding and accuracy; tests/sverif.rs: f32_accuracy_documented.
2. Given the eight duct functions, when their rustdoc is read, then each states f32 rounding and accuracy; tests/sverif.rs: duct_f32_documented.
3. Given the head, when src/ is compared with the base, then only `///` lines are changed.
KEY_TAIL: SVERIF-FIX-R5-2-DUCT-SPEC-LOCATORS
TITLE: Replace the missing locators of the duct specs and fix the binding note
SIZE: m
DEPENDS_ON: none
TEXT:
F9 (D6.9), F10 (D5.13). Turns on the ignored tests duct_spec_locators and duct_binding_statement_true in tests/sverif.rs. The 12 duct spec files have `locator: missing`; use the form `not read: no locator` of the older specs (invent no locator). src/lib.rs:10 says bindings for the duct functions are deferred, but the C header declares them; correct the sentence.
Files it may change: spec/rectangular_*.yaml, spec/annular_*.yaml, src/lib.rs (doc comment only), tests/sverif.rs
Pass when: `tools/gate.sh` exits 0 and its last line is `GATE GREEN`.
CRITERIA:
1. Given each spec file, when its citations are read, then no locator is the bare word missing; tests/sverif.rs: duct_spec_locators.
2. Given src/lib.rs, when its crate documentation is read, then it does not call declared bindings deferred; tests/sverif.rs: duct_binding_statement_true.
KEY_TAIL: SVERIF-FIX-R5-3-SKIPPED-ROWS
TITLE: Prove the SKIPPED rows of the report with fresh points
SIZE: m
DEPENDS_ON: none
TEXT:
F4 (D2.12, D2.15, D2.22 for the `with` forms, D2.23, D3.1, D3.2, D3.7, D3.12, D3.14, D3.18, D3.25, D3.26, D4.2 to D4.6, D4.16, D7.4 to D7.6). No ignored test is turned on. Add fresh points and tests for friction_factor_with_u, friction_factor_with_propagate, one_phase_dp_u and one_phase_dp_propagate, the near_limit warnings and the invalid-input errors of every `_u` family. Record each row still SKIPPED with its reason. A code defect found is a new finding, not a fix in this row.
Files it may change: tests/sverif.rs, tools/sverif/fresh_points.py, tests/sverif/generated/fresh_points.tsv, docs/sverif/report.md
Limits: tests only.
Pass when: `tools/gate.sh` exits 0 and its last line is `GATE GREEN`.
CRITERIA:
1. Given each listed row, when docs/sverif/report.md is read, then it is yes with a named test or SKIPPED with a reason.
2. Given the head, when `cargo test --offline --test sverif` runs, then each new test passes in under 5 seconds.
KEY_TAIL: SVERIF-FIX-R5-4-BINDING-FRESH-POINTS
TITLE: Replay fresh O and X points through each binding
SIZE: m
DEPENDS_ON: none
TEXT:
F4 (D5.1 to D5.6, D5.12). No ignored test is turned on. Replay tests/sverif/generated/fresh_points.tsv, including the duct and `_u` rows, through the C, wasm, Go and Python bindings and compare bits with the Rust core for both types.
Files it may change: capi/tests/replay.rs, tools/wasm-replay/replay.mjs, go/replay_test.go, python/tests/test_replay.py
Limits: tests only.
Pass when: `tools/gate.sh` exits 0 and its last line is `GATE GREEN`.
CRITERIA:
1. Given the fresh points, when each binding replay runs, then each result has the same bits and status as the Rust core in f32 and f64.
2. Given the gate, when it runs, then each binding replay test passes in under 1 minute.

STATUS OF THE FINDINGS (closed in this task)
F3 (D6.4), F8 (D6.8): repaired. The rustdoc of the listed functions and the eight duct functions states f32 rounding and accuracy. Proof: `cargo test --offline --test sverif` -> f32_accuracy_documented and duct_f32_documented pass, no `#[ignore]` left.
F9 (D6.9): repaired. The 12 duct specs use `not read: no locator`. Proof: duct_spec_locators and specification_contracts pass.
F10 (D5.13): repaired. The crate documentation in src/lib.rs says the bindings declare the duct functions. Proof: duct_binding_statement_true passes.
F4 (D2.x, D3.x, D4.x, D5.1 to D5.6, D5.12, D7.x): not closed here. It needs new fresh points from an independent source and replay through the C, wasm, Go and Python bindings; these are the rows SVERIF-FIX-R5-3 and SVERIF-FIX-R5-4 above and are still open.

## Repair evidence, 2027-01-01

This section supersedes the status paragraphs above; task definitions above remain historical.
No grade is assigned. Proof commands are focused runs; the merge service runs the full gate.

| Finding | Disposition and proof |
|---|---|
| F1 | repaired on the retained implementation: `tests/sverif.rs::colebrook_below_domain_limit` and `colebrook_below_domain_limit_f32`; ordinary and largest-subnormal witnesses remain enabled. |
| F2 | repaired on the retained implementation: `tests/sverif.rs::specification_contracts` checks the corrected formula notation. |
| F3, D6.3/D6.4 | repaired: `specification_contracts` and `f32_accuracy_documented`; no source locator is invented. |
| F3, D6.7 | repaired: `docs/sverif/release-scope.md` distinguishes the historical initial release plan from the existing interfaces, numerical contracts and target coverage. |
| F4, D2.12/D2.15 | repaired for the specified witnesses: `independent_routes` replays independent closed-form derivations and generator assertions reject the wrong Clamond sign and rounded smooth constant; `fresh_limit_and_overflow_proofs` checks the implicit residual at fresh high-Re points. |
| F4, D3.1/D3.2/D3.14/D3.18 | repaired for the endpoint matrix: `boundary_matrix` verifies all 75 function/axis bounds at predecessor, exact bound and successor, every dispatcher method around 2040, and all three Tsal branch cases. These tests already existed and remain enabled. |
| F4, D3.7/D3.8/D3.12 | repaired for the witnesses: `fresh_limit_and_overflow_proofs` adds independent upper-roughness values (including 0.05 and 1), rough/smooth limits and a paired f32-overflow/f64-finite laminar input. `strict_extreme_agreement` retains largest-subnormal coverage in both types. |
| F4, D2.22/D2.23 | repaired: `scope_added_fresh_points` now requires every method's `_u`/`_propagate` forms and one-phase pressure at laminar and turbulent points, using rounded-input mpmath derivatives. It failed with the former dataset (10 families instead of 12). |
| F4, D3.24/D3.25/D3.26/D4.16 | repaired for the new families: `fresh_uncertain_contracts` checks zero deviations, retained gradients against mpmath, plain nominal bits, invalid nominal errors in both forms, and named near-limit warnings at duct bounds and seams. Existing uncertain tests cover correlation/seam dispatch warnings. |
| F4, D4.2/D4.3/D4.4/D4.5/D4.6 | repaired at generated points: `independent_routes` checks independent falling segments; `fresh_limit_and_overflow_proofs` checks fresh O values across a roughness/Re grid, the smooth equality, high-Re rough limit, and combined-error Clamond/Colebrook agreement. This is finite sampling, not a claim over every floating-point tuple. |
| F4, D5.1/D5.2/D5.3/D5.5/D5.13 | repaired for the exposed contracts: `capi/tests/sverif.rs::{fresh_f64,fresh_f32}` checks fresh C scalar values and uncertainty record bits; the native `fixture_results` emitter includes fresh scalar/duct records in existing wasm and Python replay, and `--uncertain` adds wasm records. `go/sverif_test.go::TestSverifFresh` checks fresh scalar O/X values in both types and uncertainty derivatives in float64. `mw-test --full tests/sverif_bindings.mjs` exercises host Go, wasm and ctypes. |
| F4, remaining D5.4/D5.6/D5.12 | cannot be claimed fully closed by this focused run: cgo and the separately built pyo3 wheel still require their existing merge-gate replay. Fresh scalar records flow to pyo3 through the shared native emitter. Public Python gradient records and Go float32 uncertainty records cannot be replayed: those interfaces do not exist (see release-scope.md). Implementing a new public binding API is separate work, not evidence for an existing API. |
| F4, D7.4/D7.5/D7.6 | representative proof repaired: `independent_routes` replays independently derived k and P bands; `tools/sverif/fresh_points.py::derivations` recomputes power-of-two k and rounded 1.1-times bands independently of the crate. Scalar O/X checks retain fixture k; duct/derivative bounds retain D2.16/D2.21. The common replay applies P only when `in_range`, using COMMON_RANGE for unstated ranges. An exhaustive audit of every numeric assertion in all bindings is not established by these focused tests and remains an explicit limit, not a successful check. |
| F5 | repaired on the retained implementation: `core_safety_contract`. The opt-in SIMD exception remains the explicit owner-approved exception in AGENTS.md. |
| F6 | repaired on the retained implementation: cgo `TestAllMethods`, `TestScalarErrorReplay`, `TestFreshPrecisionPoints`; existing C and binding error suites remain in the merge gate. New fresh points supplement rather than replace those tests. |
| F7 | repaired on the retained implementation: `strict_extreme_agreement` and `brkic_subnormal_other_inputs`, with no ignore. |
| F8 | repaired: `duct_f32_documented`. |
| F9 | repaired: `duct_spec_locators` and `specification_contracts`. |
| F10 | repaired: `duct_binding_statement_true` and fresh C/wasm/Python duct scalar replay. |

Generation: `python3 tools/sverif/fresh_points.py --scope-added` and `--proofs`,
mpmath 1.3.0 at 60 digits after input rounding. Existing pinned X samples are preserved.
Neither generation path calls the Rust crate. Main fixtures and their MANIFEST are unchanged.
No ignored test remains in `tests/sverif.rs`. No numerical implementation change was needed.

## Retained review findings: package and standalone-module checks

- Rust package header read: repaired in the retained implementation.
  `tests/sverif.rs::duct_binding_statement_true` passes in the checkout and in the
  unpacked crate with Python, Node and Git unavailable. The packaged C header is
  present; no test is ignored.
- Duct citation-page mismatch: repaired in the retained generated pages.
  `tests/validation_pages.rs::sources_match_specs` passes in both environments,
  including `annular_hydraulic_diameter`. All seven validation-page tests pass.
- Standalone Go fresh replay: repaired. `TestSverifFresh` reads generated samples
  from `go/testdata/sverif/fresh_points.tsv`, so it needs no parent repository.
  Before this repair the copied module failed with the reported missing-file error;
  after it the module's tests pass (4.973 seconds), as do `go vet ./...` and
  `go mod tidy -diff`, with cgo disabled and repository tests unset.
  `python3 -I tools/sverif/fresh_points.py --sync-go` copies the independent artifact
  without recalculating values or importing oracle dependencies. Full and
  scope-added generation refresh the copy automatically.
- Sample-copy integrity: repaired with a mandatory check in
  `tools/gate.d/56-sverif.sh`: `python3 -I tools/sverif/fresh_points.py --check-go`.
  `tests/sverif_go_samples.mjs` proves that missing and stale copies are rejected,
  matching copies pass, and regeneration preserves every byte. It passes under
  `mw-test tests/sverif_go_samples.mjs` in less than two seconds.

Acceptance evidence for this continuation: the table above supplies each finding's
proof or explicit limit (criterion 1). The standalone Go failure before repair and
passing replay after repair, plus the stale-copy regression, demonstrate criterion 2.
`mw-test --full tests/sverif.rs tests/validation_pages.rs` passes 19 and 7 tests,
respectively; both test binaries also pass in the unpacked crate. The fixture
manifest check passes unchanged. Criterion 3 remains the factory's full
`tools/gate.sh` check; the session explicitly forbids running the whole gate.
No new grade or full-gate success is asserted.
