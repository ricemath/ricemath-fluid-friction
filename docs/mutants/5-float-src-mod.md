Mutants not caught before this row: 29; killed by this row: 1; listed as equivalent: 28.

# Mutants of src/float.rs, src/simd/mod.rs, src/batch.rs and the explicit correlations

Command (default features):
`CARGO_NET_OFFLINE=true cargo mutants -p ricemath-fluid-friction -f src/float.rs -f src/simd/mod.rs -f src/explicit_1980_1983.rs -f src/batch.rs -f src/explicit_1976_1980.rs -f src/explicit_1984_2002.rs --no-shuffle -j 4 -o target/mutants-float-src-mod`

Line numbers are those of the mutation report; find each place by its function and operator.

## Killed by this row

| Location | Mutation | Test |
|---|---|---|
| src/float.rs:114 (narrow) | col 62 `\|` to `^` | `narrowing_a_quiet_nan_keeps_it_quiet` in `tests/mutants_5_float_src_mod.rs`: a quiet NaN payload already has bit 22, so `^ 0x0040_0000` clears it and gives infinity. |

## Equivalent mutants

### src/float.rs (narrow): the two operands of `|` have no common set bit, so `|` and `^` give the same bits

| Location | Mutation | Reason |
|---|---|---|
| src/float.rs:114 (narrow) | col 41 `\|` to `^` | `(high & 0x000f_ffff) << 3` has bits 3 to 22 only and `u32::from(low & 7)` has bits 0 to 2 only. |
| src/float.rs:116 (narrow) | col 36 `\|` to `^` | `sign` is 0 or bit 31 only and `0x7f80_0000` has bits 23 to 30 only. |
| src/float.rs:116 (narrow) | col 50 `\|` to `^` | `payload` is at most `0x007f_ffff` (bits 0 to 22) and the other operand has bits 23 to 31 only. |
| src/float.rs:119 (narrow) | col 36 `\|` to `^` | `sign` is 0 or bit 31 only and `0x7f80_0000` has bits 23 to 30 only. |
| src/float.rs:124 (narrow) | col 29 `<` to `<=` | At `exponent == 897` both branches give `shift == 29` (`926 - 897 == 29`). |
| src/float.rs:125 (narrow) | col 32 `\|` to `^` | `fraction` is masked to bits 0 to 51 and `1 << 52` is bit 52 only. |
| src/float.rs:134 (narrow) | col 25 `\|` to `^` | `exponent <= 1150` here, so `biased + rounded <= (253 << 23) + (1 << 24) < 1 << 31` and never sets bit 31, the only bit of `sign`. |

### Explicit correlations: the deleted `-` is the sign of a factor that is then squared

`(-x) * (-x)` and `x * x` are the same IEEE 754 value with the same bits (the sign of a product is the
XOR of the signs and the magnitude is unchanged), so the result `C / (term * term)` does not change.

| Location | Mutation | Reason |
|---|---|---|
| src/explicit_1976_1980.rs:84 (swamee_jain_1976) | col 28 delete `-` | `-4.0` is a factor of `term`, and only `term * term` is used. |
| src/explicit_1976_1980.rs:172 (chen_1979) | col 28 delete `-` | `-4.0` is a factor of `term`, and only `term * term` is used. |
| src/explicit_1976_1980.rs:212 (round_1980) | col 28 delete `-` | `-3.6` is a factor of `term`, and only `term * term` is used. |
| src/explicit_1980_1983.rs:48 (shacham_1980) | col 16 delete `-` | `-T::from_f64(4.0)` is a factor of `term`, and only `term * term` is used. |
| src/explicit_1980_1983.rs:93 (barr_1981) | col 16 delete `-` | The negated constant is a factor of `term`, and only `term * term` is used. |
| src/explicit_1980_1983.rs:139 (zigrang_sylvester_1) | col 16 delete `-` | The negated constant is a factor of `term`, and only `term * term` is used. |
| src/explicit_1980_1983.rs:187 (zigrang_sylvester_2) | col 16 delete `-` | The negated constant is a factor of `term`, and only `term * term` is used. |
| src/explicit_1980_1983.rs:230 (haaland) | col 16 delete `-` | `-T::from_f64(3.6)` is a factor of `term`, and only `term * term` is used. |
| src/explicit_1984_2002.rs:194 (manadilli_1997) | col 24 delete `-` | `-T::from_f64(2.0)` is a factor of `inverse_sqrt`, and only `inverse_sqrt * inverse_sqrt` is used. |
| src/explicit_1984_2002.rs:242 (romeo_2002) | col 24 delete `-` | `-T::from_f64(2.0)` is a factor of `inverse_sqrt`, and only `inverse_sqrt * inverse_sqrt` is used. |

### src/batch.rs: the lane fast path and the scalar fallback give the same value

The lane kernels (`src/batch/kernel.rs` and `src/simd/`) are written to give the bits of the scalar
function; `tests/batch.rs` and `tests/batch_kernels.rs` check this bit for bit. A lane with code `OK`
only skips a scalar call; it does not change the value.

| Location | Mutation | Reason |
|---|---|---|
| src/batch.rs:123 (friction_driver) | col 17 delete match arm `(Some(&kernel::OK), Some(&x))` | Every lane then takes `friction_factor_with(method, re, ed)`, which gives the same bits as the lane value. |
| src/batch.rs:170 (friction_factor_with_batch) | col 9 delete match arm `Method::Laminar` | `MODE_OTHER` sends the lanes at or above the transition to the scalar `friction_factor_with(Method::Laminar, ..)`, which gives the same bits. |
| src/batch.rs:171 (friction_factor_with_batch) | col 9 delete match arm `Method::Blasius` | `MODE_OTHER` sends the lanes at or above the transition to the scalar `friction_factor_with(Method::Blasius, ..)`, which gives the same bits. |
| src/batch.rs:265 (darcy_weisbach_batch) | col 17 delete match arm `(Some(&kernel::OK), Some(&x))` | Every lane then takes `darcy_weisbach(..)`, which gives the same bits as the lane value. |

### src/simd/mod.rs: not compiled by the command above

`src/lib.rs` declares `mod simd` only with `#[cfg(feature = "simd")]`, and the command above uses the
default features, so these mutants change no compiled code. With `--features simd` the new test
`batch_kernel_label_follows_the_selection_rule` kills the ones marked "killed with simd" (checked by
hand on an x86-64 host with AVX2 and FMA).

| Location | Mutation | Reason |
|---|---|---|
| src/simd/mod.rs:8 (vector_enabled) | col 5 replace with `false` | Not compiled under default features; killed with simd on an AVX2 and FMA host. |
| src/simd/mod.rs:8 (vector_enabled) | col 5 replace with `true` | Not compiled under default features; with simd it is killed only when the label must be `scalar` (no AVX2 or FMA, or `RICEMATH_FLUID_FRICTION_BATCH_KERNEL=scalar`). |
| src/simd/mod.rs:14 (vector_enabled) | col 55 `&&` to `\|\|` | Not compiled under default features; with simd it differs only on a host that has exactly one of AVX2 and FMA. |
| src/simd/mod.rs:17 (vector_enabled) | col 78 `!=` to `==` | Not compiled under default features; killed with simd on an AVX2 and FMA host. |
| src/simd/mod.rs:18 (vector_enabled) | col 17 `&&` to `\|\|` | Not compiled under default features; with simd it differs only when the variable is `scalar` (the test then expects `scalar`). |
| src/simd/mod.rs:30 (kernel_name) | col 5 replace with `""` | Not compiled under default features; killed with simd (the label must be one of the three names). |
| src/simd/mod.rs:30 (kernel_name) | col 5 replace with `"xyzzy"` | Not compiled under default features; killed with simd (the label must be one of the three names). |
