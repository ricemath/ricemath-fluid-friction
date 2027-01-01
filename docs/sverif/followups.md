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
