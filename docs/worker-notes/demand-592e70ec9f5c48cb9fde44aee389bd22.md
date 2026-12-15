Implement the Ada Colebrook and dispatch packages from the repository definitions.
Read the plan, provenance, existing Ada support, Rust tests, and Go ports.
Write failing Ada tests first, then implement within the assigned Ada scope.
Replay f64 and f32 fixtures, run focused checks, and finish with the project gate.
The prerequisite commit contains no float helpers, libm ports, or replay helper; correlation packages are absent too. Implement generic algorithm and routing seams, test them independently, and report the remaining integration honestly.
Failing tests proved the missing packages. Generic Colebrook and dispatch now compile and pass basic f32/f64 checks; static error texts avoid generic-instance access lifetime failures. Next add fixture replay and boundary tests.
All 278 f64 and 276 f32 Colebrook rows pass routes O and X with test-only system math; f64 residuals pass. Input error kind/name/order and all 34 dispatch choices pass focused builds. Started the full project gate.
Ada gate passed: warnings-as-errors build, formatting, 10 SPARK checks, and all three AUnit cases; gnatcheck is absent and skipped. Full gate is still running. Missing math/correlation dependencies prevent final public instances and full dispatch fixture replay.
Confirmed every method name exists in both fixture files. Final focused AUnit run and whitespace checks pass; test execution is well below one minute. Full gate has passed Rust host checks and is running aarch64 emulation.
