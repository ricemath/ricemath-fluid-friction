Not caught before this row: 31; killed by this row: 2; listed as equivalent: 23 (2 mutants of `src/colebrook.rs` remain open; see the end).

| Location | Mutation | Reason |
|---|---|---|
| src/batch.rs:123 friction_driver | delete match arm `(Some(&OK), Some(&x))` | The fallback `friction_factor_with` computes the same bits as the kernel lane (`64 / re`, `0.3164 / sqrt(sqrt(re))`), so only the speed changes. |
| src/batch.rs:265 darcy_weisbach_batch | delete match arm `(Some(&OK), Some(&x))` | `darcy_weisbach` uses the same expression and operation order as `darcy_weisbach_lanes`, so the fallback gives the same bits. |
| src/batch.rs:170 friction_factor_with_batch | delete arm `Method::Laminar` | Mode `MODE_OTHER` marks a lane `SCALAR` for `re >= 2040`, and `friction_factor_with(Laminar, ..)` gives the same `64 / re`; below 2040 the kernel gives `64 / re` for every mode. |
| src/batch.rs:171 friction_factor_with_batch | delete arm `Method::Blasius` | Mode `MODE_OTHER` sends the lane to `friction_factor_with(Blasius, ..)`, which calls `blasius` with the same `0.3164 / sqrt(sqrt(re))` as the kernel. |
| src/explicit_1976_1980.rs:84, 172, 212 | delete `-` of the constant `-4.0` or `-3.6` (col 28) | `term` is only used as `term * term`, so its sign does not change the result. |
| src/explicit_1980_1983.rs:48, 93, 139, 187, 230 | delete `-` in front of `T::from_f64(..)` (col 16) | `term` is only used as `term * term` (or `1 / (term * term)`), so its sign does not change the result. |
| src/float.rs:114 col 41 and col 62 | `\|` to `^` | The operands do not share a set bit: `(high & 0xfffff) << 3` has bits 3 to 22, `low & 7` has bits 0 to 2, and `^ 0x400000` binds before `\|` with an operand that has no bit 22. |
| src/float.rs:116 col 36 and col 50, :119 col 36 | `\|` to `^` | `sign` (bit 31), `0x7f80_0000` (bits 23 to 30) and `payload` (bits 0 to 22) are disjoint. |
| src/float.rs:124 | `<` to `<=` | At `exponent == 897` both branches give the shift 29 (`926 - 897`). |
| src/float.rs:125 | `\|` to `^` | `fraction` is below 2^52, so it has no bit 52. |
| src/float.rs:134 | `\|` to `^` | `biased + rounded` is below 2^31, so it has no bit 31 of `sign`. |
| src/simd/mod.rs:11, 17, 20, 21, 33 (5 mutation sites, 7 mutants) | all | `src/simd/mod.rs` is compiled only with the feature `simd`; the mutation run uses the default features, so the file is not part of the tested build. |

Killed by `tests/mutants_15_float_src_mod.rs`: src/colebrook.rs line 88 col 37 `/` to `*` and col 44 `+` to `-` (the Newton step then misses the equation near ed = 3.7).

Open (not killed, not shown equal): src/colebrook.rs line 85 col 32 `+` to `*` (only the start value of the Newton loop changes; the loop converges to the same bits on the points tried) and line 90 col 30 `||` to `&&` (no change on the points tried).
