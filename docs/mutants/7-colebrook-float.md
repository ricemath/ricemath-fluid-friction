Mutants not caught before this row: 37; killed by this row: 11; listed as equivalent: 26 (of these, 9 are not proven equal; see "Not killed").

# Mutants of src/colebrook.rs, src/float.rs and src/simd/mod.rs

Command (default features):
`CARGO_NET_OFFLINE=true cargo mutants -p ricemath-fluid-friction -f src/colebrook.rs -f src/float.rs -f src/simd/mod.rs --no-shuffle -j 4 -o target/mutants-colebrook-float`

The command could not be run in the session of this row. Each mutant of the list was put in by
hand, the tests (`--lib`, `colebrook`, `fixtures`, `edge_inputs`, `mutants_5_float_src_mod` and
`mutants_7_colebrook_float`) were run, and the change was undone. Line numbers are those of the
list; find each place by its function and operator.

## Killed by this row

All are killed by `near_the_limit_the_factor_solves_the_equation` in
`tests/mutants_7_colebrook_float.rs`. That test checks that the factor of the branch `ed > 3.3`
solves the Colebrook equation to 64 eps, for `3.3 < ed < 3.7` and `10 <= re <= 1e15`.

| Location | Mutation |
|---|---|
| src/colebrook.rs:87 (colebrook) | col 23 `*` to `/` |
| src/colebrook.rs:87 (colebrook) | col 33 `+` to `*` |
| src/colebrook.rs:87 (colebrook) | col 33 `+` to `-` |
| src/colebrook.rs:88 (colebrook) | col 31 `+` to `*` |
| src/colebrook.rs:88 (colebrook) | col 31 `+` to `-` |
| src/colebrook.rs:88 (colebrook) | col 44 `+` to `*` |
| src/colebrook.rs:89 (colebrook) | col 26 `-` to `+` |
| src/colebrook.rs:90 (colebrook) | col 38 `<=` to `>` |
| src/colebrook.rs:90 (colebrook) | col 41 delete `-` |
| src/colebrook.rs:94 (colebrook) | col 27 `<=` to `>` |
| src/colebrook.rs:94 (colebrook) | col 41 `*` to `+` |

## Equivalent mutants

### src/simd/mod.rs: the module is not compiled with the default features

`src/lib.rs` declares `mod simd` only under `#[cfg(feature = "simd")]`, and `simd` is not a default
feature in `Cargo.toml`. The command above builds the default features, so no test can see these changes.
With `--features simd`, `kernel_name` in `tests/batch.rs` checks the label.

| Location | Mutation | Reason |
|---|---|---|
| src/simd/mod.rs:11 (vector_enabled) | replace with `false` | The module is not compiled with the default features. |
| src/simd/mod.rs:11 (vector_enabled) | replace with `true` | The module is not compiled with the default features. |
| src/simd/mod.rs:17 (vector_enabled) | col 55 `&&` to `\|\|` | The module is not compiled with the default features. |
| src/simd/mod.rs:20 (vector_enabled) | col 78 `!=` to `==` | The module is not compiled with the default features. |
| src/simd/mod.rs:21 (vector_enabled) | col 17 `&&` to `\|\|` | The module is not compiled with the default features. |
| src/simd/mod.rs:33 (kernel_name) | replace with `""` | The module is not compiled with the default features. |
| src/simd/mod.rs:33 (kernel_name) | replace with `"xyzzy"` | The module is not compiled with the default features. |

### src/float.rs (narrow)

| Location | Mutation | Reason |
|---|---|---|
| src/float.rs:114 (narrow) | col 41 `\|` to `^` | `(high & 0x000f_ffff) << 3` has bits 3 to 22 only and `u32::from(low & 7)` has bits 0 to 2 only. |
| src/float.rs:114 (narrow) | col 62 `\|` to `^` | `^` binds tighter than `\|`, so the mutant is `a \| (b ^ 0x0040_0000)`, and `b = u32::from(low & 7)` has no bit 22, so `b ^ bit22 == b \| bit22`. |
| src/float.rs:116 (narrow) | col 36 `\|` to `^` | `sign` is 0 or bit 31 only and `0x7f80_0000` has bits 23 to 30 only. |
| src/float.rs:116 (narrow) | col 50 `\|` to `^` | `payload` is at most `0x007f_ffff` (bits 0 to 22) and the other operand has bits 23 to 31 only. |
| src/float.rs:119 (narrow) | col 36 `\|` to `^` | `sign` is 0 or bit 31 only and `0x7f80_0000` has bits 23 to 30 only. |
| src/float.rs:124 (narrow) | col 29 `<` to `<=` | At `exponent == 897` both branches give `shift == 29` (`926 - 897 == 29`). |
| src/float.rs:125 (narrow) | col 32 `\|` to `^` | `fraction` is masked to bits 0 to 51 and `1 << 52` is bit 52 only. |
| src/float.rs:134 (narrow) | col 25 `\|` to `^` | `exponent <= 1150` here, so `biased + rounded < 1 << 31` never sets bit 31, the only bit of `sign`. |

### src/colebrook.rs (colebrook), branch `ed > 3.3`: the Newton loop converges to the same `d`

| Location | Mutation | Reason |
|---|---|---|
| src/colebrook.rs:85 (colebrook) | col 23 `*` to `+` | Only the start value `d` of the Newton loop changes, and the loop (up to 12 steps, stop at `\|step\| <= eps \|d\|`) converges to the same root of `g`. |
| src/colebrook.rs:85 (colebrook) | col 32 `+` to `*` | Only the start value `d` of the Newton loop changes, and the loop converges to the same root of `g`. |
| src/colebrook.rs:85 (colebrook) | col 32 `+` to `-` | Only the start value `d` of the Newton loop changes, and the loop converges to the same root of `g`. |
| src/colebrook.rs:88 (colebrook) | col 37 `/` to `*` | Only the slope `x + 1/(1+d)` becomes `x + (1+d)`, and with `\|d\| < 0.11` and the stop test on `g` the loop reaches the same root. |
| src/colebrook.rs:88 (colebrook) | col 44 `+` to `-` | Only the slope `x + 1/(1+d)` becomes `x + 1/(1-d)`, and with `\|d\| < 0.11` the loop still reaches the same root of `g`. |

## Not killed

No test of this row tells these mutants from the real code. They are not proven equal.

| Location | Mutation | Reason |
|---|---|---|
| src/colebrook.rs:74 (colebrook) | col 11 `>` to `>=` | At `ed == 3.3` both branches solve the same equation and agree to rounding, and no fixture row at `ed = 3.3` gives exact bits. |
| src/colebrook.rs:90 (colebrook) | col 30 `\|\|` to `&&` | The `break` never runs for a tested input: the iterates stay in `[s, 0]` with `s > -0.11`, so `next` is never NaN and never `<= -1`. |
| src/colebrook.rs:94 (colebrook) | col 41 `*` to `/` | The stop test `\|step\| <= eps / \|d\|` stops at most one step earlier, after quadratic convergence, so the same `d` results. |
| src/colebrook.rs:99 (colebrook) | col 16 `<` to `<=` | `den == 0` needs `d == 0`, which with `s < 0` happens only when `x * s` underflows, and then both paths give `NoValue`. |
| src/colebrook.rs:99 (colebrook) | col 26 `&&` to `\|\|` | `den` is negative and finite for every input that reaches it, except `d = -0` from underflow, where both paths give `NoValue`. |
| src/colebrook.rs:106 (colebrook) | col 23 `\|\|` to `&&` | A sweep of `1e-30 <= re <= 1` and `2.5 <= ed < 3.7` found `den` at this line exactly 0 when not negative, and `C / 0` is infinite, so `value` gives `NoValue` in both. |
