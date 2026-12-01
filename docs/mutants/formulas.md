Previously uncaught: 41; killed by this row: 28; equivalent: 13.

The packet lists 41 individual mutations in 21 grouped entries. The audit uses cargo-mutants 27.1.0 and checks all seven requested source files, with two workers to follow the repository CPU limit. The initial full audit was interrupted to add tests. The final full audit checked 601 mutations: 476 caught, 112 unviable, 13 equivalent survivors, and zero timeouts. A targeted audit of 90 mutations with the original tests reproduces exactly 41 survivors; the final audit catches 28 of those and leaves the 13 equivalents below.

| Location | Mutation | Code fact establishing equivalence |
|---|---|---|
| `src/explicit_1976_1980.rs:56` (`swamee_jain_1976`) | Delete the outer minus | Only the sign of `term` changes, and its only subsequent use is `term * term` before result validation. |
| `src/explicit_1976_1980.rs:117` (`chen_1979`) | Delete the outer minus | Only the sign of `term` changes, and its only subsequent use is `term * term` before result validation. |
| `src/explicit_1976_1980.rs:143` (`round_1980`) | Delete the outer minus | Only the sign of `term` changes, and its only subsequent use is `term * term` before result validation. |
| `src/explicit_1980_1983.rs:33` (`shacham_1980`) | Delete the outer minus | Only the sign of `term` changes, and its only subsequent use is `term * term` before result validation. |
| `src/explicit_1980_1983.rs:63` (`barr_1981`) | Delete the outer minus | Only the sign of `term` changes, and its only subsequent use is `term * term` before result validation. |
| `src/explicit_1980_1983.rs:93` (`zigrang_sylvester_1`) | Delete the outer minus | Only the sign of `term` changes, and its only subsequent use is `term * term` before result validation. |
| `src/explicit_1980_1983.rs:125` (`zigrang_sylvester_2`) | Delete the outer minus | Only the sign of `term` changes, and its only subsequent use is `term * term` before result validation. |
| `src/explicit_1980_1983.rs:153` (`haaland`) | Delete the outer minus | Only the sign of `term` changes, and its only subsequent use is `term * term` before result validation. |
| `src/explicit_1984_2002.rs:122` (`manadilli_1997`) | Delete the outer minus | Only the sign of `inverse_sqrt` changes, and its only subsequent use is `inverse_sqrt * inverse_sqrt` before result validation. |
| `src/explicit_1984_2002.rs:152` (`romeo_2002`) | Delete the outer minus | Only the sign of `inverse_sqrt` changes, and its only subsequent use is `inverse_sqrt * inverse_sqrt` before result validation. |
| `src/explicit_2010_2011.rs:75` (`brkic_2011_1`) | Delete the outer minus | Only the sign of `a` changes, and its only subsequent use is `a * a` before result validation. |
| `src/explicit_2010_2011.rs:106` (`brkic_2011_2`) | Delete the outer minus | Only the sign of `a` changes, and its only subsequent use is `a * a` before result validation. |
| `src/limits.rs:129` (`von_karman`) | Delete the outer minus | Only the sign of `den` changes, and its only subsequent use is `den * den` before result validation. |

IEEE 754 multiplication gives the same squared bits for both signs, including signed zero and infinity. NaN results take the same `NoValue` path; input validation runs before the changed expression. These statements apply to both supported float types.

The new Lambert tests check the defining equation on both sides of the initializer branch, small and very large arguments, subnormal roots, and positive zero after underflow. Selected f32 roots are checked bit for bit against f64 bisection of the defining equation; both bracket ends must round to the same f32. No expected root is copied from the implementation.

Colebrook tests use exact constructed roots and f64 bisection of the original Colebrook equation. Two f32 input pairs distinguish cancellation-switch comparisons and multiplication versus division. The explicit tests use generated fixture oracles at boundary neighbors, and check each stated endpoint and its adjacent representable inputs. Functions without stated bounds use the existing validation envelope.

An existing production defect was observed and left unchanged: at `src/lambert.rs:34`, the quadratic `q` overflows for sufficiently large finite arguments. `w0_exp(1e200_f64)` returns NaN, and `colebrook(1e200_f64, 1e-4)` consequently returns `NoValue` with the no-solution reason, despite `ed < 3.7`. This row changes tests only.
