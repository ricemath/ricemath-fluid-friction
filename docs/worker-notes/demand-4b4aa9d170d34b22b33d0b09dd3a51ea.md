I will inspect the verification plan, source provenance, and current skipped checks.
I will generate independent fresh and boundary reference points from the pinned source if available.
I will extend only the authorized verification paths, demonstrate failing tests, and run the project gate.
The current generator permits missing X and rewrites two out-of-scope artifacts; I will make output scope explicit and enforce pinned-source coverage when supplied. Python currently lacks oracle dependencies; checking local caches without network.
The strengthened fresh-input test failed on duplicated Blasius inputs, as intended. Cached wheels enabled offline O generation; no pinned fluids source was found. Extreme-row coverage now has a failing-first assertion before generation.
Extreme generation exposed the existing oracle bisection floor/residual limit at tiny Reynolds numbers. A scaled implicit Colebrook solve in the verification generator avoids that limit without editing protected oracle sources.
The first gate caught test-helper complexity; splitting evaluation from inventory assertions fixes it without lint exceptions. Strict extreme O agreement is disproved by Moody at largest f64 subnormal Re (intermediate overflow), so the report will retain that criterion as open.
Fresh O replay now passes with all six rounded friction inputs distinct. Extreme Wood inputs require a larger independently recomputed F8 k than the interior fixtures; the generator now records that k rather than hard-coding a relaxed tolerance.
Further extreme replay found Brkic 2011-1 returns a finite result where the real oracle is undefined. Those rows are exercised for result validity but explicitly do not claim O agreement. The strict owner criterion remains open; implementation is untouched.
Report updated with the exact unresolved source and boundary limitations. Generator output is confined by default to the authorized artifact; auxiliary generation requires an explicit switch. Finite float-reference rows use recomputed F8 tolerances, not manually entered expected values.
All eight focused verification tests pass (12.94 s total). The full gate has reached cargo test. Pinned-source coverage checks require at least one O/X pair per API, rather than demanding X at mathematically undefined points.
Added exact bit-pattern checks for every generated maximum/largest-subnormal input so a mislabeled ordinary input cannot satisfy extreme coverage. The full gate is proceeding through no_std host checks.
Final checks are in progress. No source-dependent SKIPPED row is marked closed, and the report separates numeric comparisons from diagnostic-only extreme rows.
Generation v3 computes extreme k against unrounded mpmath O. Pinned-source mode also verifies the imported friction.py is the clean file from the requested checkout, preventing an installed package from being mislabeled as pinned X.
Packed generated extreme records by function to stay within the repository row-size limit while retaining every oracle record. Final gate replay will use the latest generator and exact-input assertions.
Latest focused suite passed in 8.13 s. Final lint cleanup uses ordinary error-message variables and a separate pinned-source loader; no lint suppression was introduced.
Generation and the strengthened eight-test suite pass with packed records. Remaining scope is explicitly partial: obtain pinned source for X/inventory, and resolve or authorize handling of strict extreme-O failures and missing pressure/explicit-dispatch extremes.
Full gate has passed default/no_std Rust tests and reached emulated AArch64 tests. Latest focused suite: 8 passed, zero ignored, 12.56 s; Ruff passed.
Removed repeated fixture parsing introduced by the helper split: fresh replay now loads fixtures once per type and passes them by slice. This keeps the new tests fast on emulated targets as well as the host.
After caching fixture reads, the complete focused suite passes in 0.28 s. Final workspace clippy passes with warnings denied. The full gate has reached XLL checks.
Waiting for the remaining full-gate binding checks; no implementation or production API paths were edited.
The full gate stopped at Wine: its default server directory under /run/user/1000 is read-only. Rerunning with XDG_RUNTIME_DIR, TMPDIR and XDG_CACHE_HOME inside target/ fixes the environment without changing gate behavior.
