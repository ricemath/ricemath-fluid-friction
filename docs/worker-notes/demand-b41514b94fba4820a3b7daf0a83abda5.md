I will verify the release-state changes already on this checkout and the retained gate failure.
I will inspect the repository rules and the Go lint configuration before choosing a narrow fix.
I will preserve release metadata and unrelated code, then run focused checks and tools/gate.sh.
The release edits are already present; the merged Go wrapper uses built-in float types in public signatures, so I am checking the existing fix before changing code.
Focused golangci-lint passed with 0 issues. The full gate is running; no source edit is needed for the reported unexported-return finding.
Gate release metadata, fixture integrity, specs, formatting and clippy checks passed; continuing the remaining language checks without source changes.
Rust, C API and WebAssembly tests passed, including README examples and 44 doctests; the full gate continues with no_std and platform checks.
The no_std host tests, rustdoc and microcontroller build passed; the gate is now testing SIMD support. No source files changed.
SIMD host checks passed, as did the aarch64 no_std build; QEMU batch tests are running and have reported no failures.
QEMU SIMD, C function coverage, wasm smoke/replay and all 17 Excel tests passed; the gate is building the XLL next.
The XLL cross build and static checks passed; the UDF harness is starting under Wine. The reported Go lint finding remains resolved on the base.
The XLL harness passed all 38 registrations and fixture replay. The gate stopped because staticcheck could not write its default cache outside the writable checkout; rerunning with XDG_CACHE_HOME and GOLANGCI_LINT_CACHE under target.
The gate rerun with writable cache directories has passed its initial checks and reached the test suites; the first run passed all checks before staticcheck.
The rerun passed Rust tests, no_std, docs and SIMD host checks; aarch64 checks are running. Only the required worker notes have changed.
QEMU, C API and WebAssembly checks passed again; the rerun is now in Excel checks and will then reach Go with writable caches.
All 17 Excel tests passed again; XLL static checks are running before the Go stage. No additional implementation change is indicated.
The full gate passed staticcheck and golangci-lint with 0 issues using writable caches, confirming the retained review finding is resolved on this base. Go race tests and later language checks remain.
Go race tests passed for native and C bindings; benchmark smoke runs passed. The gate is cross-building Go targets next.
- 2026-12-20T18:40:56Z launcher: no commit for 60 s; 881 s elapsed. Files changed so far: .github/workflows/ci.yml, .github/workflows/npm.yml, .github/workflows/release.yml, docs/worker-notes/demand-b41514b94fba4820a3b7daf0a83abda5.md, go/cgo/frictioncgo.go.
The gate exposed stale 0.1.1 versions in Ada. Updated the five packet-authorized Ada/R/Python-lock files to 0.1.2; only the two local packages changed in the lockfile. Running the focused Ada regression and locked Python checks.
All seven Ada regression tests now pass. Corrected the Python lock update to use its actual Rust package name, ricemath-fluid-friction-pyo3; locked offline metadata passes.
Focused Ada validation is fully green: build, formatting, 10 proved checks and both AUnit tests. Started the complete gate with the five release-version fixes and writable caches.
The complete gate has passed the initial checks and Rust suites with the version fixes; waiting for downstream language validation.
The complete run passed Rust, QEMU, C API and wasm validation and reached Excel. Changes remain limited to release-version fields and required worker notes.
Excel and the XLL harness passed in the full run; the gate has reached Go lint and will then validate the corrected Ada release fields.
The full gate passed Go lint/race/cross-builds, Ada validation and 107 Python tests. R built as 0.1.2 and is replaying fixtures.
R fixture replay is still progressing without reported failures; its package installation and release-version check passed. Waiting for the full gate.
R completed with 11 tests, 0 failures and 0 errors. The 0.1.2 wheel built with --locked, and installed-wheel replay/parity tests passed; PyO3 package lint/build checks are next.
PyO3 fmt/clippy/build/wheel and all 30 tests passed. The gate is now running Perl validation, followed by MATLAB, Fortran and COBOL.
Perl passed 970 repository tests and 150 standalone package tests. MATLAB generated-file/lint checks passed; Octave tests are progressing, including the package install test.
Final: the full gate exited 0 and ended GATE GREEN with writable XDG_CACHE_HOME/GOLANGCI_LINT_CACHE under target. MATLAB replay had 0 differences and COBOL passed. The installed fpm rejected --build-dir but returned success, so Fortran execution was not verified; no unrelated gate change was made.
