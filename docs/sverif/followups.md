KEY_TAIL: SVERIF-FIX-R4-1-BRKIC-SUBNORMAL
TITLE: Make Brkic 2011-1 correct at subnormal Reynolds numbers
SIZE: m
DEPENDS_ON: none
TEXT:
F7 (D3.8). Turns on the ignored test strict_extreme_agreement in tests/sverif.rs. At the largest subnormal Reynolds number Brkic 2011-1 returns a finite value that disagrees with O (f32) or where O has no real value (f64). Return the O value within route k, or NoValue. Change no other function.
Files it may change: src/explicit_2010_2011.rs, tests/sverif.rs
Pass when: `tools/gate.sh` exits 0 and its last line is `GATE GREEN`.
CRITERIA:
1. Given the largest subnormal Reynolds number in f32 and f64, when brkic_2011_1 runs, then it returns NoValue or a value within route k of O; tests/sverif.rs: strict_extreme_agreement.
2. Given the head, when `cargo test --offline --test sverif` runs, then strict_extreme_agreement is not ignored and passes.
3. Given the fresh points and fixtures, when the sverif and replay tests run, then every other brkic_2011_1 result still passes.
KEY_TAIL: SVERIF-FIX-R4-2-F32-ACCURACY-DOCS
TITLE: State f32 accuracy in each public function document
SIZE: m
DEPENDS_ON: none
TEXT:
F3 (D6.4). No ignored test is turned on. The rustdoc of colebrook, friction_factor, moody, wood_1966, eck_1973, jain_1976, swamee_jain_1976, churchill_1977, chen_1979, round_1980, laminar, clamond, prandtl_von_karman_nikuradse, von_karman, darcy_weisbach and one_phase_dp has no f32 rounding and accuracy statement. Add one per item, using the fixture k of that function, and add a test that every public function document names f32. Change no code line.
Files it may change: src/*.rs (doc comments only), tests/sverif.rs
Pass when: `tools/gate.sh` exits 0 and its last line is `GATE GREEN`.
CRITERIA:
1. Given each public scalar function, when its rustdoc is read, then it states the f32 rounding and accuracy; tests/sverif.rs: f32_accuracy_documented.
2. Given the head, when src/ is compared with the base, then only `///` lines are changed.
KEY_TAIL: SVERIF-FIX-R4-3-EXHAUSTIVE-ROWS
TITLE: Re-prove the exhaustive SKIPPED rows with fresh O and X
SIZE: m
DEPENDS_ON: none
TEXT:
F4 (D2.12, D2.15, D3.1, D3.2, D3.7, D3.12, D3.14, D3.18, D4.2 to D4.6, D7.4 to D7.6). No ignored test is turned on. Use the pinned fresh O and X points to prove these rows, or record each one still SKIPPED with its reason. A code defect found is a new finding, not a fix in this row.
Files it may change: tests/sverif.rs, tools/sverif/fresh_points.py, tests/sverif/generated/fresh_points.tsv, docs/sverif/report.md
Limits: tests only.
Pass when: `tools/gate.sh` exits 0 and its last line is `GATE GREEN`.
CRITERIA:
1. Given each listed row, when docs/sverif/report.md is read, then it is yes with a named test or SKIPPED with a reason.
2. Given the head, when `cargo test --offline --test sverif` runs, then each new test passes in under 5 seconds.
KEY_TAIL: SVERIF-FIX-R4-4-BINDING-FRESH-POINTS
TITLE: Replay fresh O and X points through each binding
SIZE: m
DEPENDS_ON: none
TEXT:
F4 (D5.1 to D5.6). No ignored test is turned on. Replay tests/sverif/generated/fresh_points.tsv through the C, wasm, Go and Python bindings and compare bits with the Rust core for both types.
Files it may change: capi/tests/replay.rs, tools/wasm-replay/replay.mjs, go/replay_test.go, python/tests/test_replay.py
Limits: tests only.
Pass when: `tools/gate.sh` exits 0 and its last line is `GATE GREEN`.
CRITERIA:
1. Given the fresh points, when each binding replay runs, then each result has the same bits and status as the Rust core in f32 and f64.
2. Given the gate, when it runs, then each binding replay test passes in under 1 minute.
