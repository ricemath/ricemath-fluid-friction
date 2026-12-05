Mutants not caught before this row: 1; killed by this row: 1; equivalent: 0.

| Location | Mutation | Disposition and reason |
|---|---|---|
| `capi/src/lib.rs:128`, `rm_friction_status_input` | `status < 256` to `status <= 256` | Killed by `status_input_decodes_exact_byte_boundary` in `capi/tests/mutants_1_status_input.rs`: status 256 must decode to input position 0, but the mutation returns -1. |

The helper accepts an `i32` status directly, so status 256 is observable even
though normal invalid-input exports produce status 257 for their first input.
The test also covers adjacent byte boundaries and signed integer extremes.
`status_input_matches_exported_core_errors` checks encoded errors against the
core result and verifies the exact status, kind, name, position, and output bits.

There are no equivalent mutants in the supplied survivor list.

Validation with cargo-mutants 27.1.0 used
`CARGO_NET_OFFLINE=true cargo mutants -p ricemath-fluid-friction-capi -f capi/src/lib.rs --no-shuffle -j 4 -o target/mutants-capi-1`:
the baseline caught 31 of 32 mutants and missed the listed mutation; after the
new tests, all 32 were caught, with no missed mutants or timeouts.

Both new tests passed in the offline workspace test run in 0.01 seconds.
`nice -n 10 tools/gate.sh` passed the Rust, C, WebAssembly, and Excel checks,
then exited 1 on existing clang-tidy errors in `excel-xll/`, including
`bugprone-macro-parentheses` in `excel-xll/src/xll.c:184` and
`bugprone-assignment-in-if-condition` in `excel-xll/tests/docs.c:48`.
Those files are unchanged and outside this row's permitted file set; the gate
did not reach `GATE GREEN`.
