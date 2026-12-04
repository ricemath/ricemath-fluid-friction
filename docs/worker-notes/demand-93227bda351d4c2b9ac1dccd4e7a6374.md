Continue the existing CI gate implementation and resolve the retained gate failures.
Inspect the gate and workflow regression tests before changing the allowed files.
Reproduce failures, fix their causes, and verify the full gate ends with GATE GREEN.
Preserve required prerequisites, pinned actions, and repository-file guards.
The existing 39 prerequisite regression tests pass; the full gate is running to reproduce the remaining Wine load failure.
Added a failing regression: Wine currently receives a relative Unix DLL path, while the harness passes that argument directly to LoadLibraryW; verify an absolute Windows path instead.
The Wine path regression failed with the old invocation and passes after converting the DLL argument to an absolute Z: path; shell syntax passes. The full gate continues through Rust tests.
Rust workspace tests are passing so far; the DLL-path fix stays within tools/gate.sh and its Node regression test, with no XLL source changes.
The gate passed workspace tests, lint checks, fixture verification and the validation report; it is checking no_std and cross-platform builds next.
All 40 Node regressions pass. Extended the new Wine invocation test to a directory containing spaces; no_std tests and documentation checks have also passed in the gate.
- 2026-12-04T18:59:03Z launcher: no commit for 60 s; 285 s elapsed. Files changed so far: .github/workflows/gate-prerequisites.mjs, docs/worker-notes/demand-93227bda351d4c2b9ac1dccd4e7a6374.md, tools/gate.sh.
Microcontroller and scalar SIMD checks passed; waiting for aarch64 and downstream bindings in the full gate, with the Wine path regression green.
The aarch64 builds and QEMU unit tests passed. Continuing the full gate toward the real Wine harness to confirm the DLL load fix.
- 2026-12-04T19:00:40Z launcher: no commit for 60 s; 381 s elapsed. Files changed so far: .github/workflows/gate-prerequisites.mjs, docs/worker-notes/demand-93227bda351d4c2b9ac1dccd4e7a6374.md, tools/gate.sh.
WebAssembly and all Excel checks passed, including the formerly failing ESLint step. XLL compilation passed with warnings as errors; Wine follows XLL lint.
The gate reached Wine but its inherited runtime directory is read-only in this sandbox. Retrying the harness with a private runtime directory under target/, without weakening any gate check.
Wine also ignores an alternate XDG_RUNTIME_DIR and cannot create its server directory under the sandbox's read-only /run/user/1000. No outside paths or services changed. Running the remaining Go, Python and Perl steps separately; full Wine execution remains environment-blocked.
Final prerequisite regression suite passes all 40 tests. Full gate is blocked only at Wine startup by the sandbox runtime directory; downstream binding checks are running separately.
Go build/vet and formatting passed; staticcheck hit a read-only host cache. Retrying downstream checks with XDG_CACHE_HOME under target/ so writes remain inside the checkout.
The full 40-test regression suite is green, including a path with spaces. Downstream checks now use a writable cache inside target/; full-gate completion still requires writable Wine runtime storage.
Binary import inspection found libgcc_s_seh-1.dll is required by the XLL but absent in Wine. Adding a focused linker regression before statically linking GCC runtime support; bcryptprimitives.dll is present.
The new linker regression reproduced the missing GCC runtime DLL dependency and passes after -static-libgcc. Rebuilding the actual XLL to verify its import table; Go race tests passed and cross builds continue.
All 41 Node regressions pass after the path and static GCC runtime fixes. Actual XLL relinking and the remaining binding tests are being verified; no gate skip paths were added.
Actual XLL rebuild passes and its import table no longer names libgcc_s_seh-1.dll. All Go checks passed. Retrying Python/Perl checks using raw script text after streamed extraction was truncated by tooling.
Confirmed the rebuilt XLL has no external GCC runtime DLL import. Existing repository-file guards (C sources, metadata generator, manifest and add-in builder) remain unchanged; Python/Perl verification continues.
Python ctypes tests passed (94 tests); PyO3 formatting and clippy passed, and the release wheel build is running before its tests and Perl checks.
Finished: 41 Node regressions pass; XLL rebuild passes without libgcc_s_seh-1.dll imports; all Go checks, 94 ctypes tests, 30 PyO3 tests and 14 Perl tests pass. Full tools/gate.sh reached Wine after earlier steps passed, then stopped because /run/user/1000/wine is read-only in this sandbox. A full gate rerun with writable Wine runtime storage remains required; no skips or host changes were introduced.
