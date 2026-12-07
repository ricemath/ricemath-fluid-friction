Mutants not caught before this row: 17; killed by this row: 0; listed as equivalent: 17.

## Deleted unary minus (13)

Each of these mutants removes the sign of a multiplier. The signed value is used only as `x * x`, and the
result then goes to `value`. IEEE 754 negation is exact in `f32` and `f64` (the only `Float` types; the
trait is sealed), so `(-x) * (-x)` and `x * x` give identical bits. This is also true for zero, infinity and
NaN, where `value` gives the same result or the same error. No test can tell the two apart.

| Location | Mutation | Reason |
|---|---|---|
| src/explicit_1976_1980.rs:84:28 `swamee_jain_1976` | delete `-` in `T::from_f64(-4.0)` | `term` is used only in `T::from_f64(4.0) / (term * term)`, so the sign cancels. |
| src/explicit_1976_1980.rs:172:28 `chen_1979` | delete `-` in `T::from_f64(-4.0)` | `term` is used only in `T::from_f64(4.0) / (term * term)`, so the sign cancels. |
| src/explicit_1976_1980.rs:212:28 `round_1980` | delete `-` in `T::from_f64(-3.6)` | `term` is used only in `T::from_f64(4.0) / (term * term)`, so the sign cancels. |
| src/explicit_1980_1983.rs:48:16 `shacham_1980` | delete `-` before `T::from_f64(4.0)` | `term` is used only in `T::from_f64(4.0) / (term * term)`, so the sign cancels. |
| src/explicit_1980_1983.rs:93:16 `barr_1981` | delete `-` before `T::from_f64(2.0)` | `term` is used only in `T::ONE / (term * term)`, so the sign cancels. |
| src/explicit_1980_1983.rs:139:16 `zigrang_sylvester_1` | delete `-` before `T::from_f64(4.0)` | `term` is used only in `T::from_f64(4.0) / (term * term)`, so the sign cancels. |
| src/explicit_1980_1983.rs:187:16 `zigrang_sylvester_2` | delete `-` before `T::from_f64(4.0)` | `term` is used only in `T::from_f64(4.0) / (term * term)`, so the sign cancels. |
| src/explicit_1980_1983.rs:230:16 `haaland` | delete `-` before `T::from_f64(3.6)` | `term` is used only in the final quotient by `term * term`, so the sign cancels. |
| src/explicit_1984_2002.rs:194:24 `manadilli_1997` | delete `-` before `T::from_f64(2.0)` | `inverse_sqrt` is used only in `T::ONE / (inverse_sqrt * inverse_sqrt)`, so the sign cancels. |
| src/explicit_1984_2002.rs:242:24 `romeo_2002` | delete `-` before `T::from_f64(2.0)` | `inverse_sqrt` is used only in `T::ONE / (inverse_sqrt * inverse_sqrt)`, so the sign cancels. |
| src/explicit_2010_2011.rs:109:13 `brkic_2011_1` | delete `-` before `T::from_f64(2.0)` | `a` is used only in `T::ONE / (a * a)`, so the sign cancels. |
| src/explicit_2010_2011.rs:156:13 `brkic_2011_2` | delete `-` before `T::from_f64(2.0)` | `a` is used only in `T::ONE / (a * a)`, so the sign cancels. |
| src/limits.rs:201:27 `von_karman` | delete `-` in `T::from_f64(-2.0)` | `den` is used only in `T::ONE / (den * den)`, so the sign cancels. |

## Batch fast paths (4)

The batch kernels in `src/batch/kernel.rs` are a fast path. They copy the operation order of the scalar
code. When a mutant removes the fast path, each lane falls back to the scalar function. That function
gives the same bits and the same error, so only the speed changes.

| Location | Mutation | Reason |
|---|---|---|
| src/batch.rs:123:17 `friction_driver` | delete match arm `(Some(&kernel::OK), Some(&x))` | The kernel writes `OK` only for `64 / re` or `0.3164 / re.sqrt().sqrt()` with finite positive inputs. `friction_factor_with` (through `laminar` and `blasius`) computes the same expression and `value` accepts it, so the fallback `_` arm gives the same `Ok` bits. |
| src/batch.rs:170:9 `friction_factor_with_batch` | delete match arm `Method::Laminar` | With `MODE_OTHER`, the kernel gives `SCALAR` for `re >= 2040`, so the lane goes to `friction_factor_with(Method::Laminar, ..)`, which calls `laminar` (`64 / re`), the same value as `MODE_LAMINAR`. |
| src/batch.rs:171:9 `friction_factor_with_batch` | delete match arm `Method::Blasius` | With `MODE_OTHER`, the kernel gives `SCALAR` for `re >= 2040`, so the lane goes to `friction_factor_with(Method::Blasius, ..)`, which calls `blasius` (`0.3164 / re.sqrt().sqrt()`), the same expression as `MODE_BLASIUS`. |
| src/batch.rs:265:17 `darcy_weisbach_batch` | delete match arm `(Some(&kernel::OK), Some(&x))` | The kernel computes `fd * l / d * rho * v * v / 2` only after the checks that `darcy_weisbach` (src/pressure.rs:44) also makes, and in the same order, so the fallback gives the same bits. |

Note: these four are equivalent only in the default build. In the `simd` feature build, `src/simd/`
supplies the lanes. Its module doc says that the architecture paths share the safe lane implementation
and its scalar operation order, so the same reasons apply there.
