Mutants not caught before this row: 29; killed by this row: 1; listed as equivalent: 28 (of these, 5 are not proven equal; see "Not proven equal").

# Mutants of src/colebrook.rs, src/float.rs, src/simd/mod.rs and src/batch.rs

Command (default features):
`CARGO_NET_OFFLINE=true cargo mutants -p ricemath-fluid-friction -f src/colebrook.rs -f src/float.rs -f src/simd/mod.rs -f src/batch.rs --no-shuffle -j 4 -o target/mutants-colebrook-float`

The run at the head of this row: 165 mutants, 129 caught, 8 unviable, 28 missed (exactly the 28
entries of the tables below), no timeout. Line numbers are those of the task list; find each place by its function and its operator. The rows
5, 7, 8 and 9 (`docs/mutants/9-colebrook-float.md`) give the same reasons for most places; this row
checked them again in the code.

## Killed by this row

| Location | Mutation | Test |
|---|---|---|
| src/colebrook.rs:85 (colebrook) | col 32 `+` to `-` | `branch_near_the_limit_solves_the_equation_when_x_is_near_one` in `tests/mutants_11_colebrook_float.rs`: for `x` just above 1 the start value `x s / (x - 1)` is below -1, the loop stops, and the general path gives a factor that does not solve the equation (for example `re = 2.18031, ed = 3.6` gives 7208.9). |

## Equivalent mutants

### src/simd/mod.rs: the module is not compiled with the default features

| Location | Mutation | Reason |
|---|---|---|
| src/simd/mod.rs:11 (vector_enabled) | replace with `false` | `src/lib.rs` declares `mod simd` only under `#[cfg(feature = "simd")]`, which is not a default feature and which the command does not enable. |
| src/simd/mod.rs:11 (vector_enabled) | replace with `true` | `mod simd` is compiled only with the feature `simd`, which the command does not enable. |
| src/simd/mod.rs:17 (vector_enabled) | col 55 `&&` to `\|\|` | `mod simd` is compiled only with the feature `simd`, which the command does not enable. |
| src/simd/mod.rs:20 (vector_enabled) | col 78 `!=` to `==` | `mod simd` is compiled only with the feature `simd`, which the command does not enable. |
| src/simd/mod.rs:21 (vector_enabled) | col 17 `&&` to `\|\|` | `mod simd` is compiled only with the feature `simd`, which the command does not enable. |
| src/simd/mod.rs:33 (kernel_name) | replace with `""` | `mod simd` is compiled only with the feature `simd`; with it, the test `kernel_name` in `tests/batch.rs` checks the label through `batch_kernel`. |
| src/simd/mod.rs:33 (kernel_name) | replace with `"xyzzy"` | `mod simd` is compiled only with the feature `simd`; with it, the test `kernel_name` in `tests/batch.rs` checks the label through `batch_kernel`. |

### src/float.rs (narrow): the operands of `|` have no common set bit, so `|` and `^` are equal

| Location | Mutation | Reason |
|---|---|---|
| src/float.rs:114 (narrow) | col 41 `\|` to `^` | `(high & 0x000f_ffff) << 3` has bits 3 to 22 only and `u32::from(low & 7)` has bits 0 to 2 only. |
| src/float.rs:114 (narrow) | col 62 `\|` to `^` | `^` binds tighter than `\|`, so the mutant is `a \| (b ^ 0x0040_0000)` with `b = u32::from(low & 7)`, which has no bit 22. |
| src/float.rs:116 (narrow) | col 36 `\|` to `^` | `sign` is 0 or bit 31 only and `0x7f80_0000` has bits 23 to 30 only. |
| src/float.rs:116 (narrow) | col 50 `\|` to `^` | `payload` is at most `0x007f_ffff` and the other operand has bits 23 to 31 only. |
| src/float.rs:119 (narrow) | col 36 `\|` to `^` | `sign` is 0 or bit 31 only and `0x7f80_0000` has bits 23 to 30 only. |
| src/float.rs:124 (narrow) | col 29 `<` to `<=` | At `exponent == 897` both branches give `shift == 29` (`926 - 897 == 29`). |
| src/float.rs:125 (narrow) | col 32 `\|` to `^` | `fraction` is masked to bits 0 to 51 and `1 << 52` is bit 52 only. |
| src/float.rs:134 (narrow) | col 25 `\|` to `^` | `exponent <= 1150` here, so `biased + rounded < 1 << 31` and never has bit 31, the only bit of `sign`. |

### src/batch.rs: the scalar fallback gives the same bits as the lane kernel

| Location | Mutation | Reason |
|---|---|---|
| src/batch.rs:123 (friction_driver) | col 17 delete match arm `(Some(&kernel::OK), Some(&x))` | The kernel writes `OK` only for `64 / re` or `0.3164 / re.sqrt().sqrt()`, and the fallback `friction_factor_with` computes the same expression, so the `_` arm gives the same `Ok` bits. |
| src/batch.rs:170 (friction_factor_with_batch) | col 9 delete match arm `Method::Laminar` | With `MODE_OTHER` the kernel gives `SCALAR` for `re >= 2040`, and the lane goes to `friction_factor_with(Method::Laminar, ..)`, which calls `laminar` (`64 / re`). |
| src/batch.rs:171 (friction_factor_with_batch) | col 9 delete match arm `Method::Blasius` | With `MODE_OTHER` the kernel gives `SCALAR` for `re >= 2040`, and the lane goes to `friction_factor_with(Method::Blasius, ..)`, which calls `blasius`, the same expression. |
| src/batch.rs:265 (darcy_weisbach_batch) | col 17 delete match arm `(Some(&kernel::OK), Some(&x))` | The kernel computes `fd * l / d * rho * v * v / 2` after the same checks, in the same order, as `darcy_weisbach`, so the fallback gives the same bits. |

### src/colebrook.rs (colebrook), branch `ed > 3.3`: the Newton loop reaches the same root

| Location | Mutation | Reason |
|---|---|---|
| src/colebrook.rs:85 (colebrook) | col 32 `+` to `*` | The start value becomes `d = s`, which is in `(-0.11, 0)` like the real start, and the loop (up to 12 steps, stop at `\|step\| <= eps \|d\|`) converges to the same root of `g`. |
| src/colebrook.rs:88 (colebrook) | col 37 `/` to `*` | Only the slope `x + 1/(1+d)` becomes `x + (1+d)`; with `\|d\| < 0.11` the ratio of the two slopes is within about 0.2 of 1, so the loop still reaches the same root of `g` in 12 steps. |
| src/colebrook.rs:88 (colebrook) | col 44 `+` to `-` | Only the slope becomes `x + 1/(1-d)`; with `\|d\| < 0.11` the loop still reaches the same root of `g` in 12 steps. |
| src/colebrook.rs:90 (colebrook) | col 30 `\|\|` to `&&` | The start `d = x s/(x+1)` gives `g(d) < 0`, and `g` is increasing and concave, so the Newton iterates rise to the root from the left and are never NaN or `<= -1`; the `break` never runs (guard: `newton_loop_near_the_limit_stays_finite_for_extreme_re` in `tests/mutants_9_colebrook_float.rs`). |

## Not proven equal

No test tells these mutants from the real code, and no exact reference value is available.

| Location | Mutation | Reason |
|---|---|---|
| src/colebrook.rs:74 (colebrook) | col 11 `>` to `>=` | At `ed == 3.3` both branches solve the equation (guard: `both_sides_of_the_branch_limit_solve_the_equation` in `tests/mutants_9_colebrook_float.rs`) and differ by about 1e-14 relative, and no fixture row at `ed = 3.3` gives exact bits. |
| src/colebrook.rs:94 (colebrook) | col 41 `*` to `/` | The stop test `\|step\| <= eps / \|d\|` stops at most one step earlier, after quadratic convergence, so the same `d` results. |
| src/colebrook.rs:99 (colebrook) | col 16 `<` to `<=` | `den == 0` needs `d == 0`, which with `s < 0` happens only when `x * s` underflows, and then both paths give `NoValue`. |
| src/colebrook.rs:99 (colebrook) | col 26 `&&` to `\|\|` | `den` is negative and finite for every input that reaches it, except `d = -0` from underflow, where both paths give `NoValue`. |
| src/colebrook.rs:106 (colebrook) | col 23 `\|\|` to `&&` | Where `den` is not negative it is exactly 0, and `C / 0` is infinite, so `value` gives `NoValue` in both. |
