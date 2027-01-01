# Exact numbers in Rust arithmetic

An exact number contains no measurement: an integer, a fraction of integers in a
formula, a number defined by a standard, or a mathematical constant such as pi or
ln 10. Round it to the float type only once. This rule applies to new numbers;
this change does not correct existing library numbers or alter their result bits.

a. Write a fraction as two integers and one division in the float type:
   `1.0 / 3.0`, never `0.3333333333333333`.
b. Combine exact factors before rounding: `(2/3) * (9/4)` becomes `3/2`.
c. Use the fewest roundings. For `1/q`, divide by the integer (`x / 3.0`);
   otherwise multiply by one constant.
d. Use a product or `powi` for an integer exponent, `sqrt` for `1/2`, and `cbrt`
   for `1/3`. For another fixed `p/q`, use `pow` with one constant.
e. Take a mathematical constant from `core::f64::consts` or `core::f32::consts`,
   or write one constant with 17 significant digits and its exact formula in a
   comment. A number defined by a standard retains all its digits.
f. Write a power of ten as `1eN` with nonnegative `N`. For a negative power,
   divide instead: `x / 1e7`.
g. A measured, fitted, or chosen number is not exact. Write it as its source
   prints it and mark it `cited` with the citation of its documentation.

## Checker and marks

Run `python3 -I tools/check_exact_numbers.py --self-test` for the in-memory tests
and `python3 -I tools/check_exact_numbers.py` for the scope check. The gate runs
both commands through `tools/gate.d/15-exact-numbers.sh`.

The checker reads paths relative to the repository root from
`tools/exact_scope.txt`. Empty lines are ignored; a missing file is an error.
It examines Rust code before a line containing `#[cfg(test)]`, ignoring comments
(including nested block comments), strings, raw strings, and character literals.
Lifetimes remain code. Integer tokens, integer suffixes, hexadecimal, octal and
binary literals, tuple indices, ranges, and integer method calls are excluded.
Decimal literals include decimal points, exponents, and float suffixes.
Underscores and float suffixes do not affect their exact rational value.

A decimal passes if its reduced denominator is a power of two, including one.
Otherwise it needs one of these marks, starting the text of a `//` comment:

- `// cited: <source>` exempts decimal literals on that line for rule g.
- `// cited-begin: <source>` through `// cited-end` exempts a block for rule g.
- `// exact-ok: <reason>` exempts that line only for an algorithm tolerance or
  limit, never a formula number.
- `// exact-ok-begin: <reason>` through `// exact-ok-end` exempts only a table
  of mathematical constants under rule e. The reason gives the exact formula
  or generator.

Each opening or single-line mark requires nonempty text after its colon, even
on a line with no literal. A comment such as `// note: cited: x` is not a mark.
The checker verifies mark syntax; reviewers must verify the cited source and
whether the exemption fits its permitted purpose. It checks decimal values,
not algebraic factor reduction or the choice of exponent operation. Those
parts of the rule also require review.

An unmarked refused literal exits with status 1 and a diagnostic of this form:
`src/example.rs:12: literal 0.3333333333333333 is not exact; use a fraction or mark`.
Success prints `check_exact_numbers: ok`.

## Initial scope and deferred files

The scope contains **14 hand-written Rust source files** selected from the
tracked `src/**/*.rs` files. Generated folders and files whose first comment
says a tool writes them are excluded. All 24 tracked Rust source files outside
generated folders were examined; the other 10 contain **219 refused literals**.
They remain unchanged and outside this initial scope:

| Source file | Refused literals |
| --- | ---: |
| `src/batch/kernel.rs` | 1 |
| `src/colebrook.rs` | 11 |
| `src/explicit_1947_1973.rs` | 22 |
| `src/explicit_1976_1980.rs` | 34 |
| `src/explicit_1980_1983.rs` | 28 |
| `src/explicit_1984_2002.rs` | 45 |
| `src/explicit_2006_2009.rs` | 32 |
| `src/explicit_2010_2011.rs` | 34 |
| `src/limits.rs` | 10 |
| `src/uncertain.rs` | 2 |

A task that adds a source file with new functions adds its path to the scope.
Correcting the deferred numbers requires a later task with source review;
the gate does not silently exempt or rewrite them.
