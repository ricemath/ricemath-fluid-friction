Implement the C99 header, C smoke checks, gate steps, and C API documentation within the assigned file set.
Read the repository plan and provenance first, then verify every declaration against the existing C exports.
Run the smoke test before and after gate integration and run the full offline gate.
Investigate the requested parameter-name mutation: C prototypes do not encode names in their ABI, so report the observed result honestly.
Smoke test first failed with missing header as expected; wrote the hand-maintained declarations and constants after checking C exports. Next integrate and measure the gate steps.
Focused validation passed: 7 smoke checks, C++11 strict syntax check, and 83 header declarations. First-build added gate steps took 2.082 s; archive size was 24,259,552 bytes; smoke execution took 0.000981 s.
Tried the requested header-only Colebrook parameter-name swap exactly once: compilation succeeded and all 7 checks still passed (exit 0). C parameter names do not affect argument positions or ABI; the requested failure cannot occur from that mutation. Restored the correct declaration. No Rust correction was needed.
Commit handoff: include the declaration count, mutation result, timing, and archive size above in the launcher commit message; this session cannot write git metadata. Next run the full offline gate.
Full offline gate exited 0 and ended GATE GREEN; both C steps ran without SKIPPED lines. All 83 declarations match archive symbols, constants match Rust, and smoke.c is 46 lines. Final implementation is complete; the requested name-only mutation failure is impossible in C and its actual passing result is recorded above. No git writes were made by this session.
