I will inspect the verification plan, source provenance, and current skipped checks.
I will generate independent fresh and boundary reference points from the pinned source if available.
I will extend only the authorized verification paths, demonstrate failing tests, and run the project gate.
The current generator permits missing X and rewrites two out-of-scope artifacts; I will make output scope explicit and enforce pinned-source coverage when supplied. Python currently lacks oracle dependencies; checking local caches without network.
The strengthened fresh-input test failed on duplicated Blasius inputs, as intended. Cached wheels enabled offline O generation; no pinned fluids source was found. Extreme-row coverage now has a failing-first assertion before generation.
Extreme generation exposed the existing oracle bisection floor/residual limit at tiny Reynolds numbers. A scaled implicit Colebrook solve in the verification generator avoids that limit without editing protected oracle sources.
The first gate caught test-helper complexity; splitting evaluation from inventory assertions fixes it without lint exceptions. Strict extreme O agreement is disproved by Moody at largest f64 subnormal Re (intermediate overflow), so the report will retain that criterion as open.
Fresh O replay now passes with all six rounded friction inputs distinct. Extreme Wood inputs require a larger independently recomputed F8 k than the interior fixtures; the generator now records that k rather than hard-coding a relaxed tolerance.
Further extreme replay found Brkic 2011-1 returns a finite result where the real oracle is undefined. Those rows are exercised for result validity but explicitly do not claim O agreement. The strict owner criterion remains open; implementation is untouched.
