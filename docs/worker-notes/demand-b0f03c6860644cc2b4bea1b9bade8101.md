Resolve the launcher-started merge conflict in tools/gate.sh while preserving both sides' checks.
Read PLAN.md and AGENTS.md before changing the gate; keep the authorized branch and leave git metadata alone.
Inspect the conflict and nearby gate checks, then make the smallest compatible resolution.
Run shell validation and the project gate; record the outcome here.
Confirmed bash syntax failed at the conflict marker; removed the conflicting duplicate JS_TOOLS/PATH setup because the merged gate already exports both at startup. Shell syntax now passes; running the complete gate next.
The full gate stops at its prerequisite check: aarch64-unknown-linux-gnu is not installed. Kept that required check intact; running the prerequisite regressions, workflow-pin checks, fixture/spec checks, shell syntax checks, and offline workspace tests available here.
All 41 gate-prerequisite regressions passed, including shared JavaScript tool precedence and XLL compilation. Workflow pins, six fixture hashes, 38 specs, shell syntax, and diff whitespace checks passed; offline workspace tests are still compiling.
Finished: offline workspace tests and doctests all passed. Conflict resolution is complete and all available focused checks pass; tools/gate.sh cannot reach GATE GREEN here because its required aarch64-unknown-linux-gnu Rust target is missing. No gate requirement was weakened.
