I will resolve the safety-contract merge conflict and restore the core unsafe prohibition.
I will inspect the SIMD dispatch and preserve scalar result bits and lane errors with safe kernels.
I will update focused regression checks and run the declared gate before handing off.
Only authorized task paths and this required work record will change.
Resolved the merge by retaining the core safety contract and incoming numeric checks; safe kernels were already present. The lint checker fails because it still requires the removed SIMD exception; next update that obsolete contract and its self-tests.
