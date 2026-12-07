KEY_TAIL: SVERIF-FIX-R3-1-CITATION-LOCATORS
TITLE: Read the missing spec citation locators
SIZE: m
DEPENDS_ON: none
TEXT:
F3 (D6.3, D6.4, D6.7). No ignored test is turned on. 71 spec citations still have locator "missing". Give each a locator that was read, or an explicit not-read marker, and make specification_contracts reject the bare word missing. Invent no citation.
Files it may change: spec/*.yaml, tests/sverif.rs
Pass when: `tools/gate.sh` exits 0 and its last line is `GATE GREEN`.
CRITERIA:
1. Given every spec citation, when specification_contracts runs, then no locator is the bare word missing; tests/sverif.rs: specification_contracts.
2. Given a citation not read, when the spec is read, then it carries the explicit not-read marker.
KEY_TAIL: SVERIF-FIX-R3-2-FRESH-X-SOURCE
TITLE: Add fresh X points from a pinned upstream source
SIZE: m
DEPENDS_ON: none
TEXT:
F4. No ignored test is turned on. When a pinned fluids checkout is available, run the generator with --fluids-src, add fresh X points and the upstream inventory, and close the SKIPPED rows that depend on them.
Files it may change: tests/sverif.rs, tools/sverif/fresh_points.py, tests/sverif/generated/fresh_points.tsv, docs/sverif/report.md
Limits: tests only.
Pass when: `tools/gate.sh` exits 0 and its last line is `GATE GREEN`.
CRITERIA:
1. Given a pinned upstream source, when the generator runs, then every API has fresh X and O points with distinct rounded inputs; tests/sverif.rs: independent_routes.
2. Given the maximum and largest subnormal inputs of both types, when each function runs, then results match independent O within route tolerance; tests/sverif.rs: boundary_matrix.
