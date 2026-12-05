Resolve the tools/gate.sh merge conflict while preserving both branches' checks.
Read PLAN.md and AGENTS.md before editing the gate.
Inspect the required target failure and validate with focused checks and the project gate.
Leave git metadata untouched; the launcher will commit the resolved files.
Reproduced the gate failure before editing: active stable lacks AArch64; checking the CI-pinned toolchain without relaxing prerequisites.
Added a regression test that failed for stable; pinned rust-toolchain.toml to the existing CI version 1.100.1, which already has every required target.
All 42 prerequisite regression tests pass, including missing-target failures and the new CI/local toolchain check; the full gate continues through Rust tests.
Confirmed the default checkout now selects 1.100.1; fixture integrity, specs, lints, and completed Rust tests remain green.
The gate passed host Rust suites, documentation, microcontroller build, and AArch64 lint/build; emulated AArch64 tests are running.
