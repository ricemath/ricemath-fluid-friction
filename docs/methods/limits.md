# Methods: limit and reference formulas

Each function checks its input, evaluates the expression below in the working float type and returns it through the value check.

## clamond

What it calculates: the Darcy friction factor `fd` (no unit) from `re` and `ed` (no unit), a non-iterative approximation of the Colebrook equation.

Equation: Steps of the code, with `x1 = 0.1239681863354175 * ed * re`, `x2 = ln(re) - 0.7793974884556819`: `f = x2 - 0.2`; `s = x1 + f`; `z = 1 + s`; `e = (ln(s) - 0.2) / z`; `f = f - (z + e/2) * e * s / (z + e * (1 + e/3))`; then `s = x1 + f`, `z = 1 + s`, `e = (ln(s) + f - x2) / z`, `b = z + e * (1 + e/3)`, `k = b / (b * f - (z + e/2) * e * s)`; `fd = 1.3254745276195996 * k^2`. The constants are written in the code as given.

Valid range: the fluids docstring states no range; the formula approximates the Colebrook equation for turbulent flow.

Errors: `InvalidInput` when `re` is not finite or `re <= 0` (name `re`), or `ed` is not finite or `ed < 0` (name `ed`); `NoValue` when the result is not positive and finite. The stated range is not enforced.

The code has no branch and no loop. The constants were not derived here.

Source: the formula is published in the work named in `docs/bibliography/functions.toml`; the locator is missing because nobody here read that work. The function is complete in the register because the fluids code was read.

## blasius

What it calculates: the Darcy friction factor `fd` (no unit) of smooth-pipe flow from `re` (no unit).

Equation: `fd = 0.3164 / re^0.25`; the code takes the fourth root as two square roots.

Valid range: stated `3000 < re < 200000`; not enforced.

Errors: `InvalidInput` when `re` is not finite or `re <= 0` (name `re`); `NoValue` when the result is not positive and finite.

Source: the formula is published in the work named in `docs/bibliography/functions.toml`; the locator is missing because nobody here read that work. The function is complete in the register because the fluids code was read.

## prandtl_von_karman_nikuradse

What it calculates: the Darcy friction factor `fd` (no unit) of smooth-pipe flow from `re` (no unit), the solution of the implicit smooth-pipe equation `1 / sqrt(fd) = 2 * log10(re * sqrt(fd) / 2.51)` (the constant is `2.51`, with the factor `2 * log10` written exactly, not as 0.8).

Equation: `c = ln(10) / 2`; `w = W0(exp(ln(re) + ln(c / 2.51)))`, the crate's `w0_exp`, which gives the `w > 0` with `w + ln(w) = ln(re) + ln(c / 2.51)`; `fd = c^2 / w^2`.

Valid range: no range is stated; very large or small `re` can make `w` not finite, then the result is `NoValue`.

Errors: `InvalidInput` when `re` is not finite or `re <= 0` (name `re`); `NoValue` when the result is not positive and finite.

The step from the implicit equation to the Lambert W form is the code's; the function body does not iterate itself, `w0_exp` does.

Source: the formula is published in the work named in `docs/bibliography/functions.toml`; the locator is missing because nobody here read that work. The function is complete in the register because the fluids code was read.

## von_karman

What it calculates: the Darcy friction factor `fd` (no unit) of a fully rough pipe (`re` infinite) from the relative roughness `ed` (no unit).

Equation: `fd = 1 / (-2 * log10(ed / 3.7))^2`.

Valid range: the fluids docstring says this limit does not occur for a finite Reynolds number; it is used as a limiting value for very rough pipes.

Errors: `InvalidInput` when `ed` is not finite or `ed < 0` (name `ed`); `NoValue` when the result is not positive and finite (for example `ed = 0`, and `ed = 3.7`).

Source: the formula is published in the work named in `docs/bibliography/functions.toml`; the locator is missing because nobody here read that work. The function is complete in the register because the fluids code was read.
