Resolve the existing tools/gate.sh merge conflict while preserving both branches' checks.
Read the project plan and provenance before changing the gate.
Validate the resolved shell script and run the declared project gate.
Investigate the reported missing Rust target without weakening required validation.
The tree already has a resolved gate and no conflict markers; reproduced the missing-target failure on the active stable toolchain.
CI pins Rust 1.100.1, whose installed targets include aarch64; next run prerequisite tests and the full gate with that toolchain.
All 41 existing prerequisite regressions pass; bash syntax and git diff whitespace checks pass.
The full offline gate with Rust 1.100.1 passed prerequisite, fixture, spec and formatting checks and is running clippy.
