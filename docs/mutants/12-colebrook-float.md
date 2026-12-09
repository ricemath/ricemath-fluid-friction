Not caught before this row: 36. Killed by this row (expected, see status): 9. Listed as equivalent or not killed: 27.

# Mutants of row 12: colebrook, float, simd, batch, explicit 1976-1983

Tests: `tests/mutants_12_colebrook_float.rs`, `src/float.rs` (`narrowing_keeps_the_quiet_bit_of_a_nan`)
and `src/simd/mod.rs` (`kernel_label_follows_detection_and_override`).

Status words: *killed (hand)* means the change was made by hand and a new test failed;
*killed (reason)* means a new test checks the exact value that the change alters, but the full
cargo-mutants run was not done in this row; *survived (hand)* means the change was made by hand
and every test passed.

## Killed

| Location | Mutation | Status | Test |
|---|---|---|---|
| src/colebrook.rs:74 | `>` to `>=` | killed (reason) | `tiny_re_errors_keep_their_reason`: at `ed = 3.3`, `re = 1e-300` the general path gives the "no solution" reason; the Newton branch gives the "no positive finite value" reason. |
| src/colebrook.rs:99 | `<` to `<=` | killed (reason) | `subnormal_re_near_the_limit`: `den = -0` at `re = 1e-315`, `ed = 3.699999999`; the change returns `value(inf)` with the other reason. |
| src/colebrook.rs:99 | `&&` to `\|\|` | killed (reason) | same test: `-0 < 0` is false but `-0` is finite. |
| src/colebrook.rs:106 | `\|\|` to `&&` | killed (reason) | `tiny_re_errors_keep_their_reason`: `den >= 0` must give the "no solution" reason, not the reason of `value`. |
| src/float.rs:114 col 62 | `\|` to `^` | killed (reason) | `narrowing_keeps_the_quiet_bit_of_a_nan`: the f64 quiet bit lands on f32 bit 22, the same bit as `0x0040_0000`, so XOR clears it and `f64::NAN` becomes infinity. |
| src/simd/mod.rs:11 | `vector_enabled` -> `false` | killed (reason), only with `--features simd` on an AVX2+FMA host | `kernel_label_follows_detection_and_override` |
| src/simd/mod.rs:20 | `!=` to `==` | killed (reason), same condition | same test |
| src/simd/mod.rs:33 | `kernel_name` -> `""` | killed (reason), only with `--features simd` | same test |
| src/simd/mod.rs:33 | `kernel_name` -> `"xyzzy"` | killed (reason), only with `--features simd` | same test |

Note: the cargo-mutants command of the row uses the default features, which do not compile
`src/simd/mod.rs`; under that command every mutant of that file stays MISSED.

## Equivalent or not killed

| Location | Mutation | Why no test sees it |
|---|---|---|
| src/batch.rs:123 | delete arm `(Some(&kernel::OK), Some(&x))` | The fallback `friction_factor_with` gives the same bits as the kernel lane, as the module doc of `batch.rs` states. |
| src/batch.rs:265 | delete arm `(Some(&kernel::OK), Some(&x))` | The fallback `darcy_weisbach` gives the same bits as the kernel lane. |
| src/batch.rs:170 | delete arm `Method::Laminar` | With `MODE_OTHER` every lane that the kernel does not finish goes to the scalar `friction_factor_with(Method::Laminar, ..)`, which gives the same bits. |
| src/batch.rs:171 | delete arm `Method::Blasius` | Same: the scalar Blasius path gives the bits the Blasius kernel gives. |
| src/colebrook.rs:85 | `+` to `*` | survived (hand): only the Newton start changes, and Newton converges to the same root in fewer than 12 steps. |
| src/colebrook.rs:88 col 37 | `/` to `*` | survived (hand): the step is a damped Newton step that still converges in 12 steps for every tested `re` and `ed`. |
| src/colebrook.rs:88 col 44 | `+` to `-` | survived (hand): near the root `d` is small, so `1/(1-d)` and `1/(1+d)` give the same convergence. |
| src/colebrook.rs:90 | `\|\|` to `&&` | The break only guards a Newton step that leaves `d > -1`; no tested input makes the step leave that range. |
| src/colebrook.rs:94 | `*` to `/` | The stop test only ends the loop early; the step just applied is already below the rounding of `d`, so the result does not change at the tested tolerance. |
| src/explicit_1976_1980.rs:84 | delete `-` | The result uses `term * term`, and `(-t) * (-t)` has the same bits as `t * t`. |
| src/explicit_1976_1980.rs:172 | delete `-` | Same: the sign of `term` is squared away. |
| src/explicit_1976_1980.rs:212 | delete `-` | Same: the sign of `term` is squared away. |
| src/explicit_1980_1983.rs:48 | delete `-` | Same: the sign of `term` is squared away. |
| src/explicit_1980_1983.rs:93 | delete `-` | Same: the sign of `term` is squared away. |
| src/explicit_1980_1983.rs:139 | delete `-` | Same: the sign of `term` is squared away. |
| src/explicit_1980_1983.rs:187 | delete `-` | Same: the sign of `term` is squared away. |
| src/explicit_1980_1983.rs:230 | delete `-` | Same: the sign of `term` is squared away. |
| src/float.rs:114 col 41 | `\|` to `^` | `(high & 0xfffff) << 3` has bits 3..22 and `low & 7` has bits 0..2: no common bit, so XOR equals OR. |
| src/float.rs:116 col 36 | `\|` to `^` | `sign` (bit 31) and `0x7f80_0000` (bits 23..30) have no common bit. |
| src/float.rs:116 col 50 | `\|` to `^` | The payload has only bits 0..22, apart from the sign and exponent bits. |
| src/float.rs:119 | `\|` to `^` | `sign` and `0x7f80_0000` have no common bit. |
| src/float.rs:124 | `<` to `<=` | At `exponent = 897` both arms give `shift = 29` (`926 - 897 = 29`). |
| src/float.rs:125 | `\|` to `^` | `fraction` has bits 0..51 and `1 << 52` is bit 52. |
| src/float.rs:134 | `\|` to `^` | `biased + rounded` is below `2^31` (`biased <= 253 << 23`, `rounded <= 2^24`), so it has no common bit with `sign`. |
| src/simd/mod.rs:11 | `vector_enabled` -> `true` | On an AVX2+FMA host the real value is `true` when the override is not set; the gate runs the lib tests with the override unset. |
| src/simd/mod.rs:17 | `&&` to `\|\|` | On a host with both AVX2 and FMA, `a && b` equals `a \|\| b`. |
| src/simd/mod.rs:21 | `&&` to `\|\|` | With the override unset and both features present, both operands are true. |
