# Methods: whole task

## pipe_pressure_drop

What it calculates: the velocity `v` (m/s), the Reynolds number `re`, the relative roughness `ed`, the flow regime, the Darcy friction factor `fd`, the pressure drop `dp` (Pa), the head loss `h` (m), the pressure gradient (Pa/m) and the hydraulic pumping power `P` (W) of a full straight round pipe, from the volume flow `q` (m3/s), the density `rho` (kg/m3), the dynamic viscosity `mu` (Pa s), the diameter `d` (m), the absolute roughness `e` (m), the length `l` (m) and the gravity `g` (m/s2). The caller gives `g`; the library has no built-in value.

Equation: `v = q / (pi d^2 / 4)`; `re = rho v d / mu`; `ed = e / d`; `fd = friction_factor(re, ed)`; `dp = darcy_weisbach(fd, l, d, rho, v)`; `h = dp / (rho g)`; gradient `= dp / l`; `P = dp q`. The regime is laminar below `LAMINAR_TRANSITION_PIPE` (2040) and turbulent at or above it.

Valid range: `q`, `rho`, `mu`, `d`, `l`, `g` finite and above 0; `e` finite, at least 0 and less than `d`. The pipe is straight, has no fittings, and the density is constant. Near the transition the real flow can be either regime.

Errors: `InvalidInput` with the name of the first bad input in argument order; `NoValue` when a result is not finite; the errors of `friction_factor` and `darcy_weisbach` pass through.

Uncertain form: `pipe_pressure_drop_u` takes one measured number for each input. Each output is a function of the seven original inputs; the slopes go through the whole chain with the derivative engine of the crate, and the friction factor uses its existing derivative. Within 2 standard deviations of `re = 2040` the seam rule of `friction_factor_u` applies.

Source: no new source. The continuity equation and the definitions are standard relations; the friction factor and the Darcy-Weisbach equation come from the functions of this crate, whose references name fluids (read by the authors) and Crane (not read).
