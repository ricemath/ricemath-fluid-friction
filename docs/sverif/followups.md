KEY_TAIL: COLEBROOK-VALID-ENDPOINT
TITLE: Return finite Colebrook roots below the roughness limit
SIZE: m
DEPENDS_ON: none
TEXT:
F1. Edit src/colebrook.rs, tests/sverif.rs and spec/colebrook.yaml only. Correct cancellation near ed=3.7; turn on colebrook_below_domain_limit and add f32 coverage without widening route tolerances.
CRITERIA:
1. Given the predecessor of 3.7 in each type, when Colebrook runs, then the finite result meets independent O tolerance; tests/sverif.rs: colebrook_below_domain_limit and f32 counterpart.
2. Given ed at or above 3.7, when Colebrook runs, then NoValue remains returned and the gate ends GATE GREEN; tests/colebrook.rs.
KEY_TAIL: SCALAR-SPEC-AND-DOC-CONTRACTS
TITLE: Complete formula notation and scalar precision documentation
SIZE: m
DEPENDS_ON: none
TEXT:
F2, F3. Edit the four named spec formula fields, scalar rustdoc and binding scope docs only. Resolve notation from permitted provenance, document per-item f32 accuracy/overflow and reconcile existing bindings with PLAN scope without changing PLAN. No ignored test is enabled by this row.
CRITERIA:
1. Given the four incomplete specs, when a source-backed formula audit runs, then every symbol and exponent is defined with honest provenance; tests/sverif.rs: specification_contracts.
2. Given scalar and binding docs, when documentation checks run, then units, per-item f32 guidance, citations and scope are explicit; tests/doc_examples.rs and tools/lint/check_fn_docs.py.
KEY_TAIL: INDEPENDENT-VERIFICATION-COMPLETION
TITLE: Complete the independent boundary and oracle checks
SIZE: m
DEPENDS_ON: none
TEXT:
F4. Edit tests/sverif.rs and tools/sverif/fresh_points.py only; generated outputs may change only through the generator. Finish every SKIPPED numeric/inventory/tolerance check in report.md, including exact adjacent boundaries, Tsal equality, implicit/closed-form checks, per-function counts and fresh X when a pinned source is available. No ignored test is enabled. Limits: tests only.
CRITERIA:
1. Given every bounded spec and both types, when independent boundary tests run, then inside/at/outside outcomes and strict Tsal branch equality are recorded within route tolerances; tests/sverif.rs: boundary_matrix.
2. Given independent references, when fresh O/X and representative k/P derivations run, then every API has distinct rounded inputs and no crate-derived expected value; tests/sverif.rs: independent_routes.
KEY_TAIL: SAFE-SIMD-CORE
TITLE: Restore the frozen core unsafe-code prohibition
SIZE: m
DEPENDS_ON: none
TEXT:
F5. Edit src/simd/, src/lib.rs, tests/batch_kernels.rs and tests/sverif.rs only. Replace unsafe core implementation with a compliant safe implementation while retaining results and dispatch API; do not relax any ADR or design guardrail. No ignored SVERIF numeric test is enabled.
CRITERIA:
1. Given the core source, when the safety contract is checked, then unsafe code and scoped unsafe exceptions are absent; tests/sverif.rs: core_safety_contract.
2. Given every batch method and both types, when kernels run, then result bits and lane errors equal scalar results and no-default-features builds pass; tests/batch_kernels.rs.
KEY_TAIL: BINDING-DISPATCH-AND-ERROR-REPLAY
TITLE: Complete binding method and error coverage
SIZE: m
DEPENDS_ON: none
TEXT:
F6. Edit binding replay tests in capi/tests/, tools/wasm-replay/, go/cgo/, python/tests/ and python/pyo3/tests/ only. Add all-method boundary/error replay and independent fresh precision-sensitive points; retain every existing test. No ignored SVERIF test is enabled. Limits: tests only.
CRITERIA:
1. Given all 34 methods and both types, when each binding runs below/at/above 2040, then results and named errors match its core contract; go/cgo/frictioncgo_test.go: TestAllMethods and analogous replay tests.
2. Given each exported scalar and both Error variants where reachable, when binding witnesses run, then the documented error/status and precision contract are checked; capi/tests/replay.rs and analogous replay tests.
