# Methods: dispatch

## Method::name

What it calculates: the text name of a `Method` variant, for example `Method::Colebrook` gives `colebrook`.

Steps: one `match` on the variant; each arm returns a fixed string, the Rust function name in lower case with underscores. No range, no error.

## friction_factor

What it calculates: the Darcy friction factor (no unit) for `re` and `ed`, with the default method.

Steps: it calls `friction_factor_with(Method::Clamond, re, ed)`. So: laminar flow below `re = 2040`, else the Clamond solution of the Colebrook equation.

Valid range: `re` finite and `> 0`, `ed` finite and `>= 0`. Errors: `InvalidInput` and `NoValue` as the called function gives.

Source: the switch value 2040 is the constant `LAMINAR_TRANSITION_PIPE` of fluids (read), with the paper Avila et al. (2011) as the fluids reference (not read).

## friction_factor_with

What it calculates: the Darcy friction factor (no unit) with a method that the caller names.

Steps the code does:
1. Check `re` (finite, `> 0`) and `ed` (finite, `>= 0`).
2. If `re < 2040`, return the laminar value `64 / re` (`laminar`), whatever the method is.
3. Else one `match` on the method calls the function of that method: `colebrook`, `clamond`, `blasius`, the explicit correlations and so on, with the same `re` and `ed`.

Errors: `InvalidInput` for the checks of step 1; `NoValue` from the called function.

Source: as `friction_factor`.
