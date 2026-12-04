I will inspect the existing gate and prerequisite tests, then reproduce the retained review failures.
I will keep changes within the gate and workflow paths, apart from this required work record.
I will preserve the prerequisite checks and action pins and use the repository gate to validate the fixes.
The focused prerequisite suite passes (38 tests); the full gate stops correctly at the missing Windows Rust target. I am reproducing the MinGW format diagnostics independently before changing the gate.
The new XLL compile regression failed with both retained diagnostics before the fix. The harness now reserves space for the full prefix and uses an explicit unsigned long long format; no warning flags were relaxed.
All 39 prerequisite and workflow regression tests now pass, including the new strict MinGW compilation test. I am checking the CI-pinned toolchain and the actual shared ESLint invocation before the final gate attempt.
Excel ESLint passes with the shared tools. Rust 1.100.1 lacks the Windows target locally; 1.99.1 has all required targets, so the full unmodified gate is running with RUSTUP_TOOLCHAIN=1.99.1 (CI remains pinned to 1.100.1).
The full gate with 1.99.1 also fails closed: that toolchain lacks rustfmt. I will not weaken prerequisites. I am validating the affected XLL build and runtime directly with available compilers and keeping the full-gate limitation explicit.
Strict XLL compilation is fixed. Direct XLL lint exposed additional existing diagnostics in the XLL sources and included test helpers; I am collecting the diagnostic list before deciding the smallest correction.
The XLL static library and both Windows binaries build. I am fixing the newly exposed XLL lint diagnostics without changing enabled checks; Wine initially failed because /run/user/1000 is read-only.
The 39 regression tests still pass after the XLL helper fixes. Rebuilt Windows binaries and lint checks are running; the required full gate remains blocked by locally incomplete Rust toolchain installations.
Removed all new lint exceptions: declaration macros now use a result typedef, and the included static helpers are headers. The repository exception baseline remains unchanged.
Repository lint-standard checks pass with the original 25 exceptions, and the final strict compile regression is running. Runtime verification is unavailable: Wine tries to create /run/user/1000/wine on a read-only mount even with a writable runtime-directory override.
Final checks: all 39 Node regression tests pass; lint-standard and shell syntax checks pass; no whitespace errors. The full gate and Wine runtime remain blocked by local toolchain components and the read-only Wine runtime path, respectively.
Final source check covers both xll.c and the harness with the exact gate compiler flags. Static helper additions moved from docs.c to docs.h and replay.c to replay.h; gate prerequisites, action pins and repository-file guards are preserved.
