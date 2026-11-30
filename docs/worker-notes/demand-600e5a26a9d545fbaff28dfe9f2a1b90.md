I will complete the WebAssembly user document and add the Node example in the assigned file set.
I will add the gate comparison using the existing C example pattern.
I will capture expected output from the built module, then verify one changed digit fails.
I will run the project gate and record its result and added runtime; the launcher handles commits.
Read the assigned documentation, wrapper API and gate. CodeGraph confirmed this checkout but returned no source. Added the comparison step first to demonstrate failure before implementation.
Test-first full gate failed at the new step because example.mjs was absent; all preceding steps passed. Added the example and captured its actual stdout into docs/wasm.md. Focused run passed in 0.032 s with 34 method lines, Pa and 257 invalid_input re.
Negative check passed: changed exactly one expected-output digit, ran the full gate, and observed exit 1 at the WebAssembly example diff (4.622 s). Restored the correct document in a finally block. Commit message must record this result.
