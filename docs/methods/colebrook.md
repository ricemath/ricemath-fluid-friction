# Methods: Colebrook

## colebrook

What it calculates: the Darcy friction factor `fd` (no unit) that solves the Colebrook equation exactly, from `re` (Reynolds number) and `ed` (roughness / diameter).

Equation: `1/sqrt(fd) = -2 log10(ed/3.7 + 2.51 / (re sqrt(fd)))`. Put `c = ln(10)/2`, `x = c re / 2.51`, `a = ln(10) ed re / 18.574`. The solution is `fd = c^2 / (a - W)^2`, where `W` is the principal Lambert W of `x exp(a)`.

Steps the code does:
1. Check `re` and `ed`.
2. `ln_x = ln(re) + ln(c / 2.51)`; `a = (ln(10) / 18.574) * ed * re`. If `a` is not finite, return `NoValue` (`ed * re` overflows).
3. If `ed > 3.3`: let `s = (ed - 3.7) / 3.7`. If `s >= 0` return `NoValue` (no solution for `ed >= 3.7`). Else solve `x (d - s) + ln(1 + d) = 0` by Newton steps from `d = x s / (x + 1)`, at most 12 steps; stop when the step is at most `eps * |d|`, or when the next `d` is NaN or `<= -1`. Then `a - W = ln(1 + d)`; if that is negative and finite, return `c^2 / (ln(1+d))^2`. Otherwise go on to step 4.
4. `W = w0_exp(ln_x + a)` (the Lambert W from its logarithm, so it does not overflow). If `a < W / 2`, `a - W` is computed directly; else as `ln(W) - ln(x)` (the same value, because `W + ln(W) = ln x + a`), which avoids the cancellation.
5. If `a - W` is not negative, return `NoValue`. Else return `c^2 / (a - W)^2` through the value check.

Valid range: every `re > 0` and `0 <= ed < 3.7`. The equation is a turbulent-flow law: use it above about `re = 4000`.

Errors: `InvalidInput` for `re` not finite or `<= 0`, `ed` not finite or `< 0`. `NoValue` for `ed >= 3.7`, for overflow of `ed * re`, and when the result is not positive and finite.

Source: the equation is published in Colebrook (1939) (taken from fluids, locator missing). The closed form is the one of fluids, rearranged (fluids was read). The Lambert W iteration and start value are written from the formula as commonly given; the two papers behind them were not read.
