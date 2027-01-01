# ricemath-fluid-friction

**Languages:** [Rust](https://github.com/ricemath/ricemath-fluid-friction/blob/main/README.md) | [Go](https://github.com/ricemath/ricemath-fluid-friction/blob/main/go/README.md) | [Python](https://github.com/ricemath/ricemath-fluid-friction/blob/main/python/README.md) | [JavaScript and TypeScript](https://github.com/ricemath/ricemath-fluid-friction/blob/main/wasm/js/README.md) | [C](https://github.com/ricemath/ricemath-fluid-friction/blob/main/docs/c-api.md) | [R](https://github.com/ricemath/ricemath-fluid-friction/blob/main/r/README.md) | [Perl](https://github.com/ricemath/ricemath-fluid-friction/blob/main/docs/perl.md) | [Java](https://github.com/ricemath/ricemath-fluid-friction/blob/main/java/README.md) | [Ada](https://github.com/ricemath/ricemath-fluid-friction/blob/main/docs/ada.md) | [Kotlin](https://github.com/ricemath/ricemath-fluid-friction/blob/main/kotlin/README.md) | [Fortran](https://github.com/ricemath/ricemath-fluid-friction/blob/main/fortran/README.md) | [MATLAB and Octave](https://github.com/ricemath/ricemath-fluid-friction/blob/main/docs/matlab.md) | [C# and .NET](https://github.com/ricemath/ricemath-fluid-friction/blob/main/csharp/README.md) | [Excel](https://github.com/ricemath/ricemath-fluid-friction/blob/main/docs/excel.md) | [PHP](https://github.com/ricemath/ricemath-fluid-friction/blob/main/php/README.md) | [Swift](https://github.com/ricemath/ricemath-fluid-friction/blob/main/swift/README.md) | [Visual Basic](https://github.com/ricemath/ricemath-fluid-friction/blob/main/vb/README.md) | [COBOL](https://github.com/ricemath/ricemath-fluid-friction/blob/main/cobol/README.md)

Each plain `name` form takes `f64`; `name_f32` takes `f32` and rounds each input one time; `name_u` takes measured numbers; and `name_ratio` takes integers and exact ratios. A ratio result is exact when the formula and inputs allow it. A 64-bit integer that `f64` cannot hold is an error. The complete list is in `docs/number-forms.tsv`. For example, `laminar(128.0_f64)` gives `0.5`, `laminar_f32(128.0_f32)` gives `0.5_f32`, `laminar_u(Measured::new(128.0, 0.0)?)` gives a measured `0.5`, and `laminar_ratio(128_i64)` gives exactly `1/2`.

## In plain words

Each function below has a line **Uncertain form:** on its uncertain call, the limits that give a warning, and the corners and jumps. A function that is not in scope takes plain numbers only. See the [guide to numbers with an uncertainty](https://github.com/ricemath/ricemath-fluid-friction/blob/main/docs/guide/numbers-with-an-uncertainty.md). The measured number type is shared by the ricemath libraries (`ricemath-core`), so one value can go into any of them.

This library tells you how strongly a pipe wall slows the water, oil or air that flows in it. It gives you one number, the [Darcy friction factor](https://en.wikipedia.org/wiki/Darcy_friction_factor_formulae), and it turns that number into the [pressure drop](https://en.wikipedia.org/wiki/Pressure_drop): the pressure that the fluid loses along the pipe.

![A side view of a round pipe. Fluid flows from left to right. Pressure p1 at the inlet is higher than pressure p2 at the outlet. The drawing marks the diameter d, the length l, the mean speed v and the bumps on the wall that make the roughness.](../images/pipe-pressure-drop.svg)

**What you can do with it:**

- Get the friction factor for slow, smooth flow: [laminar](#laminar).
- Get the exact friction factor for fast, swirling flow in a rough pipe: [colebrook](#colebrook), or the faster [clamond](#clamond).
- Let the library choose for you: [friction_factor](#friction_factor) uses the slow-flow formula below Reynolds number 2040 and [clamond](#clamond) above.
- Compare 34 published formulas, or repeat a published result: [friction_factor_with](#friction_factor_with), with [name](#name) for the label of each method.
- Find the pressure drop when you know the friction factor and the speed: [darcy_weisbach](#darcy_weisbach).
- Find the pressure drop from the flow and the fluid in one call: [one_phase_dp](#one_phase_dp).
- Rust and JavaScript: find the friction in slow flow through a rectangular duct or a ring-shaped gap: [rectangular_laminar_product](#rectangular_laminar_product) and [annular_laminar_product](#annular_laminar_product).

**Who uses it:**

- A process engineer who sizes a pump and needs the pressure that the pump must overcome in a pipe.
- A water-supply or building-services designer who picks a pipe diameter so that the water arrives with enough pressure.
- A student or teacher who checks homework, or who compares a simple formula with the exact Colebrook solution.
- A researcher who repeats a published friction-factor study with one of the 34 formulas.
- A software developer who wants one tested pipe-flow calculation in a program, a web page or a spreadsheet (see the list of languages above).

**Main topics:**

- [Darcy friction factor](https://en.wikipedia.org/wiki/Darcy_friction_factor_formulae): one number with no unit that says how strongly the wall rubs the fluid.
- [Reynolds number](https://en.wikipedia.org/wiki/Reynolds_number) and the two kinds of flow, [laminar](https://en.wikipedia.org/wiki/Laminar_flow) (smooth layers) and [turbulent](https://en.wikipedia.org/wiki/Turbulence) (swirling): the Reynolds number tells you which kind you have.
- [Colebrook equation](https://en.wikipedia.org/wiki/Colebrook%E2%80%93White_equation) and the [Lambert W function](https://en.wikipedia.org/wiki/Lambert_W_function): the standard equation for fast flow, and the special function that this library uses to solve it exactly.
- [Explicit formulas](https://en.wikipedia.org/wiki/Explicit_and_implicit_methods) for the friction factor: 28 formulas from 1947 to 2011 that estimate the Colebrook answer in one step.
- [Darcy-Weisbach equation](https://en.wikipedia.org/wiki/Darcy%E2%80%93Weisbach_equation): the rule that turns the friction factor into a pressure drop.
- [Hydraulic diameter](https://en.wikipedia.org/wiki/Hydraulic_diameter): the trick that lets a duct that is not round be treated like a round pipe.

**A worked example.** A fluid with density 1000 kg/m3 and <abbr title="how much the fluid resists flowing, in pascal seconds (Pa s)">dynamic viscosity</abbr> 0.00001 Pa s flows at 10 kg every second through a smooth pipe. The pipe is 0.1 m wide and 1 m long. The speed is about 1.27 m/s and the Reynolds number is about 12.7 million. The friction factor is about 0.0078, so the fluid loses 63.43 <abbr title="pascal, the SI unit of pressure: one newton on one square metre">Pa</abbr>:

```rust
one_phase_dp(10.0_f64, 1000.0, 1e-5, 0.1, 0.0, 1.0)  // 63.43447321097365 Pa
```

The roughness is 0 here, so the wall is smooth. The function [one_phase_dp](#one_phase_dp) does the steps for you.

## Words to know

- **[Fluid](https://en.wikipedia.org/wiki/Fluid)**: A liquid or a gas that flows.
- **[Friction factor (Darcy)](https://en.wikipedia.org/wiki/Darcy_friction_factor_formulae)**: A number with no unit that says how strongly the pipe wall slows the fluid. A bigger number means more rubbing. The Darcy factor is 4 times the [Fanning friction factor](https://en.wikipedia.org/wiki/Fanning_friction_factor), which some books use.
- **[Reynolds number](https://en.wikipedia.org/wiki/Reynolds_number)**: A number with no unit that says how the fluid moves. A small number means slow, smooth layers. A big number means mixed, swirling flow.
- **[Laminar flow](https://en.wikipedia.org/wiki/Laminar_flow)**: Smooth flow in straight layers. It happens at a small Reynolds number, below 2040 in a round pipe.
- **[Turbulent flow](https://en.wikipedia.org/wiki/Turbulence)**: Swirling, mixed flow. It happens at a big Reynolds number.
- **[Roughness](https://en.wikipedia.org/wiki/Surface_roughness)**: The height of the small bumps on the inside wall of the pipe, in metres.
- **<abbr title="the roughness divided by the pipe diameter; it has no unit">Relative roughness</abbr>**: The roughness divided by the pipe diameter. It has no unit. The functions call it `ed`.
- **Diameter**: The width of the inside of the pipe, in metres.
- **[Hydraulic diameter](https://en.wikipedia.org/wiki/Hydraulic_diameter)**: The diameter of a round pipe that rubs the fluid like a duct that is not round. It is 4 times the cross-section area divided by the [wetted perimeter](https://en.wikipedia.org/wiki/Wetted_perimeter).
- **[Pressure drop](https://en.wikipedia.org/wiki/Pressure_drop)**: The pressure that the fluid loses as it flows along the pipe, in pascals ([Pa](https://en.wikipedia.org/wiki/Pascal_%28unit%29)).
- **[Density](https://en.wikipedia.org/wiki/Density)**: The mass of the fluid in one cubic metre, in kg/m3.
- **[Dynamic viscosity](https://en.wikipedia.org/wiki/Viscosity)**: How much the fluid resists flowing, in Pa s. Honey has a high value. Water has a low value.
- **[Mass flow](https://en.wikipedia.org/wiki/Mass_flow_rate)**: The mass of fluid that passes a point each second, in kg/s.
- **<abbr title="a formula that was fitted to measured data or built to match a more exact equation; it gives a good estimate, not the exact value">Correlation</abbr>**: A formula that was fitted to measured data. It gives a good estimate, but not the exact value.
- **[Colebrook equation](https://en.wikipedia.org/wiki/Colebrook%E2%80%93White_equation)**: The standard equation for the friction factor in turbulent flow. It has no simple closed form, so some functions solve it and others estimate it.
- **[Lambert W function](https://en.wikipedia.org/wiki/Lambert_W_function)**: A special function that solves equations of the form x e^x = y. The function [colebrook](#colebrook) uses it to solve the Colebrook equation exactly.
- **[Explicit formula](https://en.wikipedia.org/wiki/Explicit_and_implicit_methods)**: A formula that gives the answer in one step. The Colebrook equation is the opposite: it is implicit, because the unknown stands on both sides.
- **[Aspect ratio](https://en.wikipedia.org/wiki/Aspect_ratio)**: For a rectangle, the smaller side divided by the larger side.
- **[Annulus](https://en.wikipedia.org/wiki/Annulus_%28mathematics%29)**: The ring-shaped gap between two round walls with the same centre.
- **Method**: One way to find the friction factor. This library has 34 methods.

![A graph on logarithmic axes. The friction factor falls along a straight line, 64 divided by the Reynolds number, for slow laminar flow up to Reynolds number 2040. For fast turbulent flow, two curves from the Colebrook equation start at Reynolds number 4000. The curve for a smooth pipe keeps falling. The curve for a rough pipe levels off at a value that depends only on the roughness.](../images/friction-factor-curves.svg)

## How the parts fit together

![A map of calls. The Reynolds number and the relative roughness go to friction_factor, to friction_factor_with, or to a method by its own name. Each of them gives the friction factor, which goes to darcy_weisbach together with length, diameter, density and speed. one_phase_dp does the whole chain from mass flow and fluid properties.](../images/how-parts-fit.svg)

- **Slow flow:** [laminar](#laminar) gives the friction factor as 64 divided by the Reynolds number. Every method of [friction_factor_with](#friction_factor_with) uses it below Reynolds number 2040.
- **Exact fast flow:** [colebrook](#colebrook) solves the Colebrook equation exactly. [clamond](#clamond) solves it with a few fast steps. For smooth or very rough pipes there are the limit laws [blasius](#blasius), [prandtl_von_karman_nikuradse](#prandtl_von_karman_nikuradse) and [von_karman](#von_karman).
- **Explicit formulas:** 28 published formulas, from [moody](#moody) (1947) to [fang_2011](#fang_2011). Each gives the friction factor in one step. They are grouped by year below. Use them to repeat published work or to compare. For the best accuracy, use [serghides_1](#serghides_1) or [buzzelli_2008](#buzzelli_2008).
- **Choosing a method:** [friction_factor](#friction_factor) picks laminar or [clamond](#clamond) for you. [friction_factor_with](#friction_factor_with) lets you pick any of the 34 methods. [name](#name) gives the text label of a method.
- **Pressure drop:** [darcy_weisbach](#darcy_weisbach) turns a friction factor and a speed into a pressure drop. [one_phase_dp](#one_phase_dp) does the whole chain from the mass flow and the fluid.
- **Usual order of calls:** work out the Reynolds number and the relative roughness, call [friction_factor](#friction_factor), then call [darcy_weisbach](#darcy_weisbach). Or call [one_phase_dp](#one_phase_dp) once.
- **Use instead of:** use [friction_factor](#friction_factor) instead of [colebrook](#colebrook) when the flow may be slow. Use [friction_factor_with](#friction_factor_with) instead of a single formula when you want to compare.
- **Ducts that are not round (Rust, Go, Ada and JavaScript):** [rectangular_hydraulic_diameter](#rectangular_hydraulic_diameter) and [annular_hydraulic_diameter](#annular_hydraulic_diameter) give the diameter for the Reynolds number. [rectangular_laminar_product](#rectangular_laminar_product) and [annular_laminar_product](#annular_laminar_product) give the friction factor times the Reynolds number in slow flow.

## Laminar ducts (Rust, Go, Ada)

Import these functions from `ricemath_fluid_friction::duct_laminar`.

Rust, Go, Ada and JavaScript have these functions: rectangular_laminar_product, annular_laminar_product, rectangular_hydraulic_diameter, annular_hydraulic_diameter. JavaScript has the forms with an uncertainty for the two laminar products: `ff.f64.rectangular_laminar_product({ value: 0.5, stdDev: 0.01 })` and `ff.f64.annular_laminar_product({ value: 0.5, stdDev: 0.01 })`, which return `value`, `stdDev`, `gradient` and `warnings`. In Go use `RectangularLaminarProduct` and the like; in Ada use `Generic_Duct_Laminar`. Ada also has the forms with an uncertainty for the two laminar products: `Flow.Rectangular_Laminar_Product ((Value => 0.5, Std_Dev => 0.01))` and `Flow.Annular_Laminar_Product ((Value => 0.5, Std_Dev => 0.01))`, with the plain call `Duct.Annular_Laminar_Product (0.5)` for comparison (`Flow` is an instance of `Generic_Uncertain_Flow`).

![The cross-section of a rectangular duct with width w and height h, and the cross-section of the ring-shaped gap between two round walls with inner radius ri and outer radius ro.](../images/duct-shapes.svg)

### rectangular_laminar_product

**In plain words:** Gives the Darcy friction factor times Reynolds number for smooth layers of flow in a rectangular duct.

**More detail:** In slow, smooth flow, the friction factor times the Reynolds number depends only on the shape of the duct. For a rectangle, the shape is set by the [aspect ratio](https://en.wikipedia.org/wiki/Aspect_ratio): height divided by width. The value comes from the equations of fully developed [laminar flow](https://en.wikipedia.org/wiki/Laminar_flow) of a [Newtonian fluid](https://en.wikipedia.org/wiki/Newtonian_fluid) with zero speed at the walls. The library adds up a series of terms to get the number. An aspect ratio of 0 gives the limit of two parallel plates, 96. The Reynolds number in this product uses the [hydraulic diameter](https://en.wikipedia.org/wiki/Hydraulic_diameter) of the duct.

**How it fits:** Get that diameter with [rectangular_hydraulic_diameter](#rectangular_hydraulic_diameter). For a round pipe, use [laminar](#laminar) instead.

Rust: `rectangular_laminar_product(0.5_f64)?`. Divide the result by Reynolds number to get the Darcy factor. Both numbers have no unit. The aspect ratio is the smaller side divided by the larger side, from 0 to 1. Zero gives the limit for parallel plates. Use fully developed laminar flow and Reynolds number based on hydraulic diameter. A nonfinite or out-of-range ratio returns `InvalidInput`.

**Uncertain form:** `rectangular_laminar_product_u` takes a value and a std_dev for each input, in the order of the plain call. The near_limit warning shows when an input is within 2 std_dev of its limit (finite aspect_ratio in [0,1]). Corners and jumps (R1 aspect_ratio=0 endpoint): near one the larger +/- is given with the near_limit warning, and at a jump that output is unavailable, with the reason.

**Sources:** derived in this library. How it works: [docs/methods/duct_laminar.md#rectangular_laminar_product](../methods/duct_laminar.md#rectangular_laminar_product)

### annular_laminar_product

**In plain words:** Gives the Darcy friction factor times Reynolds number for smooth layers of flow between concentric round walls.

**More detail:** In slow, smooth flow, the friction factor times the Reynolds number depends only on the shape of the flow space. Here the space is the ring between two round walls with the same centre, an [annulus](https://en.wikipedia.org/wiki/Annulus_%28mathematics%29). The shape is set by the radius ratio: inner radius divided by outer radius. A ratio of 0 gives a round pipe and the value 64. When the ratio tends to 1, the value tends to 96. The Reynolds number in this product uses the [hydraulic diameter](https://en.wikipedia.org/wiki/Hydraulic_diameter) 2 times (outer radius minus inner radius).

**How it fits:** Get that diameter with [annular_hydraulic_diameter](#annular_hydraulic_diameter). For a round pipe, use [laminar](#laminar) instead.

Rust: `annular_laminar_product(0.5_f64)?`. Divide the result by Reynolds number to get the Darcy factor. Both numbers have no unit. The radius ratio is inner radius divided by outer radius, from 0 up to but excluding 1. Zero gives a round pipe. Use fully developed laminar flow and Reynolds number based on hydraulic diameter. A nonfinite or out-of-range ratio returns `InvalidInput`.

**Uncertain form:** `annular_laminar_product_u` takes a value and a std_dev for each input, in the order of the plain call. The near_limit warning shows when an input is within 2 std_dev of its limit (finite radius_ratio in [0,1)). Corners and jumps (A1 radius_ratio=0 endpoint; A2 q=1/2 (k=1/3)): near one the larger +/- is given with the near_limit warning, and at a jump that output is unavailable, with the reason.

**Sources:** derived in this library. How it works: [docs/methods/duct_laminar.md#annular_laminar_product](../methods/duct_laminar.md#annular_laminar_product)

### rectangular_hydraulic_diameter

**In plain words:** Turns the width and height of a rectangular duct into its hydraulic diameter.

**More detail:** The [hydraulic diameter](https://en.wikipedia.org/wiki/Hydraulic_diameter) lets you treat a duct that is not round like a round pipe. It is 4 times the cross-section area divided by the [wetted perimeter](https://en.wikipedia.org/wiki/Wetted_perimeter). For a rectangle with sides w and h, this is 2 w h / (w + h). A square duct gives a diameter equal to its side.

**How it fits:** Use the result as the diameter when you work out the Reynolds number for [rectangular_laminar_product](#rectangular_laminar_product).

Rust: `rectangular_hydraulic_diameter(2.0_f64, 1.0)?`. Both sides must be finite and greater than zero. Use the same length unit for both sides; the result has that unit (metres in SI). Either side may come first. Bad sides return `InvalidInput`; an unrepresentable result returns `NoValue`.

**Uncertain form:** `rectangular_hydraulic_diameter_u` takes a value and a std_dev for each input, in the order of the plain call. The near_limit warning shows when an input is within 2 std_dev of its limit (finite width,height > 0). Corners and jumps (H1 width=height, min/max branch): near one the larger +/- is given with the near_limit warning, and at a jump that output is unavailable, with the reason.

**Sources:** derived in this library. How it works: [docs/methods/duct_laminar.md#rectangular_hydraulic_diameter](../methods/duct_laminar.md#rectangular_hydraulic_diameter)

### annular_hydraulic_diameter

**In plain words:** Gives the hydraulic diameter of the space between concentric round walls.

**More detail:** The [hydraulic diameter](https://en.wikipedia.org/wiki/Hydraulic_diameter) lets you treat a duct that is not round like a round pipe. For the ring between two round walls, it is 2 times the gap: 2 (outer radius minus inner radius). The gap is the only length that matters here.

**How it fits:** Use the result as the diameter when you work out the Reynolds number for [annular_laminar_product](#annular_laminar_product).

Rust: `annular_hydraulic_diameter(1.0_f64, 2.0)?`. Pass the inner radius first, then the outer radius. Both must be finite, with zero or positive inner radius and a larger outer radius. Use the same length unit for both; the result has that unit (metres in SI). Bad radii return `InvalidInput`; an unrepresentable result returns `NoValue`.

**Uncertain form:** `annular_hydraulic_diameter_u` takes a value and a std_dev for each input, in the order of the plain call. The near_limit warning shows when an input is within 2 std_dev of its limit (finite 0 <= inner_radius < outer_radius, outer_radius > 0). No corner or jump lies inside the valid range, so no output is unavailable.

**Sources:** derived in this library. How it works: [docs/methods/duct_laminar.md#annular_hydraulic_diameter](../methods/duct_laminar.md#annular_hydraulic_diameter)

## Exact and limiting solutions

### laminar

**In plain words:** Tells you the friction factor for slow, smooth flow. You need it when the Reynolds number is below about 2040.

**More detail:** In slow flow, the fluid moves in smooth layers, and the friction factor is 64 divided by the Reynolds number. This is the exact result for fully developed [laminar flow](https://en.wikipedia.org/wiki/Laminar_flow) in a round pipe (the [Hagen-Poiseuille equation](https://en.wikipedia.org/wiki/Hagen%E2%80%93Poiseuille_equation)). The library gives it for any finite Reynolds number above 0 and does not check the flow regime; the formula is meant for Reynolds numbers below 2040. A very small positive Reynolds number can overflow, and then the result is `NoValue`. The result is the Darcy factor, not the Fanning factor.

**How it fits:** [friction_factor](#friction_factor) uses this formula below Reynolds number 2040 and switches to [clamond](#clamond) above. For fast flow, see [blasius](#blasius) or [colebrook](#colebrook). To get a pressure drop next, pass the result to [darcy_weisbach](#darcy_weisbach).

**Inputs:**

- `re`: the Reynolds number. No unit. It must be a finite number greater than 0.

**Result:** The Darcy friction factor, a number with no unit, greater than 0.

**It fails when:** `re` is not a finite number or is 0 or less (error `InvalidInput`). It also fails when the formula gives no positive finite number (error `NoValue`).

**Method:** It divides 64 by the Reynolds number.

**Uncertain form:** `laminar_u` takes a value and a std_dev for each input, in the order of the plain call. The near_limit warning shows when an input is within 2 std_dev of its limit (finite re > 0). No corner or jump lies inside the valid range, so no output is unavailable.

**Sources:** cengel2006 (not read by us; taken from another work that was read); mckeon2004 (not read by us; taken from another work that was read); fluids (read by the authors of this library). How it works: [docs/methods/laminar.md#laminar](../methods/laminar.md#laminar)

### colebrook

**In plain words:** Tells you the friction factor for swirling flow in a pipe with a rough wall, from the standard Colebrook equation. Use it when you want the exact answer and not an estimate.

**More detail:** The [Colebrook equation](https://en.wikipedia.org/wiki/Colebrook%E2%80%93White_equation) says that 1/sqrt(fd) = -2 log10(ed/3.7 + 2.51 / (re sqrt(fd))). The unknown fd stands on both sides, so you cannot just read it off. The library solves the equation exactly with the [Lambert W function](https://en.wikipedia.org/wiki/Lambert_W_function). It has a solution for every Reynolds number above 0 and every relative roughness from 0 up to but not including 3.7. The equation describes turbulent flow, so use it for Reynolds numbers above about 4000. For `re = 1e5` and `ed = 1e-4`, the result is 0.018513866077471648.

**How it fits:** [clamond](#clamond) solves the same equation with another method. [friction_factor](#friction_factor) also handles slow flow. The explicit formulas, for example [haaland](#haaland) and [swamee_jain_1976](#swamee_jain_1976), approximate this result in one step.

**Inputs:**

- `re`: the Reynolds number. No unit. It must be a finite number greater than 0.
- `ed`: the relative roughness (roughness divided by diameter). No unit. It must be a finite number of 0 or more.

**Result:** The Darcy friction factor, a number with no unit, greater than 0.

**It fails when:** `re` or `ed` is not a finite number, `re` is 0 or less, or `ed` is less than 0 (error `InvalidInput`). It also fails when the formula gives no positive finite number (error `NoValue`).

**Method:** It solves the Colebrook equation with the Lambert W function.

**Uncertain form:** `colebrook_u` takes a value and a std_dev for each input, in the order of the plain call. The near_limit warning shows when an input is within 2 std_dev of its limit (finite re > 0, 0 <= ed < 3.7). Corners and jumps (C1 ed=3.3; C2 a=W/2; L1 Lambert start l=1; adaptive iterations): near one the larger +/- is given with the near_limit warning, and at a jump that output is unavailable, with the reason.

**Sources:** colebrook1939 (not read by us; taken from another work that was read); fluids (read by the authors of this library); fritsch1973 (not read by anyone here); winitzki2003 (not read by anyone here). How it works: [docs/methods/colebrook.md#colebrook](../methods/colebrook.md#colebrook)

### clamond

**In plain words:** Tells you the friction factor for swirling flow. It is almost as exact as `colebrook` and it is faster. It is the best choice for most work.

**More detail:** This function solves the [Colebrook equation](https://en.wikipedia.org/wiki/Colebrook%E2%80%93White_equation) 1/sqrt(fd) = -2 log10(ed/3.7 + 2.51 / (re sqrt(fd))). It builds a first value from the inputs and then makes two correction steps, so it takes a fixed number of steps. The method is from Clamond (2009). It is a turbulent-flow formula; use it for Reynolds numbers above about 4000. A relative roughness of 0 means a smooth pipe.

**How it fits:** [colebrook](#colebrook) gives the same answer with the Lambert W function. [friction_factor](#friction_factor) calls this function above Reynolds number 2040. [prandtl_von_karman_nikuradse](#prandtl_von_karman_nikuradse) is the smooth-pipe law.

**Inputs:**

- `re`: the Reynolds number. No unit. It must be a finite number greater than 0.
- `ed`: the relative roughness (roughness divided by diameter). No unit. It must be a finite number of 0 or more.

**Result:** The Darcy friction factor, a number with no unit, greater than 0.

**It fails when:** `re` or `ed` is not a finite number, `re` is 0 or less, or `ed` is less than 0 (error `InvalidInput`). It also fails when the formula gives no positive finite number (error `NoValue`).

**Method:** It solves the Colebrook equation with a short, fast series of steps (the method of Clamond).

**Uncertain form:** `clamond_u` takes a value and a std_dev for each input, in the order of the plain call. The near_limit warning shows when an input is within 2 std_dev of its limit (finite re > 0, ed >= 0). No corner or jump lies inside the valid range, so no output is unavailable.

**Sources:** clamond2009 (not read by us; taken from another work that was read); fluids (read by the authors of this library). How it works: [docs/methods/limits.md#clamond](../methods/limits.md#clamond)

### blasius

**In plain words:** Tells you the friction factor for swirling flow in a smooth pipe, with a simple formula. Use it when the wall is very smooth.

**More detail:** The Blasius formula is fd = 0.3164 / re^0.25. That is 0.3164 divided by the fourth root of the Reynolds number. It fits smooth pipes and was made for Reynolds numbers from 3000 to 200000. The library accepts any finite Reynolds number above 0 and does not check this range, so a good result outside the range is not guaranteed. In `f32`, expect a relative error of a few times `f32::EPSILON`. A very large Reynolds number can make the result underflow to zero, and then the result is `NoValue`.

**How it fits:** [prandtl_von_karman_nikuradse](#prandtl_von_karman_nikuradse) is a more exact smooth-pipe law. [clamond](#clamond) also works for rough pipes. [laminar](#laminar) is the formula for slow flow.

**Inputs:**

- `re`: the Reynolds number. No unit. It must be a finite number greater than 0. The formula was made for 3000 to 200000.

**Result:** The Darcy friction factor, a number with no unit, greater than 0. It ignores the roughness.

**It fails when:** `re` is not a finite number or is 0 or less (error `InvalidInput`). It also fails when the formula gives no positive finite number (error `NoValue`).

**Method:** It divides 0.3164 by the fourth root of the Reynolds number.

**Uncertain form:** `blasius_u` takes a value and a std_dev for each input, in the order of the plain call. The near_limit warning shows when an input is within 2 std_dev of its limit (finite re > 0). No corner or jump lies inside the valid range, so no output is unavailable.

**Sources:** blasius1913 (not read by us; taken from another work that was read); hager2003 (not read by us; taken from another work that was read); fluids (read by the authors of this library). How it works: [docs/methods/limits.md#blasius](../methods/limits.md#blasius)

### prandtl_von_karman_nikuradse

**In plain words:** Tells you the friction factor for swirling flow in a perfectly smooth pipe, from a well known equation. Use it when you need a smooth-pipe value that is more exact than `blasius`.

**More detail:** In a perfectly smooth pipe, the friction factor follows 1/sqrt(fd) = -2 log10(2.51 / (re sqrt(fd))). This is the Colebrook equation with a relative roughness of 0. It is linked to the work of [Prandtl](https://en.wikipedia.org/wiki/Ludwig_Prandtl), [von Karman](https://en.wikipedia.org/wiki/Theodore_von_K%C3%A1rm%C3%A1n) and [Nikuradse](https://en.wikipedia.org/wiki/Johann_Nikuradse). The library solves it with the [Lambert W function](https://en.wikipedia.org/wiki/Lambert_W_function) as fd = c^2 / W(c re / 2.51)^2, with c = ln(10)/2. The Reynolds number can be any finite number above 0; use the law for turbulent flow.

**How it fits:** [blasius](#blasius) is a simpler smooth-pipe formula. [clamond](#clamond) also takes roughness. [von_karman](#von_karman) is the opposite limit, for a very rough pipe.

**Inputs:**

- `re`: the Reynolds number. No unit. It must be a finite number greater than 0.

**Result:** The Darcy friction factor, a number with no unit, greater than 0. It ignores the roughness.

**It fails when:** `re` is not a finite number or is 0 or less (error `InvalidInput`). It also fails when the formula gives no positive finite number (error `NoValue`).

**Method:** It solves the Prandtl-von Karman-Nikuradse equation with the Lambert W function.

**Uncertain form:** `prandtl_von_karman_nikuradse_u` takes a value and a std_dev for each input, in the order of the plain call. The near_limit warning shows when an input is within 2 std_dev of its limit (finite re > 0). Corners and jumps (L2 Lambert start l=1; adaptive iterations): near one the larger +/- is given with the near_limit warning, and at a jump that output is unavailable, with the reason.

**Sources:** rennels2012 (not read by us; taken from another work that was read); mcgovern2011 (not read by us; taken from another work that was read); fluids (read by the authors of this library). How it works: [docs/methods/limits.md#prandtl_von_karman_nikuradse](../methods/limits.md#prandtl_von_karman_nikuradse)

### von_karman

**In plain words:** Tells you the friction factor for a very rough pipe when the flow is extremely fast. At that point only the roughness matters, and the speed does not.

**More detail:** At a very high Reynolds number, a rough pipe reaches a limit: the friction factor stops depending on the Reynolds number and depends only on the relative roughness. The von Karman equation gives that limit: fd = 1 / (-2 log10(ed/3.7))^2. Use it when the flow is extremely fast and the wall is rough. A relative roughness of 0 gives no value, and so does 3.7, because the denominator is then zero.

**How it fits:** [clamond](#clamond) and [colebrook](#colebrook) give the value at a finite Reynolds number, which is always a little higher than this limit for the same roughness. [prandtl_von_karman_nikuradse](#prandtl_von_karman_nikuradse) is the smooth-pipe law.

**Inputs:**

- `ed`: the relative roughness (roughness divided by diameter). No unit. It must be a finite number of 0 or more. The value 0 gives no result.

**Result:** The Darcy friction factor, a number with no unit, greater than 0.

**It fails when:** `ed` is not a finite number or is less than 0 (error `InvalidInput`). It also fails when the formula gives no positive finite number, for example when `ed` is 0 (error `NoValue`).

**Method:** It uses the von Karman equation, which depends only on the relative roughness.

**Uncertain form:** `von_karman_u` takes a value and a std_dev for each input, in the order of the plain call. The near_limit warning shows when an input is within 2 std_dev of its limit (finite ed >= 0). No corner or jump lies inside the valid range, so no output is unavailable.

**Sources:** rennels2012 (not read by us; taken from another work that was read); mcgovern2011 (not read by us; taken from another work that was read); fluids (read by the authors of this library). How it works: [docs/methods/limits.md#von_karman](../methods/limits.md#von_karman)

## Explicit formulas, 1947 to 1973

An explicit formula gives the friction factor in one step. It does not repeat any solving.

### moody

**In plain words:** Tells you the friction factor for swirling flow in a rough pipe, with the formula of Moody (1947). You need it when you want to compare this formula with others, or to repeat a published result.

**More detail:** The formula is fd = 0.0055 (1 + (20000 ed + 1000000 / re)^(1/3)). It takes a cube root and has no logarithm. It comes from Moody (1947); [Lewis Moody](https://en.wikipedia.org/wiki/Lewis_Ferry_Moody) also gave his name to the [Moody chart](https://en.wikipedia.org/wiki/Moody_chart), which plots friction factor against Reynolds number. The stated range is a Reynolds number from 4000 to 100 million and a relative roughness from 0 to below 0.01. The library does not enforce this range. The result is the Darcy factor, 4 times the Fanning factor.

**How it fits:** [alshul_1952](#alshul_1952) is another power-law estimate. [colebrook](#colebrook) is the exact equation that formulas like this approximate. [friction_factor_with](#friction_factor_with) can call this formula by name.

**Inputs:**

- `re`: the Reynolds number. No unit. It must be a finite number greater than 0. Best range: 4000 to 100 million; roughness 0 to below 0.01.
- `ed`: the relative roughness (roughness divided by diameter). No unit. It must be a finite number of 0 or more.

**Result:** The Darcy friction factor, a number with no unit, greater than 0.

**It fails when:** `re` or `ed` is not a finite number, `re` is 0 or less, or `ed` is less than 0 (error `InvalidInput`). It also fails when the formula gives no positive finite number (error `NoValue`).

**Method:** It uses the formula of Moody (1947), written as one expression.

**Uncertain form:** `moody_u` takes a value and a std_dev for each input, in the order of the plain call. The near_limit warning shows when an input is within 2 std_dev of its limit (finite re > 0, ed >= 0). No corner or jump lies inside the valid range, so no output is unavailable.

**Sources:** moody1947 (not read by us; taken from another work that was read); winning2013 (not read by us; taken from another work that was read); fluids (read by the authors of this library). How it works: [docs/methods/explicit_1947_1973.md#moody](../methods/explicit_1947_1973.md#moody)

### alshul_1952

**In plain words:** Tells you the friction factor for swirling flow in a rough pipe, with the formula of Alshul (1952). You need it when you want to compare this formula with others, or to repeat a published result.

**More detail:** The formula is fd = 0.11 (68 / re + ed)^0.25: the fourth root of a sum of a Reynolds-number term and the relative roughness. It has no logarithm. The author gave no range, so a successful call does not show that the result is accurate. It is a simple estimate for comparison or for repeating published work.

**How it fits:** [moody](#moody) is another estimate without a logarithm. [tsal_1989](#tsal_1989) uses the same first step and then corrects it. [colebrook](#colebrook) is the exact equation.

**Inputs:**

- `re`: the Reynolds number. No unit. It must be a finite number greater than 0. The author gave no range.
- `ed`: the relative roughness (roughness divided by diameter). No unit. It must be a finite number of 0 or more.

**Result:** The Darcy friction factor, a number with no unit, greater than 0.

**It fails when:** `re` or `ed` is not a finite number, `re` is 0 or less, or `ed` is less than 0 (error `InvalidInput`). It also fails when the formula gives no positive finite number (error `NoValue`).

**Method:** It uses the formula of Alshul (1952), written as one expression.

**Uncertain form:** `alshul_1952_u` takes a value and a std_dev for each input, in the order of the plain call. The near_limit warning shows when an input is within 2 std_dev of its limit (finite re > 0, ed >= 0). No corner or jump lies inside the valid range, so no output is unavailable.

**Sources:** winning2013 (not read by us; taken from another work that was read); fluids (read by the authors of this library). How it works: [docs/methods/explicit_1947_1973.md#alshul_1952](../methods/explicit_1947_1973.md#alshul_1952)

### wood_1966

**In plain words:** Tells you the friction factor for swirling flow in a rough pipe, with the formula of Wood (1966). You need it when you want to compare this formula with others, or to repeat a published result.

**More detail:** The formula is fd = 0.094 ed^0.225 + 0.53 ed + 88 ed^0.4 re^(-a), where a = 1.62 ed^0.134. It was made for rough pipes: a Reynolds number from 4000 to 50 million and a relative roughness from 0.00001 to 0.04. The library does not enforce this range. With `ed = 0` every term is 0, so there is no result (`NoValue`).

**How it fits:** [moody](#moody) accepts a relative roughness of 0. [colebrook](#colebrook) is the exact equation. [friction_factor_with](#friction_factor_with) can call this formula by name.

**Inputs:**

- `re`: the Reynolds number. No unit. It must be a finite number greater than 0. Best range: 4000 to 50 million; roughness 0.00001 to 0.04.
- `ed`: the relative roughness (roughness divided by diameter). No unit. It must be a finite number of 0 or more.

**Result:** The Darcy friction factor, a number with no unit, greater than 0.

**It fails when:** `re` or `ed` is not a finite number, `re` is 0 or less, or `ed` is less than 0 (error `InvalidInput`). It also fails when the formula gives no positive finite number (error `NoValue`).

**Method:** It uses the formula of Wood (1966), written as one expression.

**Uncertain form:** `wood_1966_u` takes a value and a std_dev for each input, in the order of the plain call. The near_limit warning shows when an input is within 2 std_dev of its limit (finite re > 0, ed > 0 (ed=0 gives NoValue)). No corner or jump lies inside the valid range, so no output is unavailable.

**Sources:** wood1966 (not read by us; taken from another work that was read); winning2013 (not read by us; taken from another work that was read); fluids (read by the authors of this library). How it works: [docs/methods/explicit_1947_1973.md#wood_1966](../methods/explicit_1947_1973.md#wood_1966)

### churchill_1973

**In plain words:** Tells you the friction factor for swirling flow in a rough pipe, with the formula of Churchill (1973). You need it when you want to compare this formula with others, or to repeat a published result.

**More detail:** The formula is 1/sqrt(fd) = -2 log10(ed/3.7 + (7/re)^0.9). It has the shape of the [Colebrook equation](https://en.wikipedia.org/wiki/Colebrook%E2%80%93White_equation), but it has no fd on the right side, so it gives the answer in one step. Churchill published it in 1973. The author gave no range, so a successful call does not show that the result is accurate.

**How it fits:** [churchill_1977](#churchill_1977) is the later formula that also covers slow flow. [colebrook](#colebrook) solves the implicit equation. [eck_1973](#eck_1973) uses a different Reynolds-number term.

**Inputs:**

- `re`: the Reynolds number. No unit. It must be a finite number greater than 0. The author gave no range.
- `ed`: the relative roughness (roughness divided by diameter). No unit. It must be a finite number of 0 or more.

**Result:** The Darcy friction factor, a number with no unit, greater than 0.

**It fails when:** `re` or `ed` is not a finite number, `re` is 0 or less, or `ed` is less than 0 (error `InvalidInput`). It also fails when the formula gives no positive finite number (error `NoValue`).

**Method:** It uses the formula of Churchill (1973), written as one expression.

**Uncertain form:** `churchill_1973_u` takes a value and a std_dev for each input, in the order of the plain call. The near_limit warning shows when an input is within 2 std_dev of its limit (finite re > 0, ed >= 0). No corner or jump lies inside the valid range, so no output is unavailable.

**Sources:** winning2013 (not read by us; taken from another work that was read); churchill1973 (not read by us; taken from another work that was read); fluids (read by the authors of this library). How it works: [docs/methods/explicit_1947_1973.md#churchill_1973](../methods/explicit_1947_1973.md#churchill_1973)

### eck_1973

**In plain words:** Tells you the friction factor for swirling flow in a rough pipe, with the formula of Eck (1973). You need it when you want to compare this formula with others, or to repeat a published result.

**More detail:** The formula is 1/sqrt(fd) = -2 log10(ed/3.715 + 15/re). It has the shape of the [Colebrook equation](https://en.wikipedia.org/wiki/Colebrook%E2%80%93White_equation), with fixed numbers instead of the term that holds fd. The author gave no range, so a successful call does not show that the result is accurate.

**How it fits:** [churchill_1973](#churchill_1973) uses a different Reynolds-number term. [colebrook](#colebrook) is the exact equation. [friction_factor](#friction_factor) picks the flow regime for you.

**Inputs:**

- `re`: the Reynolds number. No unit. It must be a finite number greater than 0. The author gave no range.
- `ed`: the relative roughness (roughness divided by diameter). No unit. It must be a finite number of 0 or more.

**Result:** The Darcy friction factor, a number with no unit, greater than 0.

**It fails when:** `re` or `ed` is not a finite number, `re` is 0 or less, or `ed` is less than 0 (error `InvalidInput`). It also fails when the formula gives no positive finite number (error `NoValue`).

**Method:** It uses the formula of Eck (1973), written as one expression.

**Uncertain form:** `eck_1973_u` takes a value and a std_dev for each input, in the order of the plain call. The near_limit warning shows when an input is within 2 std_dev of its limit (finite re > 0, ed >= 0). No corner or jump lies inside the valid range, so no output is unavailable.

**Sources:** eck1973 (not read by us; taken from another work that was read); winning2013 (not read by us; taken from another work that was read); fluids (read by the authors of this library). How it works: [docs/methods/explicit_1947_1973.md#eck_1973](../methods/explicit_1947_1973.md#eck_1973)

## Explicit formulas, 1976 to 1980

An explicit formula gives the friction factor in one step. It does not repeat any solving.

### jain_1976

**In plain words:** Tells you the friction factor for swirling flow in a rough pipe, with the formula of Jain (1976). You need it when you want to compare this formula with others, or to repeat a published result.

**More detail:** The formula first works out s = 2.28 - 4 log10(ed + (29.843/re)^0.9) and then gives fd = 4 / s^2. It has a single logarithm. The stated range is a Reynolds number from 5000 to 10 million and a relative roughness from 0.00004 to 0.05. The library does not enforce this range. Do not trust a result outside it.

**How it fits:** [swamee_jain_1976](#swamee_jain_1976) is a similar single-logarithm formula from the same year. [colebrook](#colebrook) is the exact equation. [friction_factor_with](#friction_factor_with) can call this formula by name.

**Inputs:**

- `re`: the Reynolds number. No unit. It must be a finite number greater than 0. Best range: 5000 to 10 million; roughness 0.00004 to 0.05.
- `ed`: the relative roughness (roughness divided by diameter). No unit. It must be a finite number of 0 or more.

**Result:** The Darcy friction factor, a number with no unit, greater than 0.

**It fails when:** `re` or `ed` is not a finite number, `re` is 0 or less, or `ed` is less than 0 (error `InvalidInput`). It also fails when the formula gives no positive finite number (error `NoValue`).

**Method:** It uses the formula of Jain (1976), written as one expression.

**Uncertain form:** `jain_1976_u` takes a value and a std_dev for each input, in the order of the plain call. The near_limit warning shows when an input is within 2 std_dev of its limit (finite re > 0, ed >= 0). No corner or jump lies inside the valid range, so no output is unavailable.

**Sources:** jain1976 (not read by us; taken from another work that was read); winning2013 (not read by us; taken from another work that was read); fluids (read by the authors of this library). How it works: [docs/methods/explicit_1976_1980.md#jain_1976](../methods/explicit_1976_1980.md#jain_1976)

### swamee_jain_1976

**In plain words:** Tells you the friction factor for swirling flow in a rough pipe, with the formula of Swamee and Jain (1976). You need it when you want to compare this formula with others, or to repeat a published result.

**More detail:** The formula first works out s = -4 log10((6.97/re)^0.9 + ed/3.7) and then gives fd = 4 / s^2. It has a single logarithm and is often used as an easy first estimate. The stated range is a Reynolds number from 5000 to 100 million and a relative roughness from 0.000001 to 0.05. The library does not enforce this range.

**How it fits:** [haaland](#haaland) is another single-logarithm formula. [jain_1976](#jain_1976) is from the same year. [colebrook](#colebrook) is the exact equation that both approximate.

**Inputs:**

- `re`: the Reynolds number. No unit. It must be a finite number greater than 0. Best range: 5000 to 100 million; roughness 0.000001 to 0.05.
- `ed`: the relative roughness (roughness divided by diameter). No unit. It must be a finite number of 0 or more.

**Result:** The Darcy friction factor, a number with no unit, greater than 0.

**It fails when:** `re` or `ed` is not a finite number, `re` is 0 or less, or `ed` is less than 0 (error `InvalidInput`). It also fails when the formula gives no positive finite number (error `NoValue`).

**Method:** It uses the formula of Swamee and Jain (1976), written as one expression.

**Uncertain form:** `swamee_jain_1976_u` takes a value and a std_dev for each input, in the order of the plain call. The near_limit warning shows when an input is within 2 std_dev of its limit (finite re > 0, ed >= 0). No corner or jump lies inside the valid range, so no output is unavailable.

**Sources:** swameejain1976 (not read by us; taken from another work that was read); winning2013 (not read by us; taken from another work that was read); fluids (read by the authors of this library). How it works: [docs/methods/explicit_1976_1980.md#swamee_jain_1976](../methods/explicit_1976_1980.md#swamee_jain_1976)

### churchill_1977

**In plain words:** Tells you the friction factor for swirling flow in a rough pipe, with the formula of Churchill (1977). You need it when you want to compare this formula with others, or to repeat a published result.

**More detail:** This one formula covers slow flow, the change-over and fast flow. It returns 8 [(8/re)^12 + (A2 + A3)^(-1.5)]^(1/12), where A2 and A3 are terms that depend on the Reynolds number and the relative roughness. The author gave no range. Extreme inputs can overflow in the large powers; then the result is `NoValue`.

**How it fits:** [churchill_1973](#churchill_1973) is the earlier formula for fast flow only. [friction_factor](#friction_factor) also switches between slow and fast flow, but it does so at Reynolds number 2040. [colebrook](#colebrook) is the exact equation for fast flow.

**Inputs:**

- `re`: the Reynolds number. No unit. It must be a finite number greater than 0. The author gave no range.
- `ed`: the relative roughness (roughness divided by diameter). No unit. It must be a finite number of 0 or more.

**Result:** The Darcy friction factor, a number with no unit, greater than 0.

**It fails when:** `re` or `ed` is not a finite number, `re` is 0 or less, or `ed` is less than 0 (error `InvalidInput`). It also fails when the formula gives no positive finite number (error `NoValue`).

**Method:** It uses the formula of Churchill (1977), written as one expression.

**Uncertain form:** `churchill_1977_u` takes a value and a std_dev for each input, in the order of the plain call. The near_limit warning shows when an input is within 2 std_dev of its limit (finite re > 0, ed >= 0). No corner or jump lies inside the valid range, so no output is unavailable.

**Sources:** churchill1977 (not read by us; taken from another work that was read); winning2013 (not read by us; taken from another work that was read); fluids (read by the authors of this library). How it works: [docs/methods/explicit_1976_1980.md#churchill_1977](../methods/explicit_1976_1980.md#churchill_1977)

### chen_1979

**In plain words:** Tells you the friction factor for swirling flow in a rough pipe, with the formula of Chen (1979). You need it when you want to compare this formula with others, or to repeat a published result.

**More detail:** The formula nests one logarithm inside another. First it works out A4 = ed^1.1098 / 2.8257 + (7.149/re)^0.8981. Then s = -4 log10(ed/3.7065 - (5.0452/re) log10(A4)) and fd = 4 / s^2. The stated range is a Reynolds number from 4000 to 400 million and a relative roughness from 0.0000001 to 0.05. The library does not enforce this range.

**How it fits:** [round_1980](#round_1980) is another formula from the same period. [colebrook](#colebrook) is the exact equation. [friction_factor_with](#friction_factor_with) can call this formula by name.

**Inputs:**

- `re`: the Reynolds number. No unit. It must be a finite number greater than 0. Best range: 4000 to 400 million; roughness 0.0000001 to 0.05.
- `ed`: the relative roughness (roughness divided by diameter). No unit. It must be a finite number of 0 or more.

**Result:** The Darcy friction factor, a number with no unit, greater than 0.

**It fails when:** `re` or `ed` is not a finite number, `re` is 0 or less, or `ed` is less than 0 (error `InvalidInput`). It also fails when the formula gives no positive finite number (error `NoValue`).

**Method:** It uses the formula of Chen (1979), written as one expression.

**Uncertain form:** `chen_1979_u` takes a value and a std_dev for each input, in the order of the plain call. The near_limit warning shows when an input is within 2 std_dev of its limit (finite re > 0, ed >= 0). No corner or jump lies inside the valid range, so no output is unavailable.

**Sources:** chen1979 (not read by us; taken from another work that was read); winning2013 (not read by us; taken from another work that was read); fluids (read by the authors of this library). How it works: [docs/methods/explicit_1976_1980.md#chen_1979](../methods/explicit_1976_1980.md#chen_1979)

### round_1980

**In plain words:** Tells you the friction factor for swirling flow in a rough pipe, with the formula of Round (1980). You need it when you want to compare this formula with others, or to repeat a published result.

**More detail:** The formula is s = -3.6 log10(re / (0.135 re ed + 6.5)) and fd = 4 / s^2. It has one logarithm. The stated range is a Reynolds number from 4000 to 400 million and a relative roughness from 0 to 0.05. The library does not enforce this range.

**How it fits:** [chen_1979](#chen_1979) is another formula from the same period. [colebrook](#colebrook) is the exact equation. [friction_factor](#friction_factor) picks the flow regime for you.

**Inputs:**

- `re`: the Reynolds number. No unit. It must be a finite number greater than 0. Best range: 4000 to 400 million; roughness 0 to 0.05.
- `ed`: the relative roughness (roughness divided by diameter). No unit. It must be a finite number of 0 or more.

**Result:** The Darcy friction factor, a number with no unit, greater than 0.

**It fails when:** `re` or `ed` is not a finite number, `re` is 0 or less, or `ed` is less than 0 (error `InvalidInput`). It also fails when the formula gives no positive finite number (error `NoValue`).

**Method:** It uses the formula of Round (1980), written as one expression.

**Uncertain form:** `round_1980_u` takes a value and a std_dev for each input, in the order of the plain call. The near_limit warning shows when an input is within 2 std_dev of its limit (finite re > 0, ed >= 0). No corner or jump lies inside the valid range, so no output is unavailable.

**Sources:** round1980 (not read by us; taken from another work that was read); winning2013 (not read by us; taken from another work that was read); fluids (read by the authors of this library). How it works: [docs/methods/explicit_1976_1980.md#round_1980](../methods/explicit_1976_1980.md#round_1980)

## Explicit formulas, 1980 to 1983

An explicit formula gives the friction factor in one step. It does not repeat any solving.

### shacham_1980

**In plain words:** Tells you the friction factor for swirling flow in a rough pipe, with the formula of Shacham (1980). You need it when you want to compare this formula with others, or to repeat a published result.

**More detail:** The formula nests one logarithm in another: with a = ed/3.7, it works out t = -4 log10(a - (5.02/re) log10(a + 14.5/re)) and gives fd = 4 / t^2. The stated range is a Reynolds number from 4000 to 400 million. On the points that the library uses to test it, the result stays within 0.96 % of the exact Colebrook value.

**How it fits:** [zigrang_sylvester_1](#zigrang_sylvester_1) has the same nested form with other numbers. [colebrook](#colebrook) is the exact equation. [friction_factor_with](#friction_factor_with) can call this formula by name.

**Inputs:**

- `re`: the Reynolds number. No unit. It must be a finite number greater than 0. Best range: 4000 to 400 million.
- `ed`: the relative roughness (roughness divided by diameter). No unit. It must be a finite number of 0 or more.

**Result:** The Darcy friction factor, a number with no unit, greater than 0.

**It fails when:** `re` or `ed` is not a finite number, `re` is 0 or less, or `ed` is less than 0 (error `InvalidInput`). It also fails when the formula gives no positive finite number (error `NoValue`).

**Method:** It uses the formula of Shacham (1980), written as one expression.

**Uncertain form:** `shacham_1980_u` takes a value and a std_dev for each input, in the order of the plain call. The near_limit warning shows when an input is within 2 std_dev of its limit (finite re > 0, ed >= 0). No corner or jump lies inside the valid range, so no output is unavailable.

**Sources:** shacham1980 (not read by us; taken from another work that was read); winning2013 (not read by us; taken from another work that was read); fluids (read by the authors of this library). How it works: [docs/methods/explicit_1980_1983.md#shacham_1980](../methods/explicit_1980_1983.md#shacham_1980)

### barr_1981

**In plain words:** Tells you the friction factor for swirling flow in a rough pipe, with the formula of Barr (1981). You need it when you want to compare this formula with others, or to repeat a published result.

**More detail:** The formula works out a = ed/3.7 + 4.518 log10(re/7) / (re (1 + re^0.52 ed^0.7 / 29)) and gives fd = 1 / (-2 log10(a))^2. The author gave no range. On the points that the library uses to test it, the result stays within 0.59 % of the exact Colebrook value.

**How it fits:** [haaland](#haaland) is a shorter formula of the same period. [colebrook](#colebrook) is the exact equation. [friction_factor_with](#friction_factor_with) can call this formula by name.

**Inputs:**

- `re`: the Reynolds number. No unit. It must be a finite number greater than 0. The author gave no range.
- `ed`: the relative roughness (roughness divided by diameter). No unit. It must be a finite number of 0 or more.

**Result:** The Darcy friction factor, a number with no unit, greater than 0.

**It fails when:** `re` or `ed` is not a finite number, `re` is 0 or less, or `ed` is less than 0 (error `InvalidInput`). It also fails when the formula gives no positive finite number (error `NoValue`).

**Method:** It uses the formula of Barr (1981), written as one expression.

**Uncertain form:** `barr_1981_u` takes a value and a std_dev for each input, in the order of the plain call. The near_limit warning shows when an input is within 2 std_dev of its limit (finite re > 0, ed >= 0). No corner or jump lies inside the valid range, so no output is unavailable.

**Sources:** barr1981 (not read by us; taken from another work that was read); winning2013 (not read by us; taken from another work that was read); fluids (read by the authors of this library). How it works: [docs/methods/explicit_1980_1983.md#barr_1981](../methods/explicit_1980_1983.md#barr_1981)

### zigrang_sylvester_1

**In plain words:** Tells you the friction factor for swirling flow in a rough pipe, with the formula of Zigrang and Sylvester (1982), first formula. You need it when you want to compare this formula with others, or to repeat a published result.

**More detail:** With a = ed/3.7 and A5 = a + 13/re, the formula gives t = -4 log10(a - (5.02/re) log10(A5)) and fd = 4 / t^2. It has two nested logarithms. The stated range is a Reynolds number from 4000 to 100 million and a relative roughness from 0.00004 to 0.05. A smooth pipe (`ed = 0`) is evaluated but lies outside this range. On the points that the library uses to test it, the result stays within 0.95 % of the exact Colebrook value.

**How it fits:** [zigrang_sylvester_2](#zigrang_sylvester_2) adds one more nesting step. [shacham_1980](#shacham_1980) has the same nested form with other numbers. [colebrook](#colebrook) is the exact equation.

**Inputs:**

- `re`: the Reynolds number. No unit. It must be a finite number greater than 0. Best range: 4000 to 100 million; roughness 0.00004 to 0.05.
- `ed`: the relative roughness (roughness divided by diameter). No unit. It must be a finite number of 0 or more.

**Result:** The Darcy friction factor, a number with no unit, greater than 0.

**It fails when:** `re` or `ed` is not a finite number, `re` is 0 or less, or `ed` is less than 0 (error `InvalidInput`). It also fails when the formula gives no positive finite number (error `NoValue`).

**Method:** It uses the formula of Zigrang and Sylvester (1982), first formula, written as one expression.

**Uncertain form:** `zigrang_sylvester_1_u` takes a value and a std_dev for each input, in the order of the plain call. The near_limit warning shows when an input is within 2 std_dev of its limit (finite re > 0, ed >= 0). No corner or jump lies inside the valid range, so no output is unavailable.

**Sources:** zigrang1982 (not read by us; taken from another work that was read); winning2013 (not read by us; taken from another work that was read); fluids (read by the authors of this library). How it works: [docs/methods/explicit_1980_1983.md#zigrang_sylvester_1](../methods/explicit_1980_1983.md#zigrang_sylvester_1)

### zigrang_sylvester_2

**In plain words:** Tells you the friction factor for swirling flow in a rough pipe, with the formula of Zigrang and Sylvester (1982), second formula. You need it when you want to compare this formula with others, or to repeat a published result.

**More detail:** This is the second, more nested, approximation of Zigrang and Sylvester. It works out A5 = a + 13/re, then A6 = a - (5.02/re) log10(A5), then t = -4 log10(a - (5.02/re) log10(A6)), with a = ed/3.7, and gives fd = 4 / t^2. The stated range is a Reynolds number from 4000 to 100 million and a relative roughness from 0.00004 to 0.05. On the points that the library uses to test it, the result stays within 0.12 % of the exact Colebrook value.

**How it fits:** [zigrang_sylvester_1](#zigrang_sylvester_1) is the first, shorter approximation. [serghides_1](#serghides_1) is another multi-step formula. [colebrook](#colebrook) is the exact equation.

**Inputs:**

- `re`: the Reynolds number. No unit. It must be a finite number greater than 0. Best range: 4000 to 100 million; roughness 0.00004 to 0.05.
- `ed`: the relative roughness (roughness divided by diameter). No unit. It must be a finite number of 0 or more.

**Result:** The Darcy friction factor, a number with no unit, greater than 0.

**It fails when:** `re` or `ed` is not a finite number, `re` is 0 or less, or `ed` is less than 0 (error `InvalidInput`). It also fails when the formula gives no positive finite number (error `NoValue`).

**Method:** It uses the formula of Zigrang and Sylvester (1982), second formula, written as one expression.

**Uncertain form:** `zigrang_sylvester_2_u` takes a value and a std_dev for each input, in the order of the plain call. The near_limit warning shows when an input is within 2 std_dev of its limit (finite re > 0, ed >= 0). No corner or jump lies inside the valid range, so no output is unavailable.

**Sources:** zigrang1982 (not read by us; taken from another work that was read); winning2013 (not read by us; taken from another work that was read); fluids (read by the authors of this library). How it works: [docs/methods/explicit_1980_1983.md#zigrang_sylvester_2](../methods/explicit_1980_1983.md#zigrang_sylvester_2)

### haaland

**In plain words:** Tells you the friction factor for swirling flow in a rough pipe, with the formula of Haaland (1983). You need it when you want to compare this formula with others, or to repeat a published result.

**More detail:** With a = (ed/3.7)^1.11 + 6.9/re, the formula gives fd = 1 / (-1.8 log10(a))^2. It needs only one logarithm, so it is short and fast. The stated range is a Reynolds number from 4000 to 100 million and a relative roughness from 0.000001 to 0.05. On the points that the library uses to test it, the result stays within 1.5 % of the exact Colebrook value.

**How it fits:** [swamee_jain_1976](#swamee_jain_1976) is another single-logarithm formula. [colebrook](#colebrook) is the exact equation. For many inputs at once, the `batch` module has `friction_factor_with_batch`.

**Inputs:**

- `re`: the Reynolds number. No unit. It must be a finite number greater than 0. Best range: 4000 to 100 million; roughness 0.000001 to 0.05.
- `ed`: the relative roughness (roughness divided by diameter). No unit. It must be a finite number of 0 or more.

**Result:** The Darcy friction factor, a number with no unit, greater than 0.

**It fails when:** `re` or `ed` is not a finite number, `re` is 0 or less, or `ed` is less than 0 (error `InvalidInput`). It also fails when the formula gives no positive finite number (error `NoValue`).

**Method:** It uses the formula of Haaland (1983), written as one expression.

**Uncertain form:** `haaland_u` takes a value and a std_dev for each input, in the order of the plain call. The near_limit warning shows when an input is within 2 std_dev of its limit (finite re > 0, ed >= 0). No corner or jump lies inside the valid range, so no output is unavailable.

**Sources:** haaland1983 (not read by us; taken from another work that was read); winning2013 (not read by us; taken from another work that was read); fluids (read by the authors of this library). How it works: [docs/methods/explicit_1980_1983.md#haaland](../methods/explicit_1980_1983.md#haaland)

## Explicit formulas, 1984 to 2002

An explicit formula gives the friction factor in one step. It does not repeat any solving.

### serghides_1

**In plain words:** Tells you the friction factor for swirling flow in a rough pipe, with the formula of Serghides (1984), first formula. You need it when you want to compare this formula with others, or to repeat a published result.

**More detail:** Serghides (1984) improves a first guess in three steps A, B and C, each with one logarithm, and then combines them: fd = [A - (B-A)^2 / (C - 2B + A)]^(-2). The author gave no range. On the points that the library uses to test it, the result stays within 0.0035 % of the exact Colebrook value, so it is a very close explicit estimate.

**How it fits:** [serghides_2](#serghides_2) is the shorter form with a fixed number. [colebrook](#colebrook) is the exact equation. [friction_factor_with](#friction_factor_with) can call this formula by name.

**Inputs:**

- `re`: the Reynolds number. No unit. It must be a finite number greater than 0. The author gave no range.
- `ed`: the relative roughness (roughness divided by diameter). No unit. It must be a finite number of 0 or more.

**Result:** The Darcy friction factor, a number with no unit, greater than 0.

**It fails when:** `re` or `ed` is not a finite number, `re` is 0 or less, or `ed` is less than 0 (error `InvalidInput`). It also fails when the formula gives no positive finite number (error `NoValue`).

**Method:** It uses the formula of Serghides (1984), first formula, written as one expression.

**Uncertain form:** `serghides_1_u` takes a value and a std_dev for each input, in the order of the plain call. The near_limit warning shows when an input is within 2 std_dev of its limit (finite re > 0, ed >= 0). No corner or jump lies inside the valid range, so no output is unavailable.

**Sources:** serghides1984 (not read by us; taken from another work that was read); winning2013 (not read by us; taken from another work that was read); fluids (read by the authors of this library). How it works: [docs/methods/explicit_1984_2002.md#serghides_1](../methods/explicit_1984_2002.md#serghides_1)

### serghides_2

**In plain words:** Tells you the friction factor for swirling flow in a rough pipe, with the formula of Serghides (1984), second formula. You need it when you want to compare this formula with others, or to repeat a published result.

**More detail:** This is the shorter formula of Serghides (1984). It uses two steps A and B and a fixed number 4.781: fd = [4.781 - (A - 4.781)^2 / (B - 2A + 4.781)]^(-2). The author gave no range. On the points that the library uses to test it, the result stays within 0.5 % of the exact Colebrook value.

**How it fits:** [serghides_1](#serghides_1) is the full three-step form and is closer to [colebrook](#colebrook). [friction_factor_with](#friction_factor_with) can call this formula by name.

**Inputs:**

- `re`: the Reynolds number. No unit. It must be a finite number greater than 0. The author gave no range.
- `ed`: the relative roughness (roughness divided by diameter). No unit. It must be a finite number of 0 or more.

**Result:** The Darcy friction factor, a number with no unit, greater than 0.

**It fails when:** `re` or `ed` is not a finite number, `re` is 0 or less, or `ed` is less than 0 (error `InvalidInput`). It also fails when the formula gives no positive finite number (error `NoValue`).

**Method:** It uses the formula of Serghides (1984), second formula, written as one expression.

**Uncertain form:** `serghides_2_u` takes a value and a std_dev for each input, in the order of the plain call. The near_limit warning shows when an input is within 2 std_dev of its limit (finite re > 0, ed >= 0). No corner or jump lies inside the valid range, so no output is unavailable.

**Sources:** serghides1984 (not read by us; taken from another work that was read); winning2013 (not read by us; taken from another work that was read); fluids (read by the authors of this library). How it works: [docs/methods/explicit_1984_2002.md#serghides_2](../methods/explicit_1984_2002.md#serghides_2)

### tsal_1989

**In plain words:** Tells you the friction factor for swirling flow in a rough pipe, with the formula of Tsal (1989). You need it when you want to compare this formula with others, or to repeat a published result.

**More detail:** With A = 0.11 (68/re + ed)^0.25, the result is A when A is 0.018 or more. Otherwise the result is 0.0028 + 0.85 A. There is no logarithm. This is a rough estimate: on the points that the library uses to test it, the difference from Colebrook can reach 31 %. The stated range is a Reynolds number from 4000 to 100 million and a relative roughness from 0 to 0.05.

**How it fits:** [alshul_1952](#alshul_1952) has the same first step A. [moody](#moody) is another estimate without a logarithm. [colebrook](#colebrook) is the exact turbulent solution.

**Inputs:**

- `re`: the Reynolds number. No unit. It must be a finite number greater than 0. Best range: 4000 to 100 million; roughness 0 to 0.05.
- `ed`: the relative roughness (roughness divided by diameter). No unit. It must be a finite number of 0 or more.

**Result:** The Darcy friction factor, a number with no unit, greater than 0.

**It fails when:** `re` or `ed` is not a finite number, `re` is 0 or less, or `ed` is less than 0 (error `InvalidInput`). It also fails when the formula gives no positive finite number (error `NoValue`).

**Method:** It uses the formula of Tsal (1989), written as one expression.

**Uncertain form:** `tsal_1989_u` takes a value and a std_dev for each input, in the order of the plain call. The near_limit warning shows when an input is within 2 std_dev of its limit (finite re > 0, ed >= 0). Corners and jumps (T1 A=0.018; Re or roughness can cross the same surface): near one the larger +/- is given with the near_limit warning, and at a jump that output is unavailable, with the reason.

**Sources:** tsal1989 (not read by us; taken from another work that was read); winning2013 (not read by us; taken from another work that was read); fluids (read by the authors of this library). How it works: [docs/methods/explicit_1984_2002.md#tsal_1989](../methods/explicit_1984_2002.md#tsal_1989)

### manadilli_1997

**In plain words:** Tells you the friction factor for swirling flow in a rough pipe, with the formula of Manadilli (1997). You need it when you want to compare this formula with others, or to repeat a published result.

**More detail:** The formula is 1/sqrt(fd) = -2 log10(ed/3.7 + 95/re^0.983 - 96.82/re). It has a single logarithm. The stated range is a Reynolds number from 5245 to 100 million and a relative roughness from 0 to 0.05. The lower limit is not 4000. On the points that the library uses to test it, the result stays within 2.3 % of the exact Colebrook value.

**How it fits:** [haaland](#haaland) is another single-logarithm formula. [romeo_2002](#romeo_2002) is a nested formula with a smaller error. [colebrook](#colebrook) is the exact equation.

**Inputs:**

- `re`: the Reynolds number. No unit. It must be a finite number greater than 0. Best range: 5245 to 100 million; roughness 0 to 0.05.
- `ed`: the relative roughness (roughness divided by diameter). No unit. It must be a finite number of 0 or more.

**Result:** The Darcy friction factor, a number with no unit, greater than 0.

**It fails when:** `re` or `ed` is not a finite number, `re` is 0 or less, or `ed` is less than 0 (error `InvalidInput`). It also fails when the formula gives no positive finite number (error `NoValue`).

**Method:** It uses the formula of Manadilli (1997), written as one expression.

**Uncertain form:** `manadilli_1997_u` takes a value and a std_dev for each input, in the order of the plain call. The near_limit warning shows when an input is within 2 std_dev of its limit (finite re > 0, ed >= 0). No corner or jump lies inside the valid range, so no output is unavailable.

**Sources:** manadilli1997 (not read by us; taken from another work that was read); winning2013 (not read by us; taken from another work that was read); fluids (read by the authors of this library). How it works: [docs/methods/explicit_1984_2002.md#manadilli_1997](../methods/explicit_1984_2002.md#manadilli_1997)

### romeo_2002

**In plain words:** Tells you the friction factor for swirling flow in a rough pipe, with the formula of Romeo (2002). You need it when you want to compare this formula with others, or to repeat a published result.

**More detail:** Romeo (2002) nests two logarithms. First comes I = (ed/7.7918)^0.9924 + (5.3326 / (208.815 + re))^0.9345. Then M = ed/3.827 - (4.567/re) log10(I). Last, 1/sqrt(fd) = -2 log10(ed/3.7065 - (5.0272/re) log10(M)). The stated range is a Reynolds number from 3000 to 150 million and a relative roughness from 0 to 0.05. On the points that the library uses to test it, the result stays within 0.17 % of the exact Colebrook value.

**How it fits:** [serghides_1](#serghides_1) is a multi-step formula with an even smaller error. [manadilli_1997](#manadilli_1997) is a single-logarithm formula. [colebrook](#colebrook) is the exact equation.

**Inputs:**

- `re`: the Reynolds number. No unit. It must be a finite number greater than 0. Best range: 3000 to 150 million; roughness 0 to 0.05.
- `ed`: the relative roughness (roughness divided by diameter). No unit. It must be a finite number of 0 or more.

**Result:** The Darcy friction factor, a number with no unit, greater than 0.

**It fails when:** `re` or `ed` is not a finite number, `re` is 0 or less, or `ed` is less than 0 (error `InvalidInput`). It also fails when the formula gives no positive finite number (error `NoValue`).

**Method:** It uses the formula of Romeo (2002), written as one expression.

**Uncertain form:** `romeo_2002_u` takes a value and a std_dev for each input, in the order of the plain call. The near_limit warning shows when an input is within 2 std_dev of its limit (finite re > 0, ed >= 0). No corner or jump lies inside the valid range, so no output is unavailable.

**Sources:** romeo2002 (not read by us; taken from another work that was read); winning2013 (not read by us; taken from another work that was read); fluids (read by the authors of this library). How it works: [docs/methods/explicit_1984_2002.md#romeo_2002](../methods/explicit_1984_2002.md#romeo_2002)

## Explicit formulas, 2006 to 2009

An explicit formula gives the friction factor in one step. It does not repeat any solving.

### sonnad_goudar_2006

**In plain words:** Tells you the friction factor for swirling flow in a rough pipe, with the formula of Sonnad and Goudar (2006). You need it when you want to compare this formula with others, or to repeat a published result.

**More detail:** With S = 0.1240 ed Re + ln(0.4587 Re), the formula is 1/sqrt(fd) = 0.8686 ln(0.4587 Re / S^(S/(S+1))). It uses natural logarithms. It is an explicit formula that approximates the Colebrook equation. The stated range is a Reynolds number from 4000 to 100 million and a relative roughness from 0.000001 to 0.05. On the points that the library uses to test it, the result stays within 1.1 % of the exact Colebrook value.

**How it fits:** [buzzelli_2008](#buzzelli_2008) is a formula with a smaller error. [colebrook](#colebrook) is the exact equation. [friction_factor_with](#friction_factor_with) can call this formula by name.

**Inputs:**

- `re`: the Reynolds number. No unit. It must be a finite number greater than 0. Best range: 4000 to 100 million; roughness 0.000001 to 0.05.
- `ed`: the relative roughness (roughness divided by diameter). No unit. It must be a finite number of 0 or more.

**Result:** The Darcy friction factor, a number with no unit, greater than 0.

**It fails when:** `re` or `ed` is not a finite number, `re` is 0 or less, or `ed` is less than 0 (error `InvalidInput`). It also fails when the formula gives no positive finite number (error `NoValue`).

**Method:** It uses the formula of Sonnad and Goudar (2006), written as one expression.

**Uncertain form:** `sonnad_goudar_2006_u` takes a value and a std_dev for each input, in the order of the plain call. The near_limit warning shows when an input is within 2 std_dev of its limit (finite re > 0, ed >= 0). No corner or jump lies inside the valid range, so no output is unavailable.

**Sources:** goudar2003 (not read by us; taken from another work that was read); winning2013 (not read by us; taken from another work that was read); fluids (read by the authors of this library). How it works: [docs/methods/explicit_2006_2009.md#sonnad_goudar_2006](../methods/explicit_2006_2009.md#sonnad_goudar_2006)

### rao_kumar_2007

**In plain words:** Tells you the friction factor for swirling flow in a rough pipe, with the formula of Rao and Kumar (2007). You need it when you want to compare this formula with others, or to repeat a published result.

**More detail:** The formula first works out beta = 1 - 0.55 exp(-0.33 ln(Re/6.5)^2) and then 1/sqrt(fd) = 2 log10((2 ed)^(-1) / (((0.444 + 0.135 Re) / Re) beta)). It is a fit to experimental data, so it does not follow the Colebrook equation closely: on the points that the library uses to test it, the difference can reach 98 %. Use it only to repeat that fit. A relative roughness of 0 gives no value (`NoValue`).

**How it fits:** For design values, use [colebrook](#colebrook) or [buzzelli_2008](#buzzelli_2008). [friction_factor_with](#friction_factor_with) can call this formula by name.

**Inputs:**

- `re`: the Reynolds number. No unit. It must be a finite number greater than 0. The author gave no range.
- `ed`: the relative roughness (roughness divided by diameter). No unit. It must be a finite number of 0 or more.

**Result:** The Darcy friction factor, a number with no unit, greater than 0.

**It fails when:** `re` or `ed` is not a finite number, `re` is 0 or less, or `ed` is less than 0 (error `InvalidInput`). It also fails when the formula gives no positive finite number (error `NoValue`).

**Method:** It uses the formula of Rao and Kumar (2007), written as one expression.

**Uncertain form:** `rao_kumar_2007_u` takes a value and a std_dev for each input, in the order of the plain call. The near_limit warning shows when an input is within 2 std_dev of its limit (finite re > 0, ed > 0). No corner or jump lies inside the valid range, so no output is unavailable.

**Sources:** rao2007 (not read by us; taken from another work that was read); winning2013 (not read by us; taken from another work that was read); fluids (read by the authors of this library). How it works: [docs/methods/explicit_2006_2009.md#rao_kumar_2007](../methods/explicit_2006_2009.md#rao_kumar_2007)

### buzzelli_2008

**In plain words:** Tells you the friction factor for swirling flow in a rough pipe, with the formula of Buzzelli (2008). You need it when you want to compare this formula with others, or to repeat a published result.

**More detail:** The formula works out B1 = (0.774 ln(Re) - 1.41) / (1 + 1.32 sqrt(ed)) and B2 = ed Re / 3.7 + 2.51 B1. Then 1/sqrt(fd) = B1 - (B1 + 2 log10(B2/Re)) / (1 + 2.18/B2). The author gave no range. On the points that the library uses to test it, the result stays within 0.011 % of the exact Colebrook value.

**How it fits:** [serghides_1](#serghides_1) is another close multi-step formula. [sonnad_goudar_2006](#sonnad_goudar_2006) uses natural logarithms and has a larger error. [colebrook](#colebrook) is the exact equation.

**Inputs:**

- `re`: the Reynolds number. No unit. It must be a finite number greater than 0. The author gave no range.
- `ed`: the relative roughness (roughness divided by diameter). No unit. It must be a finite number of 0 or more.

**Result:** The Darcy friction factor, a number with no unit, greater than 0.

**It fails when:** `re` or `ed` is not a finite number, `re` is 0 or less, or `ed` is less than 0 (error `InvalidInput`). It also fails when the formula gives no positive finite number (error `NoValue`).

**Method:** It uses the formula of Buzzelli (2008), written as one expression.

**Uncertain form:** `buzzelli_2008_u` takes a value and a std_dev for each input, in the order of the plain call. The near_limit warning shows when an input is within 2 std_dev of its limit (finite re > 0, ed >= 0). No corner or jump lies inside the valid range, so no output is unavailable.

**Sources:** buzzelli2008 (not read by us; taken from another work that was read); winning2013 (not read by us; taken from another work that was read); fluids (read by the authors of this library). How it works: [docs/methods/explicit_2006_2009.md#buzzelli_2008](../methods/explicit_2006_2009.md#buzzelli_2008)

### avci_karagoz_2009

**In plain words:** Tells you the friction factor for swirling flow in a rough pipe, with the formula of Avci and Karagoz (2009). You need it when you want to compare this formula with others, or to repeat a published result.

**More detail:** The formula is fd = 6.4 / (ln(Re) - ln(1 + 0.01 Re ed (1 + 10 sqrt(ed))))^2.4. It uses natural logarithms and a power of 2.4. The author gave no range. On the points that the library uses to test it, the result stays within 3.3 % of the exact Colebrook value. A very small Reynolds number with a relative roughness of 0 (for example `re <= 1`) gives no value.

**How it fits:** [buzzelli_2008](#buzzelli_2008) is a formula with a smaller error. [colebrook](#colebrook) is the exact equation. [friction_factor_with](#friction_factor_with) can call this formula by name.

**Inputs:**

- `re`: the Reynolds number. No unit. It must be a finite number greater than 0. The author gave no range.
- `ed`: the relative roughness (roughness divided by diameter). No unit. It must be a finite number of 0 or more.

**Result:** The Darcy friction factor, a number with no unit, greater than 0.

**It fails when:** `re` or `ed` is not a finite number, `re` is 0 or less, or `ed` is less than 0 (error `InvalidInput`). It also fails when the formula gives no positive finite number (error `NoValue`).

**Method:** It uses the formula of Avci and Karagoz (2009), written as one expression.

**Uncertain form:** `avci_karagoz_2009_u` takes a value and a std_dev for each input, in the order of the plain call. The near_limit warning shows when an input is within 2 std_dev of its limit (finite re > 0, ed >= 0). No corner or jump lies inside the valid range, so no output is unavailable.

**Sources:** avci2009 (not read by us; taken from another work that was read); winning2013 (not read by us; taken from another work that was read); fluids (read by the authors of this library). How it works: [docs/methods/explicit_2006_2009.md#avci_karagoz_2009](../methods/explicit_2006_2009.md#avci_karagoz_2009)

## Explicit formulas, 2010 to 2011

An explicit formula gives the friction factor in one step. It does not repeat any solving.

### papaevangelo_2010

**In plain words:** Tells you the friction factor for swirling flow in a rough pipe, with the formula of Papaevangelo (2010). You need it when you want to compare this formula with others, or to repeat a published result.

**More detail:** With q = 7 - log10(re) and a = log10(ed/3.615 + 7.366 / re^0.9142), the formula is fd = (0.2479 - 0.0000947 q^4) / a^2. Its stated range is narrow: a Reynolds number from 10000 to 10 million and a relative roughness from 0.00001 to 0.001. On the points that the library uses to test it inside that range, the result stays within 0.64 % of the exact Colebrook value. Outside the range, a smooth pipe or a very rough pipe is still evaluated, but it is not covered.

**How it fits:** Outside the range, use [fang_2011](#fang_2011) or [colebrook](#colebrook). [friction_factor_with](#friction_factor_with) can call this formula by name.

**Inputs:**

- `re`: the Reynolds number. No unit. It must be a finite number greater than 0. Best range: 10000 to 10 million; roughness 0.00001 to 0.001.
- `ed`: the relative roughness (roughness divided by diameter). No unit. It must be a finite number of 0 or more.

**Result:** The Darcy friction factor, a number with no unit, greater than 0.

**It fails when:** `re` or `ed` is not a finite number, `re` is 0 or less, or `ed` is less than 0 (error `InvalidInput`). It also fails when the formula gives no positive finite number (error `NoValue`).

**Method:** It uses the formula of Papaevangelo (2010), written as one expression.

**Uncertain form:** `papaevangelo_2010_u` takes a value and a std_dev for each input, in the order of the plain call. The near_limit warning shows when an input is within 2 std_dev of its limit (finite re > 0, ed >= 0). No corner or jump lies inside the valid range, so no output is unavailable.

**Sources:** papaevangelo2010 (not read by us; taken from another work that was read); winning2013 (not read by us; taken from another work that was read); fluids (read by the authors of this library). How it works: [docs/methods/explicit_2010_2011.md#papaevangelo_2010](../methods/explicit_2010_2011.md#papaevangelo_2010)

### brkic_2011_1

**In plain words:** Tells you the friction factor for swirling flow in a rough pipe, with the formula of Brkic (2011), first formula. You need it when you want to compare this formula with others, or to repeat a published result.

**More detail:** Brkic (2011) uses a helper value beta = ln(re / (1.816 ln(1.1 re / ln(1 + 1.1 re)))). The first formula is fd = [-2 log10(10^(-0.4343 beta) + ed/3.71)]^(-2). The author gave no range. On the points that the library uses to test it, the result stays within 3.8 % of the exact Colebrook value.

**How it fits:** [brkic_2011_2](#brkic_2011_2) uses the same beta in a different argument of the logarithm. [clamond](#clamond) is an iterative solution of the Colebrook equation. [colebrook](#colebrook) is the exact equation.

**Inputs:**

- `re`: the Reynolds number. No unit. It must be a finite number greater than 0. The author gave no range.
- `ed`: the relative roughness (roughness divided by diameter). No unit. It must be a finite number of 0 or more.

**Result:** The Darcy friction factor, a number with no unit, greater than 0.

**It fails when:** `re` or `ed` is not a finite number, `re` is 0 or less, or `ed` is less than 0 (error `InvalidInput`). It also fails when the formula gives no positive finite number (error `NoValue`).

**Method:** It uses the formula of Brkic (2011), first formula, written as one expression.

**Uncertain form:** `brkic_2011_1_u` takes a value and a std_dev for each input, in the order of the plain call. The near_limit warning shows when an input is within 2 std_dev of its limit (finite re > 0, ed >= 0). No corner or jump lies inside the valid range, so no output is unavailable.

**Sources:** brkic2011 (not read by us; taken from another work that was read); winning2013 (not read by us; taken from another work that was read); fluids (read by the authors of this library). How it works: [docs/methods/explicit_2010_2011.md#brkic_2011_1](../methods/explicit_2010_2011.md#brkic_2011_1)

### brkic_2011_2

**In plain words:** Tells you the friction factor for swirling flow in a rough pipe, with the formula of Brkic (2011), second formula. You need it when you want to compare this formula with others, or to repeat a published result.

**More detail:** Brkic (2011) uses a helper value beta = ln(re / (1.816 ln(1.1 re / ln(1 + 1.1 re)))). The second formula is fd = [-2 log10(2.18 beta/re + ed/3.71)]^(-2). The author gave no range. On the points that the library uses to test it, the result stays within 3.1 % of the exact Colebrook value.

**How it fits:** [brkic_2011_1](#brkic_2011_1) uses the same beta in a different argument of the logarithm. [clamond](#clamond) is an iterative solution of the Colebrook equation. [colebrook](#colebrook) is the exact equation.

**Inputs:**

- `re`: the Reynolds number. No unit. It must be a finite number greater than 0. The author gave no range.
- `ed`: the relative roughness (roughness divided by diameter). No unit. It must be a finite number of 0 or more.

**Result:** The Darcy friction factor, a number with no unit, greater than 0.

**It fails when:** `re` or `ed` is not a finite number, `re` is 0 or less, or `ed` is less than 0 (error `InvalidInput`). It also fails when the formula gives no positive finite number (error `NoValue`).

**Method:** It uses the formula of Brkic (2011), second formula, written as one expression.

**Uncertain form:** `brkic_2011_2_u` takes a value and a std_dev for each input, in the order of the plain call. The near_limit warning shows when an input is within 2 std_dev of its limit (finite re > 0, ed >= 0). No corner or jump lies inside the valid range, so no output is unavailable.

**Sources:** brkic2011 (not read by us; taken from another work that was read); winning2013 (not read by us; taken from another work that was read); fluids (read by the authors of this library). How it works: [docs/methods/explicit_2010_2011.md#brkic_2011_2](../methods/explicit_2010_2011.md#brkic_2011_2)

### fang_2011

**In plain words:** Tells you the friction factor for swirling flow in a rough pipe, with the formula of Fang (2011). You need it when you want to compare this formula with others, or to repeat a published result.

**More detail:** The formula is fd = 1.613 / ln(a)^2, with a = 0.234 ed^1.1007 - 60.525 / re^1.1105 + 56.291 / re^1.0712. The stated range is a Reynolds number from 3000 to 100 million and a relative roughness from 0 to 0.05. On the points that the library uses to test it, the result stays within 0.6 % of the exact Colebrook value.

**How it fits:** [papaevangelo_2010](#papaevangelo_2010) has a narrower stated range. [colebrook](#colebrook) is the exact equation. [friction_factor_with](#friction_factor_with) can call this formula by name.

**Inputs:**

- `re`: the Reynolds number. No unit. It must be a finite number greater than 0. Best range: 3000 to 100 million; roughness 0 to 0.05.
- `ed`: the relative roughness (roughness divided by diameter). No unit. It must be a finite number of 0 or more.

**Result:** The Darcy friction factor, a number with no unit, greater than 0.

**It fails when:** `re` or `ed` is not a finite number, `re` is 0 or less, or `ed` is less than 0 (error `InvalidInput`). It also fails when the formula gives no positive finite number (error `NoValue`).

**Method:** It uses the formula of Fang (2011), written as one expression.

**Uncertain form:** `fang_2011_u` takes a value and a std_dev for each input, in the order of the plain call. The near_limit warning shows when an input is within 2 std_dev of its limit (finite re > 0, ed >= 0). No corner or jump lies inside the valid range, so no output is unavailable.

**Sources:** fang2011 (not read by us; taken from another work that was read); winning2013 (not read by us; taken from another work that was read); fluids (read by the authors of this library). How it works: [docs/methods/explicit_2010_2011.md#fang_2011](../methods/explicit_2010_2011.md#fang_2011)

## Choosing a method

### friction_factor

**In plain words:** Tells you the friction factor when you do not care which formula is used. It uses the smooth-flow formula for slow flow and the Clamond solution for fast flow.

**More detail:** This is the function to start with. It checks both inputs. Below Reynolds number 2040 it gives the laminar result, 64 / re. From 2040 up it gives the result of [clamond](#clamond). For `re = 128` and `ed = 0` the result is exactly 0.5. The check of `ed` also happens in slow flow, where the roughness has no effect.

**How it fits:** It is the same as [friction_factor_with](#friction_factor_with) with the method `Clamond`. [one_phase_dp](#one_phase_dp) calls it for you. After it, you can call [darcy_weisbach](#darcy_weisbach) to get a pressure drop.

**Inputs:**

- `re`: the Reynolds number. No unit. It must be a finite number greater than 0.
- `ed`: the relative roughness (roughness divided by diameter). No unit. It must be a finite number of 0 or more.

**Result:** The Darcy friction factor, a number with no unit, greater than 0.

**It fails when:** `re` or `ed` is not a finite number, `re` is 0 or less, or `ed` is less than 0 (error `InvalidInput`). It also fails when the formula gives no positive finite number (error `NoValue`).

**Method:** It calls `friction_factor_with` with the method `Clamond`.

**Uncertain form:** `friction_factor_u` takes a value and a std_dev for each input, in the order of the plain call. The near_limit warning shows when an input is within 2 std_dev of its limit (finite re > 0, ed >= 0). Corners and jumps (D:Clamond Re=2040): near one the larger +/- is given with the near_limit warning, and at a jump that output is unavailable, with the reason.

**Sources:** avila2011 (not read by us; taken from another work that was read); fluids (read by the authors of this library). How it works: [docs/methods/dispatch.md#friction_factor](../methods/dispatch.md#friction_factor)

### friction_factor_with

**In plain words:** Tells you the friction factor with the method that you pick. Use it when you want to compare methods or to repeat the work of a book.

**More detail:** This function works like [friction_factor](#friction_factor), but you choose the method from the 34 values of `Method`. Below Reynolds number 2040 every method gives the laminar result, 64 / re, so you compare methods only in faster flow. The function checks both inputs even when the method does not use `ed`. Use it to compare formulas or to repeat a published calculation.

**How it fits:** [friction_factor](#friction_factor) is the same with the default method. [name](#name) gives the text name of a method. Each method is also a function of its own: for example [colebrook](#colebrook), [haaland](#haaland) or [moody](#moody).

**Inputs:**

- `method`: one value of `Method`, for example `Method::Moody`.
- `re`: the Reynolds number. No unit. It must be a finite number greater than 0.
- `ed`: the relative roughness (roughness divided by diameter). No unit. It must be a finite number of 0 or more. The function checks both inputs, even when the method does not use `ed`.

**Result:** The Darcy friction factor, a number with no unit, greater than 0. Below the Reynolds number 2040 every method gives the laminar value.

**It fails when:** `re` or `ed` is not a finite number, `re` is 0 or less, or `ed` is less than 0 (error `InvalidInput`). It also fails when the formula gives no positive finite number (error `NoValue`).

**Method:** It checks the inputs, uses the laminar formula below 2040, and calls the chosen function above it.

**Uncertain form:** `friction_factor_with_u` takes a value and a std_dev for each input, in the order of the plain call. The near_limit warning shows when an input is within 2 std_dev of its limit (finite re > 0, ed >= 0). Corners and jumps (D: every method at Re=2040; selected method's seams also apply): near one the larger +/- is given with the near_limit warning, and at a jump that output is unavailable, with the reason.

**Sources:** avila2011 (not read by us; taken from another work that was read); fluids (read by the authors of this library). How it works: [docs/methods/dispatch.md#friction_factor_with](../methods/dispatch.md#friction_factor_with)

### name

**In plain words:** Tells you the short text name of a method, for example for a menu or a report. You call it as `Method::name`.

**More detail:** Each of the 34 methods has a fixed name, which is the name of its function, for example `colebrook` or `swamee_jain_1976`. Use it for a menu, a table header or a report. The name is the same when the method falls back to laminar flow below Reynolds number 2040. `Method::Colebrook.name()` returns `"colebrook"`.

**How it fits:** Pass the same `Method` to [friction_factor_with](#friction_factor_with) to compute the value. [friction_factor](#friction_factor) uses the default method, `Clamond`.

**Inputs:**

- `self`: one value of `Method`. The list `Method::ALL` holds all 34 values.

**Result:** A fixed text, for example `moody`.

**It fails when:** It never fails.

**Method:** It returns a fixed name for each method.

`LAMINAR_TRANSITION_PIPE` is a constant, not a function. Its value is 2040. Below this Reynolds number the flow in a round pipe counts as laminar.

**Uncertain form:** none. `name` takes plain numbers only.

## Pressure drop

### darcy_weisbach

**In plain words:** Tells you how much pressure the fluid loses along a pipe, when you already know the friction factor and the speed.

**More detail:** The [Darcy-Weisbach equation](https://en.wikipedia.org/wiki/Darcy%E2%80%93Weisbach_equation) says that the [pressure drop](https://en.wikipedia.org/wiki/Pressure_drop) is the friction factor times (length / diameter) times (density times speed squared / 2). In words: a longer or narrower pipe costs more pressure, and a faster or denser fluid costs more pressure. The result is in pascals ([Pa](https://en.wikipedia.org/wiki/Pascal_%28unit%29)). A speed of 0 gives no positive result, so it is an error (`NoValue`). Example: `darcy_weisbach(0.02, 1.0, 0.1, 1000.0, 1.0)` gives about 100 Pa, the value 0.02 x (1 / 0.1) x 1000 / 2.

**How it fits:** Get the friction factor first with [friction_factor](#friction_factor) or [friction_factor_with](#friction_factor_with). If you only know the mass flow and the fluid, use [one_phase_dp](#one_phase_dp), which does all the steps.

**Inputs:**

- `fd`: the Darcy friction factor. No unit. It must be finite and greater than 0.
- `l`: the pipe length in m. It must be finite and greater than 0.
- `d`: the inside diameter in m. It must be finite and greater than 0.
- `rho`: the fluid density in kg/m3. It must be finite and greater than 0.
- `v`: the mean speed in m/s. It must be finite and 0 or more.

**Result:** The pressure drop in Pa, greater than 0.

**It fails when:** `fd`, `l`, `d` or `rho` is not finite or is 0 or less, or `v` is not finite or is less than 0 (error `InvalidInput`). It also fails when the result is not positive and finite, for example when `v` is 0 (error `NoValue`).

**Method:** It multiplies the friction factor, the length divided by the diameter, and half of the density times the speed squared.

**Uncertain form:** `darcy_weisbach_u` takes a value and a std_dev for each input, in the order of the plain call. The near_limit warning shows when an input is within 2 std_dev of its limit (finite fd,l,d,rho > 0, v >= 0). No corner or jump lies inside the valid range, so no output is unavailable.

**Sources:** crane2009 (not read by us; taken from another work that was read); fluids (read by the authors of this library). How it works: [docs/methods/pressure.md#darcy_weisbach](../methods/pressure.md#darcy_weisbach)

### one_phase_dp

**In plain words:** Tells you how much pressure a single liquid or gas loses along a round pipe, when you know how much flows and what the fluid is.

**More detail:** This function does the whole job for a round pipe with one liquid or gas in it. First it works out the mean speed, v = m / (pi/4 d^2 rho). Then it works out the Reynolds number, re = rho v d / mu, and the relative roughness, roughness / d. Next it gets the friction factor with [friction_factor](#friction_factor). Last it uses [darcy_weisbach](#darcy_weisbach). Example: `one_phase_dp(10.0, 1000.0, 1e-5, 0.1, 0.0, 1.0)` gives about 63.43 Pa (63.43447321097365 in the library's test).

**How it fits:** It calls [friction_factor](#friction_factor) and [darcy_weisbach](#darcy_weisbach) for you. Call those two yourself when you already know the friction factor or the speed. Note that `roughness` is in metres here, not divided by the diameter.

**Inputs:**

- `m`: the mass flow in kg/s. It must be finite and greater than 0.
- `rho`: the fluid density in kg/m3. It must be finite and greater than 0.
- `mu`: the dynamic viscosity in Pa s. It must be finite and greater than 0.
- `d`: the inside diameter in m. It must be finite and greater than 0.
- `roughness`: the wall roughness in m (not divided by the diameter). It must be finite and 0 or more. Use 0 for a smooth pipe.
- `l`: the pipe length in m. It must be finite and greater than 0.

**Result:** The pressure drop in Pa, greater than 0.

**It fails when:** An input is outside its range (error `InvalidInput`). It also fails when a value that the function works out, such as the speed, is not finite, or when the result is not positive and finite (error `NoValue`).

**Method:** It works out the speed and the Reynolds number, finds the friction factor with `friction_factor`, and then uses `darcy_weisbach`.

**Uncertain form:** `one_phase_dp_u` takes a value and a std_dev for each input, in the order of the plain call. The near_limit warning shows when an input is within 2 std_dev of its limit (finite m,rho,mu,d,l > 0, roughness >= 0). Corners and jumps (P1 derived Re=2040; default Clamond branch): near one the larger +/- is given with the near_limit warning, and at a jump that output is unavailable, with the reason.

**Sources:** crane2009 (not read by us; taken from another work that was read); fluids (read by the authors of this library). How it works: [docs/methods/pressure.md#one_phase_dp](../methods/pressure.md#one_phase_dp)

### pipe_pressure_drop

**In plain words:** Gives you the whole answer for a full straight round pipe in one call: speed, Reynolds number, friction factor, pressure drop, head loss and pumping power. This function is in Rust, C, WebAssembly and Python now.

**More detail:** You give the volume flow, the fluid and the pipe. The function works out the speed v = q / (pi d^2 / 4), the Reynolds number and the relative roughness. It gets the friction factor with [friction_factor](#friction_factor) and the pressure drop with [darcy_weisbach](#darcy_weisbach), and it adds the head loss, the pressure gradient and the hydraulic pumping power in one record. Example: `pipe_pressure_drop(0.005, 998.2, 1.002e-3, 0.08, 4.5e-5, 100.0, 9.80665)` gives a pressure drop of about 13098.2 Pa, a head loss of about 1.338 m and a turbulent regime. The pipe is straight and has no fittings, and the density is constant. Near the Reynolds number 2040 the real flow can be either regime. Common mistakes: the ratio roughness/diameter for the roughness, the kinematic viscosity for the dynamic viscosity, and mm for m.

**How it fits:** It does the steps of [one_phase_dp](#one_phase_dp) from a volume flow, and it gives more results. The pumping power is hydraulic: it has no pump efficiency.

**Inputs:**

- `volume_flow`: the volume flow in m3/s. It must be finite and greater than 0.
- `density`: the fluid density in kg/m3. It must be finite and greater than 0.
- `viscosity`: the dynamic viscosity in Pa s. It must be finite and greater than 0.
- `diameter`: the inside diameter in m. It must be finite and greater than 0.
- `roughness`: the absolute wall roughness in m. It must be finite, 0 or more, and less than the diameter.
- `length`: the pipe length in m. It must be finite and greater than 0.
- `gravity`: the gravity in m/s2. The library has no built-in value; give 9.80665 for standard gravity.

**Result:** A record with velocity (m/s), reynolds, relative_roughness, regime (laminar below 2040, else turbulent), friction_factor, pressure_drop (Pa), head_loss (m), pressure_gradient (Pa/m) and pumping_power (W).

**It fails when:** An input is outside its range (error `InvalidInput`, with the name of the first bad input in argument order), or a result is not finite (error `NoValue`).

**Method:** It uses `friction_factor` and `darcy_weisbach`. How it works: [docs/methods/whole_task.md#pipe_pressure_drop](../methods/whole_task.md#pipe_pressure_drop)

**Uncertain form:** `pipe_pressure_drop_u` takes one measured number for each input and gives each output with its uncertainty, from the slopes of the whole chain.

**Sources:** derived in this library. How it works: [docs/methods/whole_task.md#pipe_pressure_drop](../methods/whole_task.md#pipe_pressure_drop)

### pipe_pressure_drop_u

**In plain words:** Tells you the same result as [pipe_pressure_drop](#pipe_pressure_drop), for inputs that are measured numbers with an uncertainty, and gives the uncertainty of each result too. The values are the same as the plain call.

**More detail:** Each input is one measured number, in the order of the plain call. Each output is a function of the original inputs. Within 2 standard deviations of the Reynolds number 2040 the rule of [friction_factor_u](#friction_factor_u) for the seam applies.

**Sources:** same method as `pipe_pressure_drop`

### alshul_1952_propagate

**In plain words:** Tells you the same result as [alshul_1952_u](#alshul_1952_u), from arrays of values and standard deviations and an optional correlation matrix, and gives the gradient too.

**More detail:** The gradient holds the partial derivative of the result for every input, also for an exact input. A correlation matrix that is not symmetric, has a diagonal other than 1, or is not positive semidefinite is refused.

**Sources:** same method as `alshul_1952`

### alshul_1952_u

**In plain words:** Tells you the same result as [alshul_1952](#alshul_1952), for inputs that are measured numbers with an uncertainty, and gives the uncertainty of the result too. The value is the same as the plain call.

**More detail:** Each real input is one measured number (value and standard deviation), in the order of the plain call. The result has the value, the standard deviation and a warning. The warning near_limit shows when an input is within 2 standard deviations of the edge of its range. At a jump of the formula an output is unavailable, with a reason, and a function with one output gives an error.

**Sources:** same method as `alshul_1952`

### barr_1981_propagate

**In plain words:** Tells you the same result as [barr_1981_u](#barr_1981_u), from arrays of values and standard deviations and an optional correlation matrix, and gives the gradient too.

**More detail:** The gradient holds the partial derivative of the result for every input, also for an exact input. A correlation matrix that is not symmetric, has a diagonal other than 1, or is not positive semidefinite is refused.

**Sources:** same method as `barr_1981`

### barr_1981_u

**In plain words:** Tells you the same result as [barr_1981](#barr_1981), for inputs that are measured numbers with an uncertainty, and gives the uncertainty of the result too. The value is the same as the plain call.

**More detail:** Each real input is one measured number (value and standard deviation), in the order of the plain call. The result has the value, the standard deviation and a warning. The warning near_limit shows when an input is within 2 standard deviations of the edge of its range. At a jump of the formula an output is unavailable, with a reason, and a function with one output gives an error.

**Sources:** same method as `barr_1981`

### buzzelli_2008_propagate

**In plain words:** Tells you the same result as [buzzelli_2008_u](#buzzelli_2008_u), from arrays of values and standard deviations and an optional correlation matrix, and gives the gradient too.

**More detail:** The gradient holds the partial derivative of the result for every input, also for an exact input. A correlation matrix that is not symmetric, has a diagonal other than 1, or is not positive semidefinite is refused.

**Sources:** same method as `buzzelli_2008`

### buzzelli_2008_u

**In plain words:** Tells you the same result as [buzzelli_2008](#buzzelli_2008), for inputs that are measured numbers with an uncertainty, and gives the uncertainty of the result too. The value is the same as the plain call.

**More detail:** Each real input is one measured number (value and standard deviation), in the order of the plain call. The result has the value, the standard deviation and a warning. The warning near_limit shows when an input is within 2 standard deviations of the edge of its range. At a jump of the formula an output is unavailable, with a reason, and a function with one output gives an error.

**Sources:** same method as `buzzelli_2008`

### chen_1979_propagate

**In plain words:** Tells you the same result as [chen_1979_u](#chen_1979_u), from arrays of values and standard deviations and an optional correlation matrix, and gives the gradient too.

**More detail:** The gradient holds the partial derivative of the result for every input, also for an exact input. A correlation matrix that is not symmetric, has a diagonal other than 1, or is not positive semidefinite is refused.

**Sources:** same method as `chen_1979`

### chen_1979_u

**In plain words:** Tells you the same result as [chen_1979](#chen_1979), for inputs that are measured numbers with an uncertainty, and gives the uncertainty of the result too. The value is the same as the plain call.

**More detail:** Each real input is one measured number (value and standard deviation), in the order of the plain call. The result has the value, the standard deviation and a warning. The warning near_limit shows when an input is within 2 standard deviations of the edge of its range. At a jump of the formula an output is unavailable, with a reason, and a function with one output gives an error.

**Sources:** same method as `chen_1979`

### churchill_1973_propagate

**In plain words:** Tells you the same result as [churchill_1973_u](#churchill_1973_u), from arrays of values and standard deviations and an optional correlation matrix, and gives the gradient too.

**More detail:** The gradient holds the partial derivative of the result for every input, also for an exact input. A correlation matrix that is not symmetric, has a diagonal other than 1, or is not positive semidefinite is refused.

**Sources:** same method as `churchill_1973`

### churchill_1973_u

**In plain words:** Tells you the same result as [churchill_1973](#churchill_1973), for inputs that are measured numbers with an uncertainty, and gives the uncertainty of the result too. The value is the same as the plain call.

**More detail:** Each real input is one measured number (value and standard deviation), in the order of the plain call. The result has the value, the standard deviation and a warning. The warning near_limit shows when an input is within 2 standard deviations of the edge of its range. At a jump of the formula an output is unavailable, with a reason, and a function with one output gives an error.

**Sources:** same method as `churchill_1973`

### churchill_1977_propagate

**In plain words:** Tells you the same result as [churchill_1977_u](#churchill_1977_u), from arrays of values and standard deviations and an optional correlation matrix, and gives the gradient too.

**More detail:** The gradient holds the partial derivative of the result for every input, also for an exact input. A correlation matrix that is not symmetric, has a diagonal other than 1, or is not positive semidefinite is refused.

**Sources:** same method as `churchill_1977`

### churchill_1977_u

**In plain words:** Tells you the same result as [churchill_1977](#churchill_1977), for inputs that are measured numbers with an uncertainty, and gives the uncertainty of the result too. The value is the same as the plain call.

**More detail:** Each real input is one measured number (value and standard deviation), in the order of the plain call. The result has the value, the standard deviation and a warning. The warning near_limit shows when an input is within 2 standard deviations of the edge of its range. At a jump of the formula an output is unavailable, with a reason, and a function with one output gives an error.

**Sources:** same method as `churchill_1977`

### colebrook_propagate

**In plain words:** Tells you the same result as [colebrook_u](#colebrook_u), from arrays of values and standard deviations and an optional correlation matrix, and gives the gradient too.

**More detail:** The gradient holds the partial derivative of the result for every input, also for an exact input. A correlation matrix that is not symmetric, has a diagonal other than 1, or is not positive semidefinite is refused.

**Sources:** same method as `colebrook`

### colebrook_u

**In plain words:** Tells you the same result as [colebrook](#colebrook), for inputs that are measured numbers with an uncertainty, and gives the uncertainty of the result too. The value is the same as the plain call.

**More detail:** Each real input is one measured number (value and standard deviation), in the order of the plain call. The result has the value, the standard deviation and a warning. The warning near_limit shows when an input is within 2 standard deviations of the edge of its range. At a jump of the formula an output is unavailable, with a reason, and a function with one output gives an error.

**Sources:** same method as `colebrook`

### eck_1973_propagate

**In plain words:** Tells you the same result as [eck_1973_u](#eck_1973_u), from arrays of values and standard deviations and an optional correlation matrix, and gives the gradient too.

**More detail:** The gradient holds the partial derivative of the result for every input, also for an exact input. A correlation matrix that is not symmetric, has a diagonal other than 1, or is not positive semidefinite is refused.

**Sources:** same method as `eck_1973`

### eck_1973_u

**In plain words:** Tells you the same result as [eck_1973](#eck_1973), for inputs that are measured numbers with an uncertainty, and gives the uncertainty of the result too. The value is the same as the plain call.

**More detail:** Each real input is one measured number (value and standard deviation), in the order of the plain call. The result has the value, the standard deviation and a warning. The warning near_limit shows when an input is within 2 standard deviations of the edge of its range. At a jump of the formula an output is unavailable, with a reason, and a function with one output gives an error.

**Sources:** same method as `eck_1973`

### haaland_propagate

**In plain words:** Tells you the same result as [haaland_u](#haaland_u), from arrays of values and standard deviations and an optional correlation matrix, and gives the gradient too.

**More detail:** The gradient holds the partial derivative of the result for every input, also for an exact input. A correlation matrix that is not symmetric, has a diagonal other than 1, or is not positive semidefinite is refused.

**Sources:** same method as `haaland`

### haaland_u

**In plain words:** Tells you the same result as [haaland](#haaland), for inputs that are measured numbers with an uncertainty, and gives the uncertainty of the result too. The value is the same as the plain call.

**More detail:** Each real input is one measured number (value and standard deviation), in the order of the plain call. The result has the value, the standard deviation and a warning. The warning near_limit shows when an input is within 2 standard deviations of the edge of its range. At a jump of the formula an output is unavailable, with a reason, and a function with one output gives an error.

**Sources:** same method as `haaland`

### jain_1976_propagate

**In plain words:** Tells you the same result as [jain_1976_u](#jain_1976_u), from arrays of values and standard deviations and an optional correlation matrix, and gives the gradient too.

**More detail:** The gradient holds the partial derivative of the result for every input, also for an exact input. A correlation matrix that is not symmetric, has a diagonal other than 1, or is not positive semidefinite is refused.

**Sources:** same method as `jain_1976`

### jain_1976_u

**In plain words:** Tells you the same result as [jain_1976](#jain_1976), for inputs that are measured numbers with an uncertainty, and gives the uncertainty of the result too. The value is the same as the plain call.

**More detail:** Each real input is one measured number (value and standard deviation), in the order of the plain call. The result has the value, the standard deviation and a warning. The warning near_limit shows when an input is within 2 standard deviations of the edge of its range. At a jump of the formula an output is unavailable, with a reason, and a function with one output gives an error.

**Sources:** same method as `jain_1976`

### manadilli_1997_propagate

**In plain words:** Tells you the same result as [manadilli_1997_u](#manadilli_1997_u), from arrays of values and standard deviations and an optional correlation matrix, and gives the gradient too.

**More detail:** The gradient holds the partial derivative of the result for every input, also for an exact input. A correlation matrix that is not symmetric, has a diagonal other than 1, or is not positive semidefinite is refused.

**Sources:** same method as `manadilli_1997`

### manadilli_1997_u

**In plain words:** Tells you the same result as [manadilli_1997](#manadilli_1997), for inputs that are measured numbers with an uncertainty, and gives the uncertainty of the result too. The value is the same as the plain call.

**More detail:** Each real input is one measured number (value and standard deviation), in the order of the plain call. The result has the value, the standard deviation and a warning. The warning near_limit shows when an input is within 2 standard deviations of the edge of its range. At a jump of the formula an output is unavailable, with a reason, and a function with one output gives an error.

**Sources:** same method as `manadilli_1997`

### moody_propagate

**In plain words:** Tells you the same result as [moody_u](#moody_u), from arrays of values and standard deviations and an optional correlation matrix, and gives the gradient too.

**More detail:** The gradient holds the partial derivative of the result for every input, also for an exact input. A correlation matrix that is not symmetric, has a diagonal other than 1, or is not positive semidefinite is refused.

**Sources:** same method as `moody`

### moody_u

**In plain words:** Tells you the same result as [moody](#moody), for inputs that are measured numbers with an uncertainty, and gives the uncertainty of the result too. The value is the same as the plain call.

**More detail:** Each real input is one measured number (value and standard deviation), in the order of the plain call. The result has the value, the standard deviation and a warning. The warning near_limit shows when an input is within 2 standard deviations of the edge of its range. At a jump of the formula an output is unavailable, with a reason, and a function with one output gives an error.

**Sources:** same method as `moody`

### rao_kumar_2007_propagate

**In plain words:** Tells you the same result as [rao_kumar_2007_u](#rao_kumar_2007_u), from arrays of values and standard deviations and an optional correlation matrix, and gives the gradient too.

**More detail:** The gradient holds the partial derivative of the result for every input, also for an exact input. A correlation matrix that is not symmetric, has a diagonal other than 1, or is not positive semidefinite is refused.

**Sources:** same method as `rao_kumar_2007`

### rao_kumar_2007_u

**In plain words:** Tells you the same result as [rao_kumar_2007](#rao_kumar_2007), for inputs that are measured numbers with an uncertainty, and gives the uncertainty of the result too. The value is the same as the plain call.

**More detail:** Each real input is one measured number (value and standard deviation), in the order of the plain call. The result has the value, the standard deviation and a warning. The warning near_limit shows when an input is within 2 standard deviations of the edge of its range. At a jump of the formula an output is unavailable, with a reason, and a function with one output gives an error.

**Sources:** same method as `rao_kumar_2007`

### romeo_2002_propagate

**In plain words:** Tells you the same result as [romeo_2002_u](#romeo_2002_u), from arrays of values and standard deviations and an optional correlation matrix, and gives the gradient too.

**More detail:** The gradient holds the partial derivative of the result for every input, also for an exact input. A correlation matrix that is not symmetric, has a diagonal other than 1, or is not positive semidefinite is refused.

**Sources:** same method as `romeo_2002`

### romeo_2002_u

**In plain words:** Tells you the same result as [romeo_2002](#romeo_2002), for inputs that are measured numbers with an uncertainty, and gives the uncertainty of the result too. The value is the same as the plain call.

**More detail:** Each real input is one measured number (value and standard deviation), in the order of the plain call. The result has the value, the standard deviation and a warning. The warning near_limit shows when an input is within 2 standard deviations of the edge of its range. At a jump of the formula an output is unavailable, with a reason, and a function with one output gives an error.

**Sources:** same method as `romeo_2002`

### round_1980_propagate

**In plain words:** Tells you the same result as [round_1980_u](#round_1980_u), from arrays of values and standard deviations and an optional correlation matrix, and gives the gradient too.

**More detail:** The gradient holds the partial derivative of the result for every input, also for an exact input. A correlation matrix that is not symmetric, has a diagonal other than 1, or is not positive semidefinite is refused.

**Sources:** same method as `round_1980`

### round_1980_u

**In plain words:** Tells you the same result as [round_1980](#round_1980), for inputs that are measured numbers with an uncertainty, and gives the uncertainty of the result too. The value is the same as the plain call.

**More detail:** Each real input is one measured number (value and standard deviation), in the order of the plain call. The result has the value, the standard deviation and a warning. The warning near_limit shows when an input is within 2 standard deviations of the edge of its range. At a jump of the formula an output is unavailable, with a reason, and a function with one output gives an error.

**Sources:** same method as `round_1980`

### serghides_1_propagate

**In plain words:** Tells you the same result as [serghides_1_u](#serghides_1_u), from arrays of values and standard deviations and an optional correlation matrix, and gives the gradient too.

**More detail:** The gradient holds the partial derivative of the result for every input, also for an exact input. A correlation matrix that is not symmetric, has a diagonal other than 1, or is not positive semidefinite is refused.

**Sources:** same method as `serghides_1`

### serghides_1_u

**In plain words:** Tells you the same result as [serghides_1](#serghides_1), for inputs that are measured numbers with an uncertainty, and gives the uncertainty of the result too. The value is the same as the plain call.

**More detail:** Each real input is one measured number (value and standard deviation), in the order of the plain call. The result has the value, the standard deviation and a warning. The warning near_limit shows when an input is within 2 standard deviations of the edge of its range. At a jump of the formula an output is unavailable, with a reason, and a function with one output gives an error.

**Sources:** same method as `serghides_1`

### serghides_2_propagate

**In plain words:** Tells you the same result as [serghides_2_u](#serghides_2_u), from arrays of values and standard deviations and an optional correlation matrix, and gives the gradient too.

**More detail:** The gradient holds the partial derivative of the result for every input, also for an exact input. A correlation matrix that is not symmetric, has a diagonal other than 1, or is not positive semidefinite is refused.

**Sources:** same method as `serghides_2`

### serghides_2_u

**In plain words:** Tells you the same result as [serghides_2](#serghides_2), for inputs that are measured numbers with an uncertainty, and gives the uncertainty of the result too. The value is the same as the plain call.

**More detail:** Each real input is one measured number (value and standard deviation), in the order of the plain call. The result has the value, the standard deviation and a warning. The warning near_limit shows when an input is within 2 standard deviations of the edge of its range. At a jump of the formula an output is unavailable, with a reason, and a function with one output gives an error.

**Sources:** same method as `serghides_2`

### shacham_1980_propagate

**In plain words:** Tells you the same result as [shacham_1980_u](#shacham_1980_u), from arrays of values and standard deviations and an optional correlation matrix, and gives the gradient too.

**More detail:** The gradient holds the partial derivative of the result for every input, also for an exact input. A correlation matrix that is not symmetric, has a diagonal other than 1, or is not positive semidefinite is refused.

**Sources:** same method as `shacham_1980`

### shacham_1980_u

**In plain words:** Tells you the same result as [shacham_1980](#shacham_1980), for inputs that are measured numbers with an uncertainty, and gives the uncertainty of the result too. The value is the same as the plain call.

**More detail:** Each real input is one measured number (value and standard deviation), in the order of the plain call. The result has the value, the standard deviation and a warning. The warning near_limit shows when an input is within 2 standard deviations of the edge of its range. At a jump of the formula an output is unavailable, with a reason, and a function with one output gives an error.

**Sources:** same method as `shacham_1980`

### sonnad_goudar_2006_propagate

**In plain words:** Tells you the same result as [sonnad_goudar_2006_u](#sonnad_goudar_2006_u), from arrays of values and standard deviations and an optional correlation matrix, and gives the gradient too.

**More detail:** The gradient holds the partial derivative of the result for every input, also for an exact input. A correlation matrix that is not symmetric, has a diagonal other than 1, or is not positive semidefinite is refused.

**Sources:** same method as `sonnad_goudar_2006`

### sonnad_goudar_2006_u

**In plain words:** Tells you the same result as [sonnad_goudar_2006](#sonnad_goudar_2006), for inputs that are measured numbers with an uncertainty, and gives the uncertainty of the result too. The value is the same as the plain call.

**More detail:** Each real input is one measured number (value and standard deviation), in the order of the plain call. The result has the value, the standard deviation and a warning. The warning near_limit shows when an input is within 2 standard deviations of the edge of its range. At a jump of the formula an output is unavailable, with a reason, and a function with one output gives an error.

**Sources:** same method as `sonnad_goudar_2006`

### swamee_jain_1976_propagate

**In plain words:** Tells you the same result as [swamee_jain_1976_u](#swamee_jain_1976_u), from arrays of values and standard deviations and an optional correlation matrix, and gives the gradient too.

**More detail:** The gradient holds the partial derivative of the result for every input, also for an exact input. A correlation matrix that is not symmetric, has a diagonal other than 1, or is not positive semidefinite is refused.

**Sources:** same method as `swamee_jain_1976`

### swamee_jain_1976_u

**In plain words:** Tells you the same result as [swamee_jain_1976](#swamee_jain_1976), for inputs that are measured numbers with an uncertainty, and gives the uncertainty of the result too. The value is the same as the plain call.

**More detail:** Each real input is one measured number (value and standard deviation), in the order of the plain call. The result has the value, the standard deviation and a warning. The warning near_limit shows when an input is within 2 standard deviations of the edge of its range. At a jump of the formula an output is unavailable, with a reason, and a function with one output gives an error.

**Sources:** same method as `swamee_jain_1976`

### tsal_1989_propagate

**In plain words:** Tells you the same result as [tsal_1989_u](#tsal_1989_u), from arrays of values and standard deviations and an optional correlation matrix, and gives the gradient too.

**More detail:** The gradient holds the partial derivative of the result for every input, also for an exact input. A correlation matrix that is not symmetric, has a diagonal other than 1, or is not positive semidefinite is refused.

**Sources:** same method as `tsal_1989`

### tsal_1989_u

**In plain words:** Tells you the same result as [tsal_1989](#tsal_1989), for inputs that are measured numbers with an uncertainty, and gives the uncertainty of the result too. The value is the same as the plain call.

**More detail:** Each real input is one measured number (value and standard deviation), in the order of the plain call. The result has the value, the standard deviation and a warning. The warning near_limit shows when an input is within 2 standard deviations of the edge of its range. At a jump of the formula an output is unavailable, with a reason, and a function with one output gives an error.

**Sources:** same method as `tsal_1989`

### wood_1966_propagate

**In plain words:** Tells you the same result as [wood_1966_u](#wood_1966_u), from arrays of values and standard deviations and an optional correlation matrix, and gives the gradient too.

**More detail:** The gradient holds the partial derivative of the result for every input, also for an exact input. A correlation matrix that is not symmetric, has a diagonal other than 1, or is not positive semidefinite is refused.

**Sources:** same method as `wood_1966`

### wood_1966_u

**In plain words:** Tells you the same result as [wood_1966](#wood_1966), for inputs that are measured numbers with an uncertainty, and gives the uncertainty of the result too. The value is the same as the plain call.

**More detail:** Each real input is one measured number (value and standard deviation), in the order of the plain call. The result has the value, the standard deviation and a warning. The warning near_limit shows when an input is within 2 standard deviations of the edge of its range. At a jump of the formula an output is unavailable, with a reason, and a function with one output gives an error.

**Sources:** same method as `wood_1966`

### zigrang_sylvester_1_propagate

**In plain words:** Tells you the same result as [zigrang_sylvester_1_u](#zigrang_sylvester_1_u), from arrays of values and standard deviations and an optional correlation matrix, and gives the gradient too.

**More detail:** The gradient holds the partial derivative of the result for every input, also for an exact input. A correlation matrix that is not symmetric, has a diagonal other than 1, or is not positive semidefinite is refused.

**Sources:** same method as `zigrang_sylvester_1`

### zigrang_sylvester_1_u

**In plain words:** Tells you the same result as [zigrang_sylvester_1](#zigrang_sylvester_1), for inputs that are measured numbers with an uncertainty, and gives the uncertainty of the result too. The value is the same as the plain call.

**More detail:** Each real input is one measured number (value and standard deviation), in the order of the plain call. The result has the value, the standard deviation and a warning. The warning near_limit shows when an input is within 2 standard deviations of the edge of its range. At a jump of the formula an output is unavailable, with a reason, and a function with one output gives an error.

**Sources:** same method as `zigrang_sylvester_1`

### zigrang_sylvester_2_propagate

**In plain words:** Tells you the same result as [zigrang_sylvester_2_u](#zigrang_sylvester_2_u), from arrays of values and standard deviations and an optional correlation matrix, and gives the gradient too.

**More detail:** The gradient holds the partial derivative of the result for every input, also for an exact input. A correlation matrix that is not symmetric, has a diagonal other than 1, or is not positive semidefinite is refused.

**Sources:** same method as `zigrang_sylvester_2`

### zigrang_sylvester_2_u

**In plain words:** Tells you the same result as [zigrang_sylvester_2](#zigrang_sylvester_2), for inputs that are measured numbers with an uncertainty, and gives the uncertainty of the result too. The value is the same as the plain call.

**More detail:** Each real input is one measured number (value and standard deviation), in the order of the plain call. The result has the value, the standard deviation and a warning. The warning near_limit shows when an input is within 2 standard deviations of the edge of its range. At a jump of the formula an output is unavailable, with a reason, and a function with one output gives an error.

**Sources:** same method as `zigrang_sylvester_2`

### avci_karagoz_2009_propagate

**In plain words:** Tells you the same result as [avci_karagoz_2009_u](#avci_karagoz_2009_u), from arrays of values and standard deviations and an optional correlation matrix, and gives the gradient too.

**More detail:** The gradient holds the partial derivative of the result for every input, also for an exact input. A correlation matrix that is not symmetric, has a diagonal other than 1, or is not positive semidefinite is refused.

**Sources:** same method as `avci_karagoz_2009`

### avci_karagoz_2009_u

**In plain words:** Tells you the same result as [avci_karagoz_2009](#avci_karagoz_2009), for inputs that are measured numbers with an uncertainty, and gives the uncertainty of the result too. The value is the same as the plain call.

**More detail:** Each real input is one measured number (value and standard deviation), in the order of the plain call. The result has the value, the standard deviation and a warning. The warning near_limit shows when an input is within 2 standard deviations of the edge of its range. At a jump of the formula an output is unavailable, with a reason, and a function with one output gives an error.

**Sources:** same method as `avci_karagoz_2009`

### blasius_propagate

**In plain words:** Tells you the same result as [blasius_u](#blasius_u), from arrays of values and standard deviations and an optional correlation matrix, and gives the gradient too.

**More detail:** The gradient holds the partial derivative of the result for every input, also for an exact input. A correlation matrix that is not symmetric, has a diagonal other than 1, or is not positive semidefinite is refused. It has no jump. The warning near_limit shows when re is within 2 standard deviations of 0.

**Sources:** same method as `blasius`

### blasius_u

**In plain words:** Tells you the same result as [blasius](#blasius), for inputs that are measured numbers with an uncertainty, and gives the uncertainty of the result too. The value is the same as the plain call.

**More detail:** Each real input is one measured number (value and standard deviation), in the order of the plain call. The result has the value, the standard deviation and a warning. The warning near_limit shows when an input is within 2 standard deviations of the edge of its range. At a jump of the formula an output is unavailable, with a reason, and a function with one output gives an error. It has no jump. The warning near_limit shows when re is within 2 standard deviations of 0.

**Sources:** same method as `blasius`

### brkic_2011_1_propagate

**In plain words:** Tells you the same result as [brkic_2011_1_u](#brkic_2011_1_u), from arrays of values and standard deviations and an optional correlation matrix, and gives the gradient too.

**More detail:** The gradient holds the partial derivative of the result for every input, also for an exact input. A correlation matrix that is not symmetric, has a diagonal other than 1, or is not positive semidefinite is refused.

**Sources:** same method as `brkic_2011_1`

### brkic_2011_1_u

**In plain words:** Tells you the same result as [brkic_2011_1](#brkic_2011_1), for inputs that are measured numbers with an uncertainty, and gives the uncertainty of the result too. The value is the same as the plain call.

**More detail:** Each real input is one measured number (value and standard deviation), in the order of the plain call. The result has the value, the standard deviation and a warning. The warning near_limit shows when an input is within 2 standard deviations of the edge of its range. At a jump of the formula an output is unavailable, with a reason, and a function with one output gives an error.

**Sources:** same method as `brkic_2011_1`

### brkic_2011_2_propagate

**In plain words:** Tells you the same result as [brkic_2011_2_u](#brkic_2011_2_u), from arrays of values and standard deviations and an optional correlation matrix, and gives the gradient too.

**More detail:** The gradient holds the partial derivative of the result for every input, also for an exact input. A correlation matrix that is not symmetric, has a diagonal other than 1, or is not positive semidefinite is refused.

**Sources:** same method as `brkic_2011_2`

### brkic_2011_2_u

**In plain words:** Tells you the same result as [brkic_2011_2](#brkic_2011_2), for inputs that are measured numbers with an uncertainty, and gives the uncertainty of the result too. The value is the same as the plain call.

**More detail:** Each real input is one measured number (value and standard deviation), in the order of the plain call. The result has the value, the standard deviation and a warning. The warning near_limit shows when an input is within 2 standard deviations of the edge of its range. At a jump of the formula an output is unavailable, with a reason, and a function with one output gives an error.

**Sources:** same method as `brkic_2011_2`

### clamond_propagate

**In plain words:** Tells you the same result as [clamond_u](#clamond_u), from arrays of values and standard deviations and an optional correlation matrix, and gives the gradient too.

**More detail:** The gradient holds the partial derivative of the result for every input, also for an exact input. A correlation matrix that is not symmetric, has a diagonal other than 1, or is not positive semidefinite is refused. It has no jump. The slope is the implicit derivative of the Colebrook equation that the function approximates.

**Sources:** same method as `clamond`

### clamond_u

**In plain words:** Tells you the same result as [clamond](#clamond), for inputs that are measured numbers with an uncertainty, and gives the uncertainty of the result too. The value is the same as the plain call.

**More detail:** Each real input is one measured number (value and standard deviation), in the order of the plain call. The result has the value, the standard deviation and a warning. The warning near_limit shows when an input is within 2 standard deviations of the edge of its range. At a jump of the formula an output is unavailable, with a reason, and a function with one output gives an error. It has no jump. The slope is the implicit derivative of the Colebrook equation that the function approximates.

**Sources:** same method as `clamond`

### darcy_weisbach_propagate

**In plain words:** Tells you the same result as [darcy_weisbach_u](#darcy_weisbach_u), from arrays of values and standard deviations and an optional correlation matrix, and gives the gradient too.

**More detail:** The gradient holds the partial derivative of the result for every input, also for an exact input. A correlation matrix that is not symmetric, has a diagonal other than 1, or is not positive semidefinite is refused.

**Sources:** same method as `darcy_weisbach`

### darcy_weisbach_u

**In plain words:** Tells you the same result as [darcy_weisbach](#darcy_weisbach), for inputs that are measured numbers with an uncertainty, and gives the uncertainty of the result too. The value is the same as the plain call.

**More detail:** Each real input is one measured number (value and standard deviation), in the order of the plain call. The result has the value, the standard deviation and a warning. The warning near_limit shows when an input is within 2 standard deviations of the edge of its range. At a jump of the formula an output is unavailable, with a reason, and a function with one output gives an error.

**Sources:** same method as `darcy_weisbach`

### fang_2011_propagate

**In plain words:** Tells you the same result as [fang_2011_u](#fang_2011_u), from arrays of values and standard deviations and an optional correlation matrix, and gives the gradient too.

**More detail:** The gradient holds the partial derivative of the result for every input, also for an exact input. A correlation matrix that is not symmetric, has a diagonal other than 1, or is not positive semidefinite is refused.

**Sources:** same method as `fang_2011`

### fang_2011_u

**In plain words:** Tells you the same result as [fang_2011](#fang_2011), for inputs that are measured numbers with an uncertainty, and gives the uncertainty of the result too. The value is the same as the plain call.

**More detail:** Each real input is one measured number (value and standard deviation), in the order of the plain call. The result has the value, the standard deviation and a warning. The warning near_limit shows when an input is within 2 standard deviations of the edge of its range. At a jump of the formula an output is unavailable, with a reason, and a function with one output gives an error.

**Sources:** same method as `fang_2011`

### friction_factor_propagate

**In plain words:** Tells you the same result as [friction_factor_u](#friction_factor_u), from arrays of values and standard deviations and an optional correlation matrix, and gives the gradient too.

**More detail:** The gradient holds the partial derivative of the result for every input, also for an exact input. A correlation matrix that is not symmetric, has a diagonal other than 1, or is not positive semidefinite is refused. Within 2 standard deviations of Re = 2040 the formula changes from laminar to turbulent. This is a jump for the default method, so the output is unavailable and the call gives an error.

**Sources:** same method as `friction_factor`

### friction_factor_u

**In plain words:** Tells you the same result as [friction_factor](#friction_factor), for inputs that are measured numbers with an uncertainty, and gives the uncertainty of the result too. The value is the same as the plain call.

**More detail:** Each real input is one measured number (value and standard deviation), in the order of the plain call. The result has the value, the standard deviation and a warning. The warning near_limit shows when an input is within 2 standard deviations of the edge of its range. At a jump of the formula an output is unavailable, with a reason, and a function with one output gives an error. Within 2 standard deviations of Re = 2040 the formula changes from laminar to turbulent. This is a jump for the default method, so the output is unavailable and the call gives an error.

**Sources:** same method as `friction_factor`

### friction_factor_with_propagate

**In plain words:** Tells you the same result as [friction_factor_with_u](#friction_factor_with_u), from arrays of values and standard deviations and an optional correlation matrix, and gives the gradient too.

**More detail:** The gradient holds the partial derivative of the result for every input, also for an exact input. A correlation matrix that is not symmetric, has a diagonal other than 1, or is not positive semidefinite is refused. Within 2 standard deviations of Re = 2040 the formula changes from laminar to turbulent. At a corner (the laminar method) the result has the warning near_limit; at a jump the output is unavailable and the call gives an error. The jumps of the chosen method also apply.

**Sources:** same method as `friction_factor_with`

### friction_factor_with_u

**In plain words:** Tells you the same result as [friction_factor_with](#friction_factor_with), for inputs that are measured numbers with an uncertainty, and gives the uncertainty of the result too. The value is the same as the plain call.

**More detail:** Each real input is one measured number (value and standard deviation), in the order of the plain call. The result has the value, the standard deviation and a warning. The warning near_limit shows when an input is within 2 standard deviations of the edge of its range. At a jump of the formula an output is unavailable, with a reason, and a function with one output gives an error. Within 2 standard deviations of Re = 2040 the formula changes from laminar to turbulent. At a corner (the laminar method) the result has the warning near_limit; at a jump the output is unavailable and the call gives an error. The jumps of the chosen method also apply.

**Sources:** same method as `friction_factor_with`

### laminar_propagate

**In plain words:** Tells you the same result as [laminar_u](#laminar_u), from arrays of values and standard deviations and an optional correlation matrix, and gives the gradient too.

**More detail:** The gradient holds the partial derivative of the result for every input, also for an exact input. A correlation matrix that is not symmetric, has a diagonal other than 1, or is not positive semidefinite is refused. It has no jump. The warning near_limit shows when re is within 2 standard deviations of 0.

**Sources:** same method as `laminar`

### laminar_u

**In plain words:** Tells you the same result as [laminar](#laminar), for inputs that are measured numbers with an uncertainty, and gives the uncertainty of the result too. The value is the same as the plain call.

**More detail:** Each real input is one measured number (value and standard deviation), in the order of the plain call. The result has the value, the standard deviation and a warning. The warning near_limit shows when an input is within 2 standard deviations of the edge of its range. At a jump of the formula an output is unavailable, with a reason, and a function with one output gives an error. It has no jump. The warning near_limit shows when re is within 2 standard deviations of 0.

**Sources:** same method as `laminar`

### one_phase_dp_propagate

**In plain words:** Tells you the same result as [one_phase_dp_u](#one_phase_dp_u), from arrays of values and standard deviations and an optional correlation matrix, and gives the gradient too.

**More detail:** The gradient holds the partial derivative of the result for every input, also for an exact input. A correlation matrix that is not symmetric, has a diagonal other than 1, or is not positive semidefinite is refused. Where the Reynolds number that the function derives is within 2 standard deviations of 2040, the formula changes from laminar to turbulent. At a jump the output is unavailable and the call gives an error.

**Sources:** same method as `one_phase_dp`

### one_phase_dp_u

**In plain words:** Tells you the same result as [one_phase_dp](#one_phase_dp), for inputs that are measured numbers with an uncertainty, and gives the uncertainty of the result too. The value is the same as the plain call.

**More detail:** Each real input is one measured number (value and standard deviation), in the order of the plain call. The result has the value, the standard deviation and a warning. The warning near_limit shows when an input is within 2 standard deviations of the edge of its range. At a jump of the formula an output is unavailable, with a reason, and a function with one output gives an error. Where the Reynolds number that the function derives is within 2 standard deviations of 2040, the formula changes from laminar to turbulent. At a jump the output is unavailable and the call gives an error.

**Sources:** same method as `one_phase_dp`

### papaevangelo_2010_propagate

**In plain words:** Tells you the same result as [papaevangelo_2010_u](#papaevangelo_2010_u), from arrays of values and standard deviations and an optional correlation matrix, and gives the gradient too.

**More detail:** The gradient holds the partial derivative of the result for every input, also for an exact input. A correlation matrix that is not symmetric, has a diagonal other than 1, or is not positive semidefinite is refused.

**Sources:** same method as `papaevangelo_2010`

### papaevangelo_2010_u

**In plain words:** Tells you the same result as [papaevangelo_2010](#papaevangelo_2010), for inputs that are measured numbers with an uncertainty, and gives the uncertainty of the result too. The value is the same as the plain call.

**More detail:** Each real input is one measured number (value and standard deviation), in the order of the plain call. The result has the value, the standard deviation and a warning. The warning near_limit shows when an input is within 2 standard deviations of the edge of its range. At a jump of the formula an output is unavailable, with a reason, and a function with one output gives an error.

**Sources:** same method as `papaevangelo_2010`

### prandtl_von_karman_nikuradse_propagate

**In plain words:** Tells you the same result as [prandtl_von_karman_nikuradse_u](#prandtl_von_karman_nikuradse_u), from arrays of values and standard deviations and an optional correlation matrix, and gives the gradient too.

**More detail:** The gradient holds the partial derivative of the result for every input, also for an exact input. A correlation matrix that is not symmetric, has a diagonal other than 1, or is not positive semidefinite is refused. It has no jump. The slope comes from the implicit derivative of the equation that the function solves.

**Sources:** same method as `prandtl_von_karman_nikuradse`

### prandtl_von_karman_nikuradse_u

**In plain words:** Tells you the same result as [prandtl_von_karman_nikuradse](#prandtl_von_karman_nikuradse), for inputs that are measured numbers with an uncertainty, and gives the uncertainty of the result too. The value is the same as the plain call.

**More detail:** Each real input is one measured number (value and standard deviation), in the order of the plain call. The result has the value, the standard deviation and a warning. The warning near_limit shows when an input is within 2 standard deviations of the edge of its range. At a jump of the formula an output is unavailable, with a reason, and a function with one output gives an error. It has no jump. The slope comes from the implicit derivative of the equation that the function solves.

**Sources:** same method as `prandtl_von_karman_nikuradse`

### von_karman_propagate

**In plain words:** Tells you the same result as [von_karman_u](#von_karman_u), from arrays of values and standard deviations and an optional correlation matrix, and gives the gradient too.

**More detail:** The gradient holds the partial derivative of the result for every input, also for an exact input. A correlation matrix that is not symmetric, has a diagonal other than 1, or is not positive semidefinite is refused. It has no jump. The warning near_limit shows when ed is within 2 standard deviations of 0.

**Sources:** same method as `von_karman`

### von_karman_u

**In plain words:** Tells you the same result as [von_karman](#von_karman), for inputs that are measured numbers with an uncertainty, and gives the uncertainty of the result too. The value is the same as the plain call.

**More detail:** Each real input is one measured number (value and standard deviation), in the order of the plain call. The result has the value, the standard deviation and a warning. The warning near_limit shows when an input is within 2 standard deviations of the edge of its range. At a jump of the formula an output is unavailable, with a reason, and a function with one output gives an error. It has no jump. The warning near_limit shows when ed is within 2 standard deviations of 0.

---
**[justanyone.com](https://justanyone.com)** is the home page of Kevin J. Rice, who makes this library.

Copyright (c) 2026 Kevin J. Rice. Licensed under the [MIT licence](https://github.com/ricemath/ricemath-fluid-friction/blob/main/LICENSE-MIT) or the [Apache Licence 2.0](https://github.com/ricemath/ricemath-fluid-friction/blob/main/LICENSE-APACHE), at your option.

<!-- user-page -->

**Sources:** same method as `von_karman`
