I will inspect the existing wasm number forms and the retained declaration/coverage failures.
I will fix the generator or coverage lists within the authorized scope, preserving the plain API.
I will run focused wasm, consumer, generation, and lint checks; the full gate is reserved for the factory.
The wasm release build passed. Found stale 43-member assumptions in check-types.mjs and replay.mjs; I will update their explicit declaration-based coverage and run both checks.
The declaration check now passes for 43 plain members plus 129 forms; all 11 number-form tests and language coverage pass. I am adding negative regression checks so the revised coverage checks still reject omissions.
All 19 wasm README/measured/pipe tests, smoke checks, Rust fmt/clippy, TypeScript, Ruff, and lint baseline checks pass. Combined native fixture replay passed 19,638 calls with identical bits; focused Excel and generation checks are running.
The new negative coverage regressions pass in under a second. Excel replay rejected the combined ducts/uncertain stream I supplied; its gate expects the default scalar stream, so I am rerunning with that exact generator invocation and no source change.
Finished: Excel passes all 26 tests with the gate's scalar stream (9,633 equal-bit lines, zero differences); number-form/regression tests pass 14/14, other wasm tests pass 19/19, all focused generation/lint checks pass, and fixture hashes are unchanged. The full gate was not run, as instructed; the factory must verify GATE GREEN.
