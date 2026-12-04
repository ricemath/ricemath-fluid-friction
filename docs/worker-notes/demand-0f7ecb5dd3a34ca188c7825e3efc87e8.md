I will continue the existing CI gate implementation without changing its acceptance criteria.
I will reproduce retained failures and fix only gate and workflow code.
I will run prerequisite regressions and the declared full gate, recording outcomes here.
Initial prerequisite suite passed all 41 tests. Existing code includes JavaScript PATH and XLL fixes; full gate is running to reproduce any remaining failure.
Strengthened the target regression: an alternate installed toolchain must not mask a missing active target. It failed as expected before removing the automatic toolchain fallback; rerunning tests now.
Removed toolchain switching; all 41 regressions now pass, including alternate-toolchain masking coverage. Full gate has passed prerequisite checks and C, JavaScript, Python, and shell lint; Rust tests continue.
The first full gate was interrupted because gate.sh changed while Bash was executing it, shifting its read position. Syntax checks pass. Restarting the full gate against the final script.
Final-script prerequisite regressions are running within the restarted gate. No further gate edits will be made while it runs.
- 2026-12-04T19:14:57Z launcher: no commit for 60 s; 213 s elapsed. Files changed so far: .github/workflows/gate-prerequisites.mjs, docs/worker-notes/demand-0f7ecb5dd3a34ca188c7825e3efc87e8.md, tools/gate.sh.
Restarted gate passed host tests, no_std tests and builds, documentation checks, and aarch64 clippy/build. QEMU tests are passing; language bindings and XLL checks follow.
Full gate passed through XLL compilation and lint, then Wine failed because its inherited runtime directory is read-only. Added a failing regression and set XDG_RUNTIME_DIR to target/xll for the Wine invocation.
Wine ignored the XDG_RUNTIME_DIR override; investigating its runtime directory selection before another gate run.
Wine also fails with TMPDIR and XDG_RUNTIME_DIR overrides and a fresh prefix: its server requires read-only /run/user/1001. Removed the ineffective override; full gate remains blocked by sandbox filesystem access. Running remaining binding checks directly.
Final prerequisite suite passes all 41 tests; shell syntax and whitespace checks pass. XLL imports no GCC runtime DLL. Go checks continue; Wine startup is the only observed full-gate blocker.
Remaining checks reached staticcheck but its default cache is read-only. Rerunning binding checks with XDG_CACHE_HOME under target; this changes only the test process environment.
- 2026-12-04T19:19:01Z launcher: no commit for 60 s; 457 s elapsed. Files changed so far: .github/workflows/gate-prerequisites.mjs, docs/worker-notes/demand-0f7ecb5dd3a34ca188c7825e3efc87e8.md, tools/gate.sh.
With a writable cache, Go staticcheck and golangci-lint report zero issues. Go race tests and benchmarks pass; cross-build checks are running.
All Go cross-builds pass. Python lint and 94 ctypes tests pass; pyo3 fmt and clippy pass, and its release/wheel build continues.
All remaining binding checks pass: Go lint/race/cross-builds, Python ctypes 94 tests, pyo3 wheel and 30 tests, Perl lint and 14 tests. No code test failures remain observed.
Retained repository guards: no C files; Excel metadata generator, manifest, and add-in builder. Existing JavaScript tools precedence and XLL warning/runtime fixes remain intact.
Finished: removed automatic Rust toolchain switching and strengthened missing-target stubs to expose masking by an alternate toolchain. All 41 prerequisite tests, shell syntax, and whitespace checks pass. Full gate cannot reach GATE GREEN here because Wine cannot create its server directory under read-only /run/user/1001; XLL UDF execution requires an unrestricted runner.
