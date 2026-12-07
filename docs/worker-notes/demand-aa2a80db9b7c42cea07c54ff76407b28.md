I will complete independent verification in the existing sverif tests and generator.
I will inspect the plan, provenance, reports, and bounded specs before editing.
I will add failing checks first, preserve generated-data provenance, and run focused tests plus the gate.
Inspected the existing fresh sampler: it uses aggregate counts and lacks exact endpoint rows. I will add generated boundary metadata and enforce per-API coverage before extending derivations.
The new boundary test fails as expected because generated boundary evidence is absent. Cached oracle packages are available; no pinned fluids clone has been found, so X availability will remain explicit.
Added generators for exact adjacent endpoints and independent Lambert W / tolerance / P derivations. Generation needs a compatible cached Python for numpy; the system Python has a different ABI.
Focused tests demonstrated missing boundary/derivation evidence. Fixed-sampler regeneration exposed an outdated pressure-oracle call; adapting it inside the authorized generator before rerunning.
Independent derivations now pass for 30 two-input formulas in both types. Boundary replay exposed a representable endpoint NoValue; identifying it with a precise assertion before deciding whether it is documented float underflow.
Boundary evidence retains mathematical O and separately marks independently predicted rough-pipe division underflow. Added exact Tsal branch equality and adjacent dispatcher checks; running lint and the full gate.
All seven active sverif tests pass, with the existing regression still ignored. Added persisted high-argument closed-form evidence for both precisions; full gate is running after lint corrections.
Generator and seven active Rust tests pass after persisting closed-form/implicit agreement and checking oracle-selected monotonicity with combined roundoff allowances. Fresh X and upstream inventory remain unavailable without the pinned source; no network was used.
- 2026-12-07T00:01:14Z launcher: no commit for 60 s; 393 s elapsed. Files changed so far: docs/worker-notes/demand-aa2a80db9b7c42cea07c54ff76407b28.md, tests/sverif.rs, tests/sverif/generated/boundaries.tsv, tests/sverif/generated/derivations.tsv, tests/sverif/generated/fresh_points.tsv, tools/sverif/fresh_points.py.
The final route test now runs fresh O/X replay itself for all 38 APIs. Generator also rejects both the wrong Clamond constant sign and the rounded smooth-pipe 0.8 constant via independent root equations.
Pressure generation now supports upstream one_phase_dP X whenever the optional pinned clone is supplied. Remaining broader report work includes paired extreme-input coverage and the unavailable upstream inventory; report text was outside the authorized edit paths.
Final Python lint required binding root-equation loop variables in lambdas; corrected without numeric changes. Gate has passed host/no_std/SIMD/aarch64 and C smoke/replay stages so far.
Packed generated records by function to keep the row below its 400-added-line limit; outputs now carry generator/version/Python/numpy/precision/source provenance. Final focused verification is running.
Gate stopped at Wine because its inherited runtime path is read-only. Rerunning with task-local runtime, temporary, and cache directories; no gate prerequisite is disabled.
Final audit tightened boundary inventory to all 75 bound axes per type and all three distinct sides, and uses the shared fixture Colebrook tolerance in combined-error bounds.
