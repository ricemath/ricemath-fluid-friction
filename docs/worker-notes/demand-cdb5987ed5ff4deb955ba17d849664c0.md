Resolve the tools/gate.sh merge conflict while preserving both branches' checks.
Read PLAN.md and AGENTS.md before editing the gate.
Inspect the required target failure and validate with focused checks and the project gate.
Leave git metadata untouched; the launcher will commit the resolved files.
Reproduced the gate failure before editing: active stable lacks AArch64; checking the CI-pinned toolchain without relaxing prerequisites.
Added a regression test that failed for stable; pinned rust-toolchain.toml to the existing CI version 1.100.1, which already has every required target.
All 42 prerequisite regression tests pass, including missing-target failures and the new CI/local toolchain check; the full gate continues through Rust tests.
Confirmed the default checkout now selects 1.100.1; fixture integrity, specs, lints, and completed Rust tests remain green.
The gate passed host Rust suites, documentation, microcontroller build, and AArch64 lint/build; emulated AArch64 tests are running.
- 2026-12-05T00:35:07Z launcher: no commit for 60 s; 181 s elapsed. Files changed so far: .github/workflows/gate-prerequisites.mjs, .github/workflows/gate-setup.sh, .github/workflows/release-ci.yml, docs/worker-notes/demand-cdb5987ed5ff4deb955ba17d849664c0.md, excel-xll/src/xll.c, excel-xll/tests/docs.h, excel-xll/tests/harness.c, excel-xll/tests/replay.h, rust-toolchain.toml, tools/gate.sh.
AArch64 emulation, C tests, and WebAssembly replay passed; the gate is now checking Excel types and formatting.
Excel lint, Prettier --check, all 17 Excel tests, and the add-in build passed; XLL checks continue with all gate checks preserved.
The full gate reached Wine, which failed because /run/user/1000 is read-only; rerunning with Wine runtime and prefix directories under target/ for sandbox-compatible validation.
- 2026-12-05T00:36:37Z launcher: no commit for 60 s; 271 s elapsed. Files changed so far: .github/workflows/gate-prerequisites.mjs, .github/workflows/gate-setup.sh, .github/workflows/release-ci.yml, docs/worker-notes/demand-cdb5987ed5ff4deb955ba17d849664c0.md, excel-xll/src/xll.c, excel-xll/tests/docs.h, excel-xll/tests/harness.c, excel-xll/tests/replay.h, rust-toolchain.toml, tools/gate.sh.
The gate rerun continues with the repository-selected pinned toolchain and writable Wine directories; no validation checks have been disabled.
The gate rerun continues with the repository-selected pinned toolchain and writable Wine directories; no validation checks have been disabled.
The rerun again passed through Excel but Wine still selected the read-only /run/user/1000 directory despite invocation overrides; inspecting the gate invocation to determine whether validation can finish in this sandbox.
Full gate validation is blocked only at Wine server creation in the read-only runtime directory; running the remaining unchanged Go/Python/Perl gate commands separately (without printing GATE GREEN).
Go checks also needed writable cache paths; rerunning the remaining gate section with caches under target/, without changing checked-in gate behavior.
Go lint and race-detector tests passed; cross builds and the remaining Python/Perl checks are still running with writable build caches.
Go cross-platform builds passed; Python lint/format and all 94 ctypes tests passed; PyO3 validation is compiling next.
- 2026-12-05T00:42:40Z launcher: no commit for 60 s; 634 s elapsed. Files changed so far: .github/workflows/gate-prerequisites.mjs, .github/workflows/gate-setup.sh, .github/workflows/release-ci.yml, docs/worker-notes/demand-cdb5987ed5ff4deb955ba17d849664c0.md, excel-xll/src/xll.c, excel-xll/tests/docs.h, excel-xll/tests/harness.c, excel-xll/tests/replay.h, rust-toolchain.toml, tools/gate.sh.
Finished: pinned local Rust to CI 1.100.1 and added a regression test (red before fix, green after); all 42 prerequisite tests and all runnable gate checks passed, including 30 PyO3 and 14 Perl tests. Full gate remains blocked at XLL Wine server creation by read-only /run/user/1000; no gate checks were weakened, and the launcher retains commit responsibility.
