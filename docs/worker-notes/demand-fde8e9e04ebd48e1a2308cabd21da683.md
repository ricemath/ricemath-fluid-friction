I will inspect the C status-input boundary and the repository rules.
I will add focused exported-API tests or document equivalence for the reported mutant.
I will verify the mutation where tooling permits and run the project gate.
Production code and existing tests will remain unchanged.
The index contains no C API symbols, so direct source inspection was necessary. The mutation changes status 256 from input 0 to -1; it is observable through the exported helper. Starting the baseline mutation run.
Added the boundary regression and a core-backed exported-error check, plus the mutant disposition document. The initial mutation command needed its target parent directory created; it is now running.
Baseline cargo-mutants 27.1.0 reproduced exactly one survivor at line 128 (31 caught, 1 missed). Both new tests pass in 0.02 seconds. Formatted the new test file; rerunning all 32 mutants.
The second full mutation run has passed its unmutated baseline. No production changes were needed; waiting for the mutation results before the gate.
Second full mutation run: all 32 mutants caught in 61 seconds, with no MISSED or TIMEOUT result. Starting the unchanged project gate.
Gate passed fixture/spec checks, formatting, Rust clippy, and lint self-tests; C checks are in progress. Mutation evidence is now recorded in the disposition document.
- 2026-12-04T03:43:14Z launcher: no commit for 60 s; 275 s elapsed. Files changed so far: capi/tests/mutants_1_status_input.rs, docs/mutants/capi-1-status-input.md, docs/worker-notes/demand-fde8e9e04ebd48e1a2308cabd21da683.md.
Workspace tests passed, including both new regressions in 0.01 seconds; validation report matched. Gate is building and testing no-default-features next.
- 2026-12-04T03:44:45Z launcher: no commit for 60 s; 366 s elapsed. Files changed so far: capi/tests/mutants_1_status_input.rs, docs/mutants/capi-1-status-input.md, docs/worker-notes/demand-fde8e9e04ebd48e1a2308cabd21da683.md.
Gate passed no_std, rustdoc, microcontroller build, ARM tests under QEMU, and C checks (541 checks across 83 exports). Continuing through remaining language bindings.
Gate passed WebAssembly replay (18810 equal-bit calls) and all 17 Excel tests. Windows XLL checks are next; no gate failure has occurred.
Final: all 32 mutants are caught and workspace tests pass. Gate exited 1 at existing XLL clang-tidy errors (macro-parentheses, assignment-in-if-condition, and other findings). Verified capi/src and excel-xll are unchanged against the supplied base. Protected paths prevent fixing the unrelated gate failure; recorded it in the mutant report.
