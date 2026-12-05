Resolve the tools/gate.sh merge conflict while preserving both branches' validation requirements.
Read the repository plan, provenance, and gate configuration before editing.
Investigate the missing aarch64 target without weakening target or SIMD checks.
Run focused checks and the declared project gate; record any environment limitation.
Reproduced missing aarch64 target on stable; CI-pinned 1.100.1 has all required targets. Added a failing toolchain-alignment regression, then aligned rust-toolchain.toml with CI. Existing 41 prerequisite tests passed.
The full gate now passes prerequisites and all 42 prerequisite regressions, fixture/spec checks, formatting, Rust lint, and C lint; validation continues with every target check retained.
Host/default/no_std/SIMD suites pass. Both aarch64 NEON build checks and all 11 QEMU batch tests pass; the gate continues through language bindings.
C, wasm, and Excel checks pass. Wine failed because /run/user/1000 is read-only in this sandbox; rerun the unchanged gate with XDG_RUNTIME_DIR under ignored target/.
