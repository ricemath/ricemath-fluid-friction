I will inspect the four targeted modules and their existing tests, then add tests for observable mutation differences.
Production code and generated fixtures will remain unchanged; equivalent mutations will receive code-based explanations.
I will verify failing tests against representative mutations, run focused tests, and finish with the configured gate.
The mutation tool is installed; the initial run covers 139 default-feature mutations with two workers to respect the CPU limit. Private kernel status tests will expose fallback-only changes; SIMD requires a separate feature-enabled run.
