Implement the native fixture-results example and Node equal-bits replay within the assigned file set.
Read the plan, provenance, C replay, and existing wasm wrapper before writing the protocol.
Verify failure detection with one temporary f32 argument swap, restore it, then run the declared gate.
Record replay counts, timing, and verification results here for the launcher commit.
- 2026-11-30T08:23:32Z launcher: no commit for 60 s; 90 s elapsed. Files changed so far: docs/worker-notes/demand-7ebb2c2209af4d6388bf00bcc25c233b.md.
Baseline failed as expected: fixture_results example absent. Added the native protocol, Node comparison, and gate step; native generation now succeeds.
Focused replay passed: 18,810 equal-bit calls, 12 JavaScript laminar equalities; F=9,406, W=8,888, P=258, Q=258. Node replay alone took 0.19 seconds. Next: temporary argument-swap detection and protocol rejection checks.
Mutation check: an initial macro parameter rename preserved argument order and changed no behavior; restored. One actual re/ed swap in direct32 made replay exit 1, reporting moody f32 status and bit differences (first 20 differences); correct source restored and rebuilt. The harness assertion expected laminar in the capped output and was too strict; actual replay detection succeeded.
Protocol checks rejected missing END, wrong END count, and missing member coverage. Both absent-Node and absent-target branches printed the required SKIPPED text and exited successfully.
Full nice -n 10 tools/gate.sh exited 0 and ended GATE GREEN; wasm build, type check, smoke, and replay ran without skipping. New gate step measured 0.52 seconds including native generation and Node replay.
Commit-message evidence for launcher: 18,810 calls with equal bits across f64/f32; 12 laminar JavaScript equalities; 0.52 seconds added. Actual f32 argument swap rejected with exit 1 and moody f32 status/bit differences, then restored. No git write performed under launcher rules.
Finished: native example, Node replay, gate step, and proof documentation complete; protected fixture, shared test, lockfile, and wasm source paths unchanged from the authorized base.
