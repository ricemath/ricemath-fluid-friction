Previously uncaught: 40; killed by this row: 28; equivalent: 12.

Locations below refer to the production lines in the supplied mutation list.
Tests change no production code, dependencies, fixtures, or specifications.

| Location | Equivalent mutation | Code fact |
| --- | --- | --- |
| `src/batch.rs:123`, `friction_driver` | Delete `OK` match arm | The fallback calls the same scalar operation with the same inputs, and the kernel promises identical result bits. |
| `src/batch.rs:170`, `friction_factor_with_batch` | Delete `Method::Laminar` arm | `MODE_OTHER` falls back above the transition to the selected scalar Laminar method, preserving its result. |
| `src/batch.rs:171`, `friction_factor_with_batch` | Delete `Method::Blasius` arm | `MODE_OTHER` falls back above the transition to the selected scalar Blasius method, preserving its result. |
| `src/batch.rs:265`, `darcy_weisbach_batch` | Delete `OK` match arm | The fallback repeats the kernel's scalar arithmetic in the same order and returns the same result. |
| `src/float.rs:114:41`, `narrow` | `\|` to `^` | The shifted high payload occupies bits 3–22 and `low & 7` occupies bits 0–2, so the fields do not overlap. |
| `src/float.rs:114:62`, `narrow` | `\|` to `^` | XOR binds more tightly than OR, so the mutant is `high_payload \| (low_payload ^ quiet_bit)`, and the low three payload bits never overlap the quiet bit. |
| `src/float.rs:116:36`, `narrow` | `\|` to `^` | The sign bit and exponent mask occupy disjoint bits. |
| `src/float.rs:116:50`, `narrow` | `\|` to `^` | The combined sign/exponent mask occupies bits 23–31 and the payload occupies bits 0–22. |
| `src/float.rs:119:36`, `narrow` | `\|` to `^` | The sign and infinity exponent mask occupy disjoint bits. |
| `src/float.rs:124:29`, `narrow` | `<` to `<=` | At exponent 897 both branches select a shift of 29 because `926 - 897 = 29`. |
| `src/float.rs:125:32`, `narrow` | `\|` to `^` | The fraction mask excludes the hidden significand bit at bit 52. |
| `src/float.rs:134:25`, `narrow` | `\|` to `^` | The rounded magnitude is at most positive infinity and therefore never overlaps the sign bit. |

The default-feature mutation command also generates the following seven mutations
in a module excluded without `simd`; these are feature-dependent, not equivalent.
They are exercised separately with `--features simd -- --test mutants_3_float_kernel`.

| Location | Mutation | Observable check |
| --- | --- | --- |
| `src/simd/mod.rs:8`, `vector_enabled` | Return `false` | Automatic selection on a supported CPU must name its vector kernel. |
| `src/simd/mod.rs:8`, `vector_enabled` | Return `true` | An explicit scalar setting must name the scalar kernel. |
| `src/simd/mod.rs:14`, `vector_enabled` | `&&` to `\|\|` | Independently masking AVX2 and FMA must select scalar in both cases. |
| `src/simd/mod.rs:17`, `vector_enabled` | `!=` to `==` | Fresh processes check explicit scalar, automatic, and unset environment settings. |
| `src/simd/mod.rs:18`, `vector_enabled` | `&&` to `\|\|` | A supported CPU with the scalar setting must select scalar. |
| `src/simd/mod.rs:30`, `kernel_name` | Return `""` | The selected kernel name must exactly equal its documented label. |
| `src/simd/mod.rs:30`, `kernel_name` | Return `"xyzzy"` | The selected kernel name must exactly equal its documented label. |

The other regressions cover `BatchError` text, exact NaN payload/sign bits,
strict finite positivity, friction lane status and untouched fallback values,
and every pressure input including pairs of invalid signs whose product is
positive. Expected numeric results use exact binary mathematics, not copied
correlation formulas. Each new test runs in under five seconds.

QEMU CPU masking is used when `qemu-x86_64` is installed; otherwise that one
hardware-variant test returns without running, and it must be checked in an
environment with QEMU before claiming the AVX2/FMA mutation is caught.

Audit commands use `nice -n 10` and two workers, as required by the repository
CPU limit. The initial complete-suite audit was interrupted after repeated
21-second timeouts, including equivalent changes. The repeat selected `--lib
--test mutants_3_float_kernel` and completed the float checks before interruption;
it omitted existing batch tests. Completed per-file supplements check SIMD with
`--features simd`, batch with the new integration test, and the listed private
kernel mutations with `--lib batch::kernel::tests`. Separate reruns check both
chunk-division mutations against the final three-lane pattern. The first-line
counts concern the supplied 40 mutations, combining default and SIMD checks,
rather than mutations already caught before this row.

The interrupted repeat selected fewer tests than the full audit and therefore
also reported these previously covered batch mutations; they are not included
in the supplied-40 counts or classified as equivalent. The final batch tests
exercise their public effects using exact results and length errors.

| Location in `src/batch.rs` | Additional selected-suite survivor | Check |
| --- | --- | --- |
| `43:5` | Return `Ok(())` from `check_lengths` | A mismatched input must return `LengthMismatch`. |
| `44:36` | `!=` to `==` | Both equal and unequal input lengths are checked. |
| `91:5` | Return `""` from `batch_kernel` | The default build must name `scalar` exactly. |
| `91:5` | Return `"xyzzy"` from `batch_kernel` | The default build must name `scalar` exactly. |
| `102:5` | Return an empty leaked slice from `part` | Exact results require reading every lane. |
| `102:17` | `*` to `+` | A 65-lane call must preserve each input's position. |
| `102:17` | `*` to `/` | The three-lane cycle distinguishes lane 64 from lane zero. |
| `102:40` | `+` to `-` | Both a full chunk and its final lane must be written correctly. |
| `102:40` | `+` to `*` | Both a full chunk and its final lane must be written correctly. |
| `102:32` | `*` to `/` | The three-lane cycle distinguishes lane 64 from lane zero. |

Completed checks caught all 14 selected private-kernel mutations (13 from the
supplied list), all seven SIMD mutations, and both chunk-offset reruns. No
production defect was found; the remaining listed survivors are the 12
equivalents explained above.

Final combined audit (SIMD enabled, exactly the supplied 40 mutations selected):
**40 tested, 28 caught, 12 missed, no timeouts**; every missed mutation is in the
equivalence table. The existing architecture parity tests were excluded from
this focused audit and passed in the gate's full SIMD test run.

The unchanged gate passes through XLL compilation and lint but cannot run the
XLL Wine harness: `wineserver` needs a directory under read-only `/run/user/1000`.
A writable `XDG_RUNTIME_DIR` does not change that path; later gate steps remain
unverified in this environment, and `GATE GREEN` was not reached.
