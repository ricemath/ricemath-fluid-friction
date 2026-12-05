Resolve the merge conflict in tools/gate.sh while preserving both branches' validation intent.
Read the repository plan and rules before editing the conflicted script.
Inspect the conflict, combine the relevant checks, and run the declared project gate.
Keep the authorized branch and leave git metadata unchanged for the launcher.
Resolved the AArch64 conflict by retaining mandatory target/QEMU execution and adding explicit --features simd to those commands; bash syntax and all 41 prerequisite regression tests pass.
The full gate stops at its prerequisite check because aarch64-unknown-linux-gnu is not installed; running host SIMD validation separately next.
