# Methods: laminar flow

`laminar` is one division, no branch, no iteration.

## laminar

What it calculates: the Darcy friction factor `fd` (no unit) of fully developed laminar flow in a round pipe from the Reynolds number `re` (no unit).

Equation: `fd = 64 / re`.

Valid range: the fluids docstring states `re < 2040` for round pipes. The code does not enforce it; the switch at 2040 is in `friction_factor`.

Errors: `InvalidInput` when `re` is not finite or `re <= 0` (name `re`); `NoValue` when the result is not positive and finite.

Source: the formula is published in the work named in `docs/bibliography/functions.toml`; the locator is missing because nobody here read that work. The function is complete in the register because the fluids code was read.
