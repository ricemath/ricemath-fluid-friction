Mutants not caught before this row: 3; killed by this row: 0; listed as equivalent: 3.

Each mutant deletes a unary minus. In every case the signed value is used only as `x * x` and then
passed to `value`, and IEEE-754 negation is exact, so `(-x) * (-x)` and `x * x` give identical bits
(also for zero, infinity and NaN, where `value` rejects the result the same way). No test can tell the
two apart, so this row adds no test. Line numbers are the current lines; the `limits.rs` line moved
from 195 (task text) to 201.

| Location | Mutation | Reason |
|---|---|---|
| src/explicit_2010_2011.rs:109:13 `brkic_2011_1` | delete `-` before `T::from_f64(2.0)` | `a` is used only in `T::ONE / (a * a)`, so the sign cancels. |
| src/explicit_2010_2011.rs:156:13 `brkic_2011_2` | delete `-` before `T::from_f64(2.0)` | `a` is used only in `T::ONE / (a * a)`, so the sign cancels. |
| src/limits.rs:201:27 `von_karman` | delete `-` in `T::from_f64(-2.0)` | `den` is used only in `T::ONE / (den * den)`, so the sign cancels. |
