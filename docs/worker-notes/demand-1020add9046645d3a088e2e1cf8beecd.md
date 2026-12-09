# Worker notes: FLUIDFRICTION-MUTANTS-12-COLEBROOK-FLOAT-SRC-MOD

Plan: read the six source files, write tests in tests/mutants_12_colebrook_float.rs (and #[cfg(test)]
modules for private fns) that kill the 36 MISSED mutants, list equivalent mutants in
docs/mutants/12-colebrook-float.md, then run cargo mutants (if present) and tools/gate.sh.
Why: the mutation run shows these operators are not checked by the tests of today.

- start: reading sources.
