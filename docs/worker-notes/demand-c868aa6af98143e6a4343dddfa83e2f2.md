Continue the retained uncertainty implementation and resolve the review's missing public-function specifications.
Read PLAN.md, AGENTS.md, and provenance before inspecting the affected code.
Preserve plain APIs and formulas; validate the fix with focused checks and tools/gate.sh.
Keep edits within the packet's scope and record outcomes here.
Reproduced the four missing-spec errors; added specifications with exact signatures, covariance formulas, range warnings, and existing validation routes. Running focused Rust tests before the full gate.
Focused uncertainty tests pass. Further gate checks expose macro inventory gaps, missing page declarations, and pre-existing formatting/docs issues; fixing these without weakening the checks.
- 2026-12-23T10:50:55Z launcher: no commit for 60 s; 181 s elapsed. Files changed so far: docs/worker-notes/demand-c868aa6af98143e6a4343dddfa83e2f2.md, spec/annular_hydraulic_diameter_propagate.yaml, spec/annular_hydraulic_diameter_u.yaml, spec/rectangular_hydraulic_diameter_propagate.yaml, spec/rectangular_hydraulic_diameter_u.yaml, src/colebrook.rs, src/duct_laminar.rs, src/explicit_1947_1973.rs, src/explicit_1976_1980.rs, src/uncertain.rs, tests/plain_api_support/mod.rs, tests/uncertain.rs.
