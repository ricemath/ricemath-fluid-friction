Implement the C99 header, C smoke checks, gate steps, and C API documentation within the assigned file set.
Read the repository plan and provenance first, then verify every declaration against the existing C exports.
Run the smoke test before and after gate integration and run the full offline gate.
Investigate the requested parameter-name mutation: C prototypes do not encode names in their ABI, so report the observed result honestly.
Smoke test first failed with missing header as expected; wrote the hand-maintained declarations and constants after checking C exports. Next integrate and measure the gate steps.
