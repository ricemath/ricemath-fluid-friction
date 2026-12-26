# Methods: pressure drop

Both functions check each input, then calculate in the working float type.

## darcy_weisbach

What it calculates: the pressure drop `dp` (Pa) of a pipe from the Darcy friction factor `fd` (no unit), the length `l` (m), the diameter `d` (m), the density `rho` (kg/m^3) and the velocity `v` (m/s).

Equation: `dp = fd * l / d * rho * v^2 / 2`.

Valid range: no range; each input must be finite.

Errors: `InvalidInput` when `fd`, `l`, `d` or `rho` is not finite or `<= 0`, or `v` is not finite or `< 0` (the name of the input); `NoValue` when the result is not positive and finite (so `v = 0` gives `NoValue`).

Source: the formula is the Darcy-Weisbach equation as the fluids function gives it; the Crane work named in the register was not read here. The function is complete in the register because the fluids code was read.

## one_phase_dp

What it calculates: the pressure drop `dp` (Pa) of single-phase flow in a round pipe from the mass flow `m` (kg/s), the density `rho` (kg/m^3), the viscosity `mu` (Pa s), the diameter `d` (m), the roughness `roughness` (m) and the length `l` (m).

Equation: `v = m / (pi/4 * d^2 * rho)`; `re = rho * v * d / mu`; `fd = friction_factor(re, roughness / d)` (the default method of the crate: laminar below `re` 2040, else the turbulent method); `dp = darcy_weisbach(fd, l, d, rho, v)`.

Valid range: as `friction_factor` and `darcy_weisbach`.

Errors: `InvalidInput` when `m`, `rho`, `mu`, `d` or `l` is not finite or `<= 0`, or `roughness` is not finite or `< 0` (the name of the input); the errors of `friction_factor` and `darcy_weisbach` pass through.

Source: the formula is the Darcy-Weisbach equation as the fluids function gives it; the Crane work named in the register was not read here. The function is complete in the register because the fluids code was read.
