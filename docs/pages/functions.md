# ricemath-fluid-friction

**Languages:** [Rust](https://github.com/ricemath/ricemath-fluid-friction/blob/main/README.md) | [Go](https://github.com/ricemath/ricemath-fluid-friction/blob/main/go/README.md) | [Python](https://github.com/ricemath/ricemath-fluid-friction/blob/main/python/README.md) | [JavaScript and TypeScript](https://github.com/ricemath/ricemath-fluid-friction/blob/main/wasm/js/README.md) | [C](https://github.com/ricemath/ricemath-fluid-friction/blob/main/docs/c-api.md) | [R](https://github.com/ricemath/ricemath-fluid-friction/blob/main/r/README.md) | [Perl](https://github.com/ricemath/ricemath-fluid-friction/blob/main/docs/perl.md) | [Java](https://github.com/ricemath/ricemath-fluid-friction/blob/main/java/README.md) | [Ada (under construction)](https://github.com/ricemath/ricemath-fluid-friction/blob/main/docs/pages/under-construction.md#ada) | [Kotlin (under construction)](https://github.com/ricemath/ricemath-fluid-friction/blob/main/docs/pages/under-construction.md#kotlin) | [Fortran](https://github.com/ricemath/ricemath-fluid-friction/blob/main/fortran/README.md) | [MATLAB and Octave](https://github.com/ricemath/ricemath-fluid-friction/blob/main/docs/matlab.md) | [C# and .NET (under construction)](https://github.com/ricemath/ricemath-fluid-friction/blob/main/docs/pages/under-construction.md#csharp) | [Excel](https://github.com/ricemath/ricemath-fluid-friction/blob/main/docs/excel.md) | [PHP (under construction)](https://github.com/ricemath/ricemath-fluid-friction/blob/main/docs/pages/under-construction.md#php) | [Swift (under construction)](https://github.com/ricemath/ricemath-fluid-friction/blob/main/docs/pages/under-construction.md#swift) | [Visual Basic (under construction)](https://github.com/ricemath/ricemath-fluid-friction/blob/main/docs/pages/under-construction.md#vb)

## In plain words

Water, oil and air rub against the wall of a pipe when they flow. This rubbing wastes some of the push that moves the fluid. This library tells you how strong the rubbing is. It gives you one number, the *friction factor*. It can also turn that number into a *pressure drop*, which is the pressure that the fluid loses along the pipe. An engineer who sizes a pump, a plumber who picks a pipe size, and a student who does homework can all use it. For example, you can ask: "Water flows at 10 kg every second in a smooth pipe that is 0.1 m wide and 1 m long. How much pressure does it lose?" The answer is about 63.4 Pa.

## Words to know

- **Fluid**: A liquid or a gas that flows.
- **Friction factor (Darcy)**: A number with no unit that says how strongly the pipe wall slows the fluid. A bigger number means more rubbing.
- **Reynolds number**: A number with no unit that says how the fluid moves. A small number means slow, smooth layers. A big number means mixed, swirling flow.
- **Laminar flow**: Smooth flow in straight layers. It happens at a small Reynolds number, below 2040 in a round pipe.
- **Turbulent flow**: Swirling, mixed flow. It happens at a big Reynolds number.
- **Roughness**: The height of the small bumps on the inside wall of the pipe, in metres.
- **Relative roughness**: The roughness divided by the pipe diameter. It has no unit.
- **Diameter**: The width of the inside of the pipe, in metres.
- **Pressure drop**: The pressure that the fluid loses as it flows along the pipe, in pascals (Pa).
- **Density**: The mass of the fluid in one cubic metre, in kg/m3.
- **Dynamic viscosity**: How much the fluid resists flowing, in Pa s. Honey has a high value. Water has a low value.
- **Correlation**: A formula that was fitted to measured data. It gives a good estimate, but not the exact value.
- **Colebrook equation**: The standard equation for the friction factor in turbulent flow. It has no simple closed form, so some functions solve it and others estimate it.
- **Method**: One way to find the friction factor. This library has 34 methods.

## Laminar ducts (Rust)

Import these functions from `ricemath_fluid_friction::duct_laminar`.

Rust only: rectangular_laminar_product, annular_laminar_product, rectangular_hydraulic_diameter, annular_hydraulic_diameter.

### rectangular_laminar_product

**In plain words:** Gives the Darcy friction factor times Reynolds number for smooth layers of flow in a rectangular duct.

Rust: `rectangular_laminar_product(0.5_f64)?`. Divide the result by Reynolds number to get the Darcy factor. Both numbers have no unit. The aspect ratio is the smaller side divided by the larger side, from 0 to 1. Zero gives the limit for parallel plates. Use fully developed laminar flow and Reynolds number based on hydraulic diameter. A nonfinite or out-of-range ratio returns `InvalidInput`.

### annular_laminar_product

**In plain words:** Gives the Darcy friction factor times Reynolds number for smooth layers of flow between concentric round walls.

Rust: `annular_laminar_product(0.5_f64)?`. Divide the result by Reynolds number to get the Darcy factor. Both numbers have no unit. The radius ratio is inner radius divided by outer radius, from 0 up to but excluding 1. Zero gives a round pipe. Use fully developed laminar flow and Reynolds number based on hydraulic diameter. A nonfinite or out-of-range ratio returns `InvalidInput`.

### rectangular_hydraulic_diameter

**In plain words:** Turns the width and height of a rectangular duct into its hydraulic diameter.

Rust: `rectangular_hydraulic_diameter(2.0_f64, 1.0)?`. Both sides must be finite and greater than zero. Use the same length unit for both sides; the result has that unit (metres in SI). Either side may come first. Bad sides return `InvalidInput`; an unrepresentable result returns `NoValue`.

### annular_hydraulic_diameter

**In plain words:** Gives the hydraulic diameter of the space between concentric round walls.

Rust: `annular_hydraulic_diameter(1.0_f64, 2.0)?`. Pass the inner radius first, then the outer radius. Both must be finite, with zero or positive inner radius and a larger outer radius. Use the same length unit for both; the result has that unit (metres in SI). Bad radii return `InvalidInput`; an unrepresentable result returns `NoValue`.

## Exact and limiting solutions

### laminar

**In plain words:** Tells you the friction factor for slow, smooth flow. You need it when the Reynolds number is below about 2040.

**Inputs:**

- `re`: the Reynolds number. No unit. It must be a finite number greater than 0.

**Result:** The Darcy friction factor, a number with no unit, greater than 0.

**It fails when:** `re` is not a finite number or is 0 or less (error `InvalidInput`). It also fails when the formula gives no positive finite number (error `NoValue`).

**Method:** It divides 64 by the Reynolds number.

### colebrook

**In plain words:** Tells you the friction factor for swirling flow in a pipe with a rough wall, from the standard Colebrook equation. Use it when you want the exact answer and not an estimate.

**Inputs:**

- `re`: the Reynolds number. No unit. It must be a finite number greater than 0.
- `ed`: the relative roughness (roughness divided by diameter). No unit. It must be a finite number of 0 or more.

**Result:** The Darcy friction factor, a number with no unit, greater than 0.

**It fails when:** `re` or `ed` is not a finite number, `re` is 0 or less, or `ed` is less than 0 (error `InvalidInput`). It also fails when the formula gives no positive finite number (error `NoValue`).

**Method:** It solves the Colebrook equation with the Lambert W function.

### clamond

**In plain words:** Tells you the friction factor for swirling flow. It is almost as exact as `colebrook` and it is faster. It is the best choice for most work.

**Inputs:**

- `re`: the Reynolds number. No unit. It must be a finite number greater than 0.
- `ed`: the relative roughness (roughness divided by diameter). No unit. It must be a finite number of 0 or more.

**Result:** The Darcy friction factor, a number with no unit, greater than 0.

**It fails when:** `re` or `ed` is not a finite number, `re` is 0 or less, or `ed` is less than 0 (error `InvalidInput`). It also fails when the formula gives no positive finite number (error `NoValue`).

**Method:** It solves the Colebrook equation with a short, fast series of steps (the method of Clamond).

### blasius

**In plain words:** Tells you the friction factor for swirling flow in a smooth pipe, with a simple formula. Use it when the wall is very smooth.

**Inputs:**

- `re`: the Reynolds number. No unit. It must be a finite number greater than 0. The formula was made for 3000 to 200000.

**Result:** The Darcy friction factor, a number with no unit, greater than 0. It ignores the roughness.

**It fails when:** `re` is not a finite number or is 0 or less (error `InvalidInput`). It also fails when the formula gives no positive finite number (error `NoValue`).

**Method:** It divides 0.3164 by the fourth root of the Reynolds number.

### prandtl_von_karman_nikuradse

**In plain words:** Tells you the friction factor for swirling flow in a perfectly smooth pipe, from a well known equation. Use it when you need a smooth-pipe value that is more exact than `blasius`.

**Inputs:**

- `re`: the Reynolds number. No unit. It must be a finite number greater than 0.

**Result:** The Darcy friction factor, a number with no unit, greater than 0. It ignores the roughness.

**It fails when:** `re` is not a finite number or is 0 or less (error `InvalidInput`). It also fails when the formula gives no positive finite number (error `NoValue`).

**Method:** It solves the Prandtl-von Karman-Nikuradse equation with the Lambert W function.

### von_karman

**In plain words:** Tells you the friction factor for a very rough pipe when the flow is extremely fast. At that point only the roughness matters, and the speed does not.

**Inputs:**

- `ed`: the relative roughness (roughness divided by diameter). No unit. It must be a finite number of 0 or more. The value 0 gives no result.

**Result:** The Darcy friction factor, a number with no unit, greater than 0.

**It fails when:** `ed` is not a finite number or is less than 0 (error `InvalidInput`). It also fails when the formula gives no positive finite number, for example when `ed` is 0 (error `NoValue`).

**Method:** It uses the von Karman equation, which depends only on the relative roughness.

## Explicit formulas, 1947 to 1973

An explicit formula gives the friction factor in one step. It does not repeat any solving.

### moody

**In plain words:** Tells you the friction factor for swirling flow in a rough pipe, with the formula of Moody (1947). You need it when you want to compare this formula with others, or to repeat a published result.

**Inputs:**

- `re`: the Reynolds number. No unit. It must be a finite number greater than 0. Best range: 4000 to 100 million; roughness 0 to below 0.01.
- `ed`: the relative roughness (roughness divided by diameter). No unit. It must be a finite number of 0 or more.

**Result:** The Darcy friction factor, a number with no unit, greater than 0.

**It fails when:** `re` or `ed` is not a finite number, `re` is 0 or less, or `ed` is less than 0 (error `InvalidInput`). It also fails when the formula gives no positive finite number (error `NoValue`).

**Method:** It uses the formula of Moody (1947), written as one expression.

### alshul_1952

**In plain words:** Tells you the friction factor for swirling flow in a rough pipe, with the formula of Alshul (1952). You need it when you want to compare this formula with others, or to repeat a published result.

**Inputs:**

- `re`: the Reynolds number. No unit. It must be a finite number greater than 0. The author gave no range.
- `ed`: the relative roughness (roughness divided by diameter). No unit. It must be a finite number of 0 or more.

**Result:** The Darcy friction factor, a number with no unit, greater than 0.

**It fails when:** `re` or `ed` is not a finite number, `re` is 0 or less, or `ed` is less than 0 (error `InvalidInput`). It also fails when the formula gives no positive finite number (error `NoValue`).

**Method:** It uses the formula of Alshul (1952), written as one expression.

### wood_1966

**In plain words:** Tells you the friction factor for swirling flow in a rough pipe, with the formula of Wood (1966). You need it when you want to compare this formula with others, or to repeat a published result.

**Inputs:**

- `re`: the Reynolds number. No unit. It must be a finite number greater than 0. Best range: 4000 to 50 million; roughness 0.00001 to 0.04.
- `ed`: the relative roughness (roughness divided by diameter). No unit. It must be a finite number of 0 or more.

**Result:** The Darcy friction factor, a number with no unit, greater than 0.

**It fails when:** `re` or `ed` is not a finite number, `re` is 0 or less, or `ed` is less than 0 (error `InvalidInput`). It also fails when the formula gives no positive finite number (error `NoValue`).

**Method:** It uses the formula of Wood (1966), written as one expression.

### churchill_1973

**In plain words:** Tells you the friction factor for swirling flow in a rough pipe, with the formula of Churchill (1973). You need it when you want to compare this formula with others, or to repeat a published result.

**Inputs:**

- `re`: the Reynolds number. No unit. It must be a finite number greater than 0. The author gave no range.
- `ed`: the relative roughness (roughness divided by diameter). No unit. It must be a finite number of 0 or more.

**Result:** The Darcy friction factor, a number with no unit, greater than 0.

**It fails when:** `re` or `ed` is not a finite number, `re` is 0 or less, or `ed` is less than 0 (error `InvalidInput`). It also fails when the formula gives no positive finite number (error `NoValue`).

**Method:** It uses the formula of Churchill (1973), written as one expression.

### eck_1973

**In plain words:** Tells you the friction factor for swirling flow in a rough pipe, with the formula of Eck (1973). You need it when you want to compare this formula with others, or to repeat a published result.

**Inputs:**

- `re`: the Reynolds number. No unit. It must be a finite number greater than 0. The author gave no range.
- `ed`: the relative roughness (roughness divided by diameter). No unit. It must be a finite number of 0 or more.

**Result:** The Darcy friction factor, a number with no unit, greater than 0.

**It fails when:** `re` or `ed` is not a finite number, `re` is 0 or less, or `ed` is less than 0 (error `InvalidInput`). It also fails when the formula gives no positive finite number (error `NoValue`).

**Method:** It uses the formula of Eck (1973), written as one expression.

## Explicit formulas, 1976 to 1980

An explicit formula gives the friction factor in one step. It does not repeat any solving.

### jain_1976

**In plain words:** Tells you the friction factor for swirling flow in a rough pipe, with the formula of Jain (1976). You need it when you want to compare this formula with others, or to repeat a published result.

**Inputs:**

- `re`: the Reynolds number. No unit. It must be a finite number greater than 0. Best range: 5000 to 10 million; roughness 0.00004 to 0.05.
- `ed`: the relative roughness (roughness divided by diameter). No unit. It must be a finite number of 0 or more.

**Result:** The Darcy friction factor, a number with no unit, greater than 0.

**It fails when:** `re` or `ed` is not a finite number, `re` is 0 or less, or `ed` is less than 0 (error `InvalidInput`). It also fails when the formula gives no positive finite number (error `NoValue`).

**Method:** It uses the formula of Jain (1976), written as one expression.

### swamee_jain_1976

**In plain words:** Tells you the friction factor for swirling flow in a rough pipe, with the formula of Swamee and Jain (1976). You need it when you want to compare this formula with others, or to repeat a published result.

**Inputs:**

- `re`: the Reynolds number. No unit. It must be a finite number greater than 0. Best range: 5000 to 100 million; roughness 0.000001 to 0.05.
- `ed`: the relative roughness (roughness divided by diameter). No unit. It must be a finite number of 0 or more.

**Result:** The Darcy friction factor, a number with no unit, greater than 0.

**It fails when:** `re` or `ed` is not a finite number, `re` is 0 or less, or `ed` is less than 0 (error `InvalidInput`). It also fails when the formula gives no positive finite number (error `NoValue`).

**Method:** It uses the formula of Swamee and Jain (1976), written as one expression.

### churchill_1977

**In plain words:** Tells you the friction factor for swirling flow in a rough pipe, with the formula of Churchill (1977). You need it when you want to compare this formula with others, or to repeat a published result.

**Inputs:**

- `re`: the Reynolds number. No unit. It must be a finite number greater than 0. The author gave no range.
- `ed`: the relative roughness (roughness divided by diameter). No unit. It must be a finite number of 0 or more.

**Result:** The Darcy friction factor, a number with no unit, greater than 0.

**It fails when:** `re` or `ed` is not a finite number, `re` is 0 or less, or `ed` is less than 0 (error `InvalidInput`). It also fails when the formula gives no positive finite number (error `NoValue`).

**Method:** It uses the formula of Churchill (1977), written as one expression.

### chen_1979

**In plain words:** Tells you the friction factor for swirling flow in a rough pipe, with the formula of Chen (1979). You need it when you want to compare this formula with others, or to repeat a published result.

**Inputs:**

- `re`: the Reynolds number. No unit. It must be a finite number greater than 0. Best range: 4000 to 400 million; roughness 0.0000001 to 0.05.
- `ed`: the relative roughness (roughness divided by diameter). No unit. It must be a finite number of 0 or more.

**Result:** The Darcy friction factor, a number with no unit, greater than 0.

**It fails when:** `re` or `ed` is not a finite number, `re` is 0 or less, or `ed` is less than 0 (error `InvalidInput`). It also fails when the formula gives no positive finite number (error `NoValue`).

**Method:** It uses the formula of Chen (1979), written as one expression.

### round_1980

**In plain words:** Tells you the friction factor for swirling flow in a rough pipe, with the formula of Round (1980). You need it when you want to compare this formula with others, or to repeat a published result.

**Inputs:**

- `re`: the Reynolds number. No unit. It must be a finite number greater than 0. Best range: 4000 to 400 million; roughness 0 to 0.05.
- `ed`: the relative roughness (roughness divided by diameter). No unit. It must be a finite number of 0 or more.

**Result:** The Darcy friction factor, a number with no unit, greater than 0.

**It fails when:** `re` or `ed` is not a finite number, `re` is 0 or less, or `ed` is less than 0 (error `InvalidInput`). It also fails when the formula gives no positive finite number (error `NoValue`).

**Method:** It uses the formula of Round (1980), written as one expression.

## Explicit formulas, 1980 to 1983

An explicit formula gives the friction factor in one step. It does not repeat any solving.

### shacham_1980

**In plain words:** Tells you the friction factor for swirling flow in a rough pipe, with the formula of Shacham (1980). You need it when you want to compare this formula with others, or to repeat a published result.

**Inputs:**

- `re`: the Reynolds number. No unit. It must be a finite number greater than 0. Best range: 4000 to 400 million.
- `ed`: the relative roughness (roughness divided by diameter). No unit. It must be a finite number of 0 or more.

**Result:** The Darcy friction factor, a number with no unit, greater than 0.

**It fails when:** `re` or `ed` is not a finite number, `re` is 0 or less, or `ed` is less than 0 (error `InvalidInput`). It also fails when the formula gives no positive finite number (error `NoValue`).

**Method:** It uses the formula of Shacham (1980), written as one expression.

### barr_1981

**In plain words:** Tells you the friction factor for swirling flow in a rough pipe, with the formula of Barr (1981). You need it when you want to compare this formula with others, or to repeat a published result.

**Inputs:**

- `re`: the Reynolds number. No unit. It must be a finite number greater than 0. The author gave no range.
- `ed`: the relative roughness (roughness divided by diameter). No unit. It must be a finite number of 0 or more.

**Result:** The Darcy friction factor, a number with no unit, greater than 0.

**It fails when:** `re` or `ed` is not a finite number, `re` is 0 or less, or `ed` is less than 0 (error `InvalidInput`). It also fails when the formula gives no positive finite number (error `NoValue`).

**Method:** It uses the formula of Barr (1981), written as one expression.

### zigrang_sylvester_1

**In plain words:** Tells you the friction factor for swirling flow in a rough pipe, with the formula of Zigrang and Sylvester (1982), first formula. You need it when you want to compare this formula with others, or to repeat a published result.

**Inputs:**

- `re`: the Reynolds number. No unit. It must be a finite number greater than 0. Best range: 4000 to 100 million; roughness 0.00004 to 0.05.
- `ed`: the relative roughness (roughness divided by diameter). No unit. It must be a finite number of 0 or more.

**Result:** The Darcy friction factor, a number with no unit, greater than 0.

**It fails when:** `re` or `ed` is not a finite number, `re` is 0 or less, or `ed` is less than 0 (error `InvalidInput`). It also fails when the formula gives no positive finite number (error `NoValue`).

**Method:** It uses the formula of Zigrang and Sylvester (1982), first formula, written as one expression.

### zigrang_sylvester_2

**In plain words:** Tells you the friction factor for swirling flow in a rough pipe, with the formula of Zigrang and Sylvester (1982), second formula. You need it when you want to compare this formula with others, or to repeat a published result.

**Inputs:**

- `re`: the Reynolds number. No unit. It must be a finite number greater than 0. Best range: 4000 to 100 million; roughness 0.00004 to 0.05.
- `ed`: the relative roughness (roughness divided by diameter). No unit. It must be a finite number of 0 or more.

**Result:** The Darcy friction factor, a number with no unit, greater than 0.

**It fails when:** `re` or `ed` is not a finite number, `re` is 0 or less, or `ed` is less than 0 (error `InvalidInput`). It also fails when the formula gives no positive finite number (error `NoValue`).

**Method:** It uses the formula of Zigrang and Sylvester (1982), second formula, written as one expression.

### haaland

**In plain words:** Tells you the friction factor for swirling flow in a rough pipe, with the formula of Haaland (1983). You need it when you want to compare this formula with others, or to repeat a published result.

**Inputs:**

- `re`: the Reynolds number. No unit. It must be a finite number greater than 0. Best range: 4000 to 100 million; roughness 0.000001 to 0.05.
- `ed`: the relative roughness (roughness divided by diameter). No unit. It must be a finite number of 0 or more.

**Result:** The Darcy friction factor, a number with no unit, greater than 0.

**It fails when:** `re` or `ed` is not a finite number, `re` is 0 or less, or `ed` is less than 0 (error `InvalidInput`). It also fails when the formula gives no positive finite number (error `NoValue`).

**Method:** It uses the formula of Haaland (1983), written as one expression.

## Explicit formulas, 1984 to 2002

An explicit formula gives the friction factor in one step. It does not repeat any solving.

### serghides_1

**In plain words:** Tells you the friction factor for swirling flow in a rough pipe, with the formula of Serghides (1984), first formula. You need it when you want to compare this formula with others, or to repeat a published result.

**Inputs:**

- `re`: the Reynolds number. No unit. It must be a finite number greater than 0. The author gave no range.
- `ed`: the relative roughness (roughness divided by diameter). No unit. It must be a finite number of 0 or more.

**Result:** The Darcy friction factor, a number with no unit, greater than 0.

**It fails when:** `re` or `ed` is not a finite number, `re` is 0 or less, or `ed` is less than 0 (error `InvalidInput`). It also fails when the formula gives no positive finite number (error `NoValue`).

**Method:** It uses the formula of Serghides (1984), first formula, written as one expression.

### serghides_2

**In plain words:** Tells you the friction factor for swirling flow in a rough pipe, with the formula of Serghides (1984), second formula. You need it when you want to compare this formula with others, or to repeat a published result.

**Inputs:**

- `re`: the Reynolds number. No unit. It must be a finite number greater than 0. The author gave no range.
- `ed`: the relative roughness (roughness divided by diameter). No unit. It must be a finite number of 0 or more.

**Result:** The Darcy friction factor, a number with no unit, greater than 0.

**It fails when:** `re` or `ed` is not a finite number, `re` is 0 or less, or `ed` is less than 0 (error `InvalidInput`). It also fails when the formula gives no positive finite number (error `NoValue`).

**Method:** It uses the formula of Serghides (1984), second formula, written as one expression.

### tsal_1989

**In plain words:** Tells you the friction factor for swirling flow in a rough pipe, with the formula of Tsal (1989). You need it when you want to compare this formula with others, or to repeat a published result.

**Inputs:**

- `re`: the Reynolds number. No unit. It must be a finite number greater than 0. Best range: 4000 to 100 million; roughness 0 to 0.05.
- `ed`: the relative roughness (roughness divided by diameter). No unit. It must be a finite number of 0 or more.

**Result:** The Darcy friction factor, a number with no unit, greater than 0.

**It fails when:** `re` or `ed` is not a finite number, `re` is 0 or less, or `ed` is less than 0 (error `InvalidInput`). It also fails when the formula gives no positive finite number (error `NoValue`).

**Method:** It uses the formula of Tsal (1989), written as one expression.

### manadilli_1997

**In plain words:** Tells you the friction factor for swirling flow in a rough pipe, with the formula of Manadilli (1997). You need it when you want to compare this formula with others, or to repeat a published result.

**Inputs:**

- `re`: the Reynolds number. No unit. It must be a finite number greater than 0. Best range: 5245 to 100 million; roughness 0 to 0.05.
- `ed`: the relative roughness (roughness divided by diameter). No unit. It must be a finite number of 0 or more.

**Result:** The Darcy friction factor, a number with no unit, greater than 0.

**It fails when:** `re` or `ed` is not a finite number, `re` is 0 or less, or `ed` is less than 0 (error `InvalidInput`). It also fails when the formula gives no positive finite number (error `NoValue`).

**Method:** It uses the formula of Manadilli (1997), written as one expression.

### romeo_2002

**In plain words:** Tells you the friction factor for swirling flow in a rough pipe, with the formula of Romeo (2002). You need it when you want to compare this formula with others, or to repeat a published result.

**Inputs:**

- `re`: the Reynolds number. No unit. It must be a finite number greater than 0. Best range: 3000 to 150 million; roughness 0 to 0.05.
- `ed`: the relative roughness (roughness divided by diameter). No unit. It must be a finite number of 0 or more.

**Result:** The Darcy friction factor, a number with no unit, greater than 0.

**It fails when:** `re` or `ed` is not a finite number, `re` is 0 or less, or `ed` is less than 0 (error `InvalidInput`). It also fails when the formula gives no positive finite number (error `NoValue`).

**Method:** It uses the formula of Romeo (2002), written as one expression.

## Explicit formulas, 2006 to 2009

An explicit formula gives the friction factor in one step. It does not repeat any solving.

### sonnad_goudar_2006

**In plain words:** Tells you the friction factor for swirling flow in a rough pipe, with the formula of Sonnad and Goudar (2006). You need it when you want to compare this formula with others, or to repeat a published result.

**Inputs:**

- `re`: the Reynolds number. No unit. It must be a finite number greater than 0. Best range: 4000 to 100 million; roughness 0.000001 to 0.05.
- `ed`: the relative roughness (roughness divided by diameter). No unit. It must be a finite number of 0 or more.

**Result:** The Darcy friction factor, a number with no unit, greater than 0.

**It fails when:** `re` or `ed` is not a finite number, `re` is 0 or less, or `ed` is less than 0 (error `InvalidInput`). It also fails when the formula gives no positive finite number (error `NoValue`).

**Method:** It uses the formula of Sonnad and Goudar (2006), written as one expression.

### rao_kumar_2007

**In plain words:** Tells you the friction factor for swirling flow in a rough pipe, with the formula of Rao and Kumar (2007). You need it when you want to compare this formula with others, or to repeat a published result.

**Inputs:**

- `re`: the Reynolds number. No unit. It must be a finite number greater than 0. The author gave no range.
- `ed`: the relative roughness (roughness divided by diameter). No unit. It must be a finite number of 0 or more.

**Result:** The Darcy friction factor, a number with no unit, greater than 0.

**It fails when:** `re` or `ed` is not a finite number, `re` is 0 or less, or `ed` is less than 0 (error `InvalidInput`). It also fails when the formula gives no positive finite number (error `NoValue`).

**Method:** It uses the formula of Rao and Kumar (2007), written as one expression.

### buzzelli_2008

**In plain words:** Tells you the friction factor for swirling flow in a rough pipe, with the formula of Buzzelli (2008). You need it when you want to compare this formula with others, or to repeat a published result.

**Inputs:**

- `re`: the Reynolds number. No unit. It must be a finite number greater than 0. The author gave no range.
- `ed`: the relative roughness (roughness divided by diameter). No unit. It must be a finite number of 0 or more.

**Result:** The Darcy friction factor, a number with no unit, greater than 0.

**It fails when:** `re` or `ed` is not a finite number, `re` is 0 or less, or `ed` is less than 0 (error `InvalidInput`). It also fails when the formula gives no positive finite number (error `NoValue`).

**Method:** It uses the formula of Buzzelli (2008), written as one expression.

### avci_karagoz_2009

**In plain words:** Tells you the friction factor for swirling flow in a rough pipe, with the formula of Avci and Karagoz (2009). You need it when you want to compare this formula with others, or to repeat a published result.

**Inputs:**

- `re`: the Reynolds number. No unit. It must be a finite number greater than 0. The author gave no range.
- `ed`: the relative roughness (roughness divided by diameter). No unit. It must be a finite number of 0 or more.

**Result:** The Darcy friction factor, a number with no unit, greater than 0.

**It fails when:** `re` or `ed` is not a finite number, `re` is 0 or less, or `ed` is less than 0 (error `InvalidInput`). It also fails when the formula gives no positive finite number (error `NoValue`).

**Method:** It uses the formula of Avci and Karagoz (2009), written as one expression.

## Explicit formulas, 2010 to 2011

An explicit formula gives the friction factor in one step. It does not repeat any solving.

### papaevangelo_2010

**In plain words:** Tells you the friction factor for swirling flow in a rough pipe, with the formula of Papaevangelo (2010). You need it when you want to compare this formula with others, or to repeat a published result.

**Inputs:**

- `re`: the Reynolds number. No unit. It must be a finite number greater than 0. Best range: 10000 to 10 million; roughness 0.00001 to 0.001.
- `ed`: the relative roughness (roughness divided by diameter). No unit. It must be a finite number of 0 or more.

**Result:** The Darcy friction factor, a number with no unit, greater than 0.

**It fails when:** `re` or `ed` is not a finite number, `re` is 0 or less, or `ed` is less than 0 (error `InvalidInput`). It also fails when the formula gives no positive finite number (error `NoValue`).

**Method:** It uses the formula of Papaevangelo (2010), written as one expression.

### brkic_2011_1

**In plain words:** Tells you the friction factor for swirling flow in a rough pipe, with the formula of Brkic (2011), first formula. You need it when you want to compare this formula with others, or to repeat a published result.

**Inputs:**

- `re`: the Reynolds number. No unit. It must be a finite number greater than 0. The author gave no range.
- `ed`: the relative roughness (roughness divided by diameter). No unit. It must be a finite number of 0 or more.

**Result:** The Darcy friction factor, a number with no unit, greater than 0.

**It fails when:** `re` or `ed` is not a finite number, `re` is 0 or less, or `ed` is less than 0 (error `InvalidInput`). It also fails when the formula gives no positive finite number (error `NoValue`).

**Method:** It uses the formula of Brkic (2011), first formula, written as one expression.

### brkic_2011_2

**In plain words:** Tells you the friction factor for swirling flow in a rough pipe, with the formula of Brkic (2011), second formula. You need it when you want to compare this formula with others, or to repeat a published result.

**Inputs:**

- `re`: the Reynolds number. No unit. It must be a finite number greater than 0. The author gave no range.
- `ed`: the relative roughness (roughness divided by diameter). No unit. It must be a finite number of 0 or more.

**Result:** The Darcy friction factor, a number with no unit, greater than 0.

**It fails when:** `re` or `ed` is not a finite number, `re` is 0 or less, or `ed` is less than 0 (error `InvalidInput`). It also fails when the formula gives no positive finite number (error `NoValue`).

**Method:** It uses the formula of Brkic (2011), second formula, written as one expression.

### fang_2011

**In plain words:** Tells you the friction factor for swirling flow in a rough pipe, with the formula of Fang (2011). You need it when you want to compare this formula with others, or to repeat a published result.

**Inputs:**

- `re`: the Reynolds number. No unit. It must be a finite number greater than 0. Best range: 3000 to 100 million; roughness 0 to 0.05.
- `ed`: the relative roughness (roughness divided by diameter). No unit. It must be a finite number of 0 or more.

**Result:** The Darcy friction factor, a number with no unit, greater than 0.

**It fails when:** `re` or `ed` is not a finite number, `re` is 0 or less, or `ed` is less than 0 (error `InvalidInput`). It also fails when the formula gives no positive finite number (error `NoValue`).

**Method:** It uses the formula of Fang (2011), written as one expression.

## Choosing a method

### friction_factor

**In plain words:** Tells you the friction factor when you do not care which formula is used. It uses the smooth-flow formula for slow flow and the Clamond solution for fast flow.

**Inputs:**

- `re`: the Reynolds number. No unit. It must be a finite number greater than 0.
- `ed`: the relative roughness (roughness divided by diameter). No unit. It must be a finite number of 0 or more.

**Result:** The Darcy friction factor, a number with no unit, greater than 0.

**It fails when:** `re` or `ed` is not a finite number, `re` is 0 or less, or `ed` is less than 0 (error `InvalidInput`). It also fails when the formula gives no positive finite number (error `NoValue`).

**Method:** It calls `friction_factor_with` with the method `Clamond`.

### friction_factor_with

**In plain words:** Tells you the friction factor with the method that you pick. Use it when you want to compare methods or to repeat the work of a book.

**Inputs:**

- `method`: one value of `Method`, for example `Method::Moody`.
- `re`: the Reynolds number. No unit. It must be a finite number greater than 0.
- `ed`: the relative roughness (roughness divided by diameter). No unit. It must be a finite number of 0 or more. The function checks both inputs, even when the method does not use `ed`.

**Result:** The Darcy friction factor, a number with no unit, greater than 0. Below the Reynolds number 2040 every method gives the laminar value.

**It fails when:** `re` or `ed` is not a finite number, `re` is 0 or less, or `ed` is less than 0 (error `InvalidInput`). It also fails when the formula gives no positive finite number (error `NoValue`).

**Method:** It checks the inputs, uses the laminar formula below 2040, and calls the chosen function above it.

### name

**In plain words:** Tells you the short text name of a method, for example for a menu or a report. You call it as `Method::name`.

**Inputs:**

- `self`: one value of `Method`. The list `Method::ALL` holds all 34 values.

**Result:** A fixed text, for example `moody`.

**It fails when:** It never fails.

**Method:** It returns a fixed name for each method.

`LAMINAR_TRANSITION_PIPE` is a constant, not a function. Its value is 2040. Below this Reynolds number the flow in a round pipe counts as laminar.

## Pressure drop

### darcy_weisbach

**In plain words:** Tells you how much pressure the fluid loses along a pipe, when you already know the friction factor and the speed.

**Inputs:**

- `fd`: the Darcy friction factor. No unit. It must be finite and greater than 0.
- `l`: the pipe length in m. It must be finite and greater than 0.
- `d`: the inside diameter in m. It must be finite and greater than 0.
- `rho`: the fluid density in kg/m3. It must be finite and greater than 0.
- `v`: the mean speed in m/s. It must be finite and 0 or more.

**Result:** The pressure drop in Pa, greater than 0.

**It fails when:** `fd`, `l`, `d` or `rho` is not finite or is 0 or less, or `v` is not finite or is less than 0 (error `InvalidInput`). It also fails when the result is not positive and finite, for example when `v` is 0 (error `NoValue`).

**Method:** It multiplies the friction factor, the length divided by the diameter, and half of the density times the speed squared.

### one_phase_dp

**In plain words:** Tells you how much pressure a single liquid or gas loses along a round pipe, when you know how much flows and what the fluid is.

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

---
**[justanyone.com](https://justanyone.com)** is the home page of Kevin J. Rice, who makes this library.

Copyright (c) 2026 Kevin J. Rice. Licensed under the [MIT licence](https://github.com/ricemath/ricemath-fluid-friction/blob/main/LICENSE-MIT) or the [Apache Licence 2.0](https://github.com/ricemath/ricemath-fluid-friction/blob/main/LICENSE-APACHE), at your option.

<!-- user-page -->
