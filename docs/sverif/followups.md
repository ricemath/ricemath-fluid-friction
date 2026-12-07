KEY_TAIL: SVERIF-FIX-R2-1-CITATION-LOCATORS
TITLE: Replace missing citation locators and reconcile release scope
SIZE: m
DEPENDS_ON: none
TEXT:
F3 (D6.3, D6.4, D6.7). No ignored test is turned on. Give each spec citation with locator "missing" a read locator, or keep it marked as not read, and reconcile the binding scope wording with PLAN.md without inventing a citation.
Files it may change: spec/*.yaml, src/laminar.rs, src/dispatch.rs, README.md, tests/sverif.rs
Pass when: `tools/gate.sh` exits 0 and its last line is `GATE GREEN`.
CRITERIA:
1. Given every spec citation, when the specification test runs, then each locator is a read locator or an explicit not-read marker; tests/sverif.rs: specification_contracts.
2. Given the binding documents, when they are read, then the release scope agrees with PLAN.md; tests/doc_examples.rs.
KEY_TAIL: SVERIF-FIX-R2-2-FRESH-X-AND-SKIPPED-ROWS
TITLE: Finish the independent checks that stay SKIPPED
SIZE: m
DEPENDS_ON: none
TEXT:
F4. No ignored test is turned on. Close the SKIPPED rows when a pinned fluids source is available: fresh X points, the upstream inventory, maximum and subnormal inputs, and representative k and band recomputation.
Files it may change: tests/sverif.rs, tools/sverif/fresh_points.py, tests/sverif/generated/fresh_points.tsv, docs/sverif/report.md
Limits: tests only.
Pass when: `tools/gate.sh` exits 0 and its last line is `GATE GREEN`.
CRITERIA:
1. Given a pinned upstream source, when the generator runs, then every API has fresh X and O points with distinct rounded inputs; tests/sverif.rs: independent_routes.
2. Given the maximum and largest subnormal inputs of both types, when each function runs, then results match independent O within route tolerance; tests/sverif.rs: boundary_matrix.
