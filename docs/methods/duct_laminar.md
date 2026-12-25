# Methods: laminar ducts

Common start: fully developed, incompressible, Newtonian laminar flow in a straight duct. Let `G = -dp/dz > 0`. With no slip at the walls the velocity `u` solves `-laplacian(u) = G / mu`. With mean speed `U`, `Re = rho U Dh / mu` and `G = fd rho U^2 / (2 Dh)`, we get `fd Re = 2 G Dh^2 / (mu U)`. The functions return `fd Re` (no unit).

## rectangular_laminar_product

What it calculates: `fd Re` for a rectangle; input `aspect_ratio = h / w` with `h <= w`, in `[0, 1]`.

Derivation: expand the constant forcing in odd sine modes across `h`. Solving each mode with zero wall speed gives `u = 4 G h^2/(mu pi^3) sum_odd sin(n pi y/h)/n^3 [1 - cosh(n pi (x - w/2)/h) / cosh(n pi w/(2h))]`. Integrate over both coordinates, with `sum_odd n^-4 = pi^4/96`: `U = G h^2/(12 mu) [1 - 192 a/pi^5 sum_odd tanh(n pi/(2a))/n^5]`, `a = h/w`. Area and perimeter give `Dh = 4wh / (2(w+h))`. So `fd Re = 96 / ((1+a)^2 [1 - 192 a/pi^5 S])`, `S = sum_odd tanh(n pi/(2a))/n^5`.

Steps the code does:
1. Check the ratio is finite and in `[0, 1]`. If `a = 0`, return 96 (parallel plates).
2. For the first 128 odd `n`, add `(1 - e)/((1 + e) n^5)` with `e = exp(-n pi / a)` (this is `tanh`), by compensated (Kahan) summation, in f64.
3. The tail: the later `tanh` factors differ from 1 by less than `2 exp(-257 pi)`; the sum of `n^-5` over the rest is taken by midpoint Euler-Maclaurin with `x = 256`: `1/(8 x^4) - 5/(12 x^6)`; the omitted term is below `2e-19`.
4. Compute the bracket and return `96 / ((1+a)^2 bracket)` through the value check.

Errors: `InvalidInput` for a non-finite ratio or one outside `[0, 1]`. The coefficients are derived, not fitted.

## annular_laminar_product

What it calculates: `fd Re` for a concentric annulus; input `radius_ratio = k = Ri / Ro` in `[0, 1)`, with `Dh = 2 (Ro - Ri)`.

Derivation: integrate `(r u')' = -G r / mu` twice with zero speed at `Ri` and `Ro`: `u(r) = G/(4 mu) [Ro^2 - r^2 - (Ro^2 - Ri^2) ln(Ro/r)/ln(Ro/Ri)]`. The area mean is `G Ro^2/(8 mu) [1 + k^2 - (1 - k^2)/ln(1/k)]`. With `Dh = 2 (Ro - Ri)` the product is `64 (1-k)^2` divided by that bracket. At `k = 0` it is 64 (round pipe).

Steps the code does:
1. Check the ratio is finite and in `[0, 1)`. If `k = 0`, return 64.
2. Put `q = (1 - k)/(1 + k)`. If `q <= 1/2`, sum 40 terms: `A = sum q^(2j)/(2j+1)` (this is `atanh(q)/q`) and `B = sum q^(2j) [1/(2j+1) + 1/(2j+3)]`; the result is `128 A / B`. The remainder is below `2e-24` (geometric). This avoids cancellation near `k = 1`, where the result tends to 96.
3. Else (`q > 1/2`) use the closed form `64 (1-k)^2 / (1 + k^2 + (1 - k^2)/ln(k))`.
4. Return through the value check, in f64 for both float types.

Errors: `InvalidInput` for a non-finite ratio or one outside `[0, 1)`.

## rectangular_hydraulic_diameter

What it calculates: `Dh = 4 A / P` for a rectangle with sides `width` and `height` (same length unit).

Derivation: area `A = w h`, wetted perimeter `P = 2 (w + h)`, so `Dh = 4 w h / (2 (w + h)) = 2 w h / (w + h)`. With `small <= large`: `Dh = small * 2 / (1 + small/large)`, which is the same value and is the form the code uses.

Steps: check both sides finite and positive; sort them; evaluate; return through the value check.

Errors: `InvalidInput` for a non-finite or non-positive side; `NoValue` if the result is not positive and finite.

## annular_hydraulic_diameter

What it calculates: `Dh` of a concentric annulus from `inner_radius` and `outer_radius` (same length unit).

Derivation: area `A = pi (Ro^2 - Ri^2)`, wetted perimeter `P = 2 pi (Ro + Ri)`, so `Dh = 4 A / P = 2 (Ro - Ri)`.

Steps: check `inner_radius >= 0` and finite, `outer_radius > 0` and finite; if `inner_radius >= outer_radius` return `InvalidInput` (name `inner_radius`); return `2 (Ro - Ri)` through the value check.

Errors: `InvalidInput` as stated; `NoValue` if the result is not positive and finite.
