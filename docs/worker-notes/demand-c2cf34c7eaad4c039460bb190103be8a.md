I will inspect the four targeted modules and their existing tests, then add tests for observable mutation differences.
Production code and generated fixtures will remain unchanged; equivalent mutations will receive code-based explanations.
I will verify failing tests against representative mutations, run focused tests, and finish with the configured gate.
The mutation tool is installed; the initial run covers 139 default-feature mutations with two workers to respect the CPU limit. Private kernel status tests will expose fallback-only changes; SIMD requires a separate feature-enabled run.
Added public NaN payload and narrowing-boundary tests plus private kernel status tests. QEMU for x86-64 is available, so SIMD feature conjunctions can be checked with masked CPU features instead of being mislabeled equivalent.
Default focused tests pass. Added paired negative pressure inputs to distinguish invalid-input masks even when their signs cancel; SIMD tests now cover forced scalar, automatic selection, and independently disabled AVX2/FMA.
Focused SIMD tests pass in 0.90 seconds and clippy is clean. The full gate and a feature-enabled SIMD mutation run are active; equivalent narrowing changes involve disjoint bit fields or the identical shift at exponent 897.
The gate stopped in an existing prerequisite test: malformed Zenodo JSON timed out (null exit status instead of 1) under concurrent mutation load. I will rerun the unchanged gate after mutation work, and have documented eleven code-based equivalent mutations.
All private kernel tests pass after adding sign-cancellation cases. A second mutation run now uses the library and the new integration test, while the initial full-suite run continues; the SIMD-specific run checks all seven dispatch mutations.
