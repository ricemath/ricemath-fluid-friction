# Worker notes: FLUIDFRICTION-MUTANTS-12-COLEBROOK-FLOAT-SRC-MOD

Plan: read the six source files, write tests in tests/mutants_12_colebrook_float.rs (and #[cfg(test)]
modules for private fns) that kill the 36 MISSED mutants, list equivalent mutants in
docs/mutants/12-colebrook-float.md, then run cargo mutants (if present) and tools/gate.sh.
Why: the mutation run shows these operators are not checked by the tests of today.

- start: reading sources.
- wrote tests: Colebrook residual (near-limit and general), tiny/subnormal re error reasons, NaN narrowing, kernel label.
- cargo mutants run needs approval (refused): fall back to hand mutations of colebrook L85, L88, L99.
- hand mutants colebrook L85, L88 col 37, L88 col 44 survive the residual tests (Newton still converges); listed in the doc.
- tools/gate.sh and cargo mutants need approval here (refused); ran lib + new tests with --features simd: pass.
- last: committed; remaining = a real cargo-mutants run and a gate run by the launcher.
- found: colebrook(1e-320, 3.6999) gives Ok(8.2e6), a wrong value for subnormal re; not fixed (tests only).
