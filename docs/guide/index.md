# Find a pipe friction factor or pressure-drop guide

Find Rust functions for dimensionless Darcy pipe friction factors and Darcy-Weisbach pressure drop in pascals (Pa) for single-phase flow in round pipes.
Start with the question below, or browse the task groups used in the [README](../../README.md).
Each how-to page gives a runnable example, input units and ranges, errors, validation results and related functions.

## Compute pipe friction factors from Reynolds number and relative roughness

- [Compute pipe friction factors from Reynolds number and relative roughness](pipe-friction-factor-from-reynolds-number.md): Use `friction_factor` for automatic laminar or Clamond selection.
- [Compute a Colebrook pipe friction factor](colebrook-pipe-friction-factor.md): Solve the Colebrook-White equation with `colebrook` and its Lambert W solution.

## Choose a pipe friction correlation

- [Choose a pipe friction correlation](choose-pipe-friction-correlation.md): Compare Clamond, Haaland and Swamee-Jain through `friction_factor_with`, and find the specs for other named methods.

## Compute Darcy-Weisbach pipe pressure drop

- [Compute Darcy-Weisbach pipe pressure drop](darcy-weisbach-pipe-pressure-drop.md): Use `one_phase_dp` for mass flow and fluid properties or `darcy_weisbach` for a supplied Darcy factor and velocity.

## Use numbers with an uncertainty

- [Use numbers with an uncertainty](numbers-with-an-uncertainty.md): Give each input a standard deviation and get the standard deviation of the result. Plain calls do not change.

## Which function do I need?

| Question or search words | Function | Guide |
|---|---|---|
| I have Reynolds number and relative roughness, epsilon/D or eD. What is the Darcy friction factor? | `friction_factor` | [Default pipe friction factor](pipe-friction-factor-from-reynolds-number.md) |
| I need the laminar round-pipe law, 64 / Re. | `laminar`, or `friction_factor` for automatic selection | [Laminar and default selection](pipe-friction-factor-from-reynolds-number.md) |
| I need the Colebrook or Colebrook-White equation solved with Lambert W. | `colebrook` | [Solve Colebrook](colebrook-pipe-friction-factor.md) |
| I need Clamond, Haaland, Swamee-Jain or another named explicit correlation. | `friction_factor_with` and `Method`, or a named function directly | [Choose a correlation](choose-pipe-friction-correlation.md) |
| I need to compare methods or check a correlation's applicability range. | `friction_factor_with` | [Compare named methods](choose-pipe-friction-correlation.md) |
| I know mass flow, density, dynamic viscosity, pipe diameter and absolute roughness. What is the pressure loss in Pa? | `one_phase_dp` | [Pressure drop from mass flow](darcy-weisbach-pipe-pressure-drop.md) |
| I know a Darcy factor and mean velocity. What is the Darcy-Weisbach pressure drop? | `darcy_weisbach` | [Pressure drop from a supplied factor](darcy-weisbach-pipe-pressure-drop.md) |
| I searched for frictional head loss. Which function gives pressure drop in Pa? | `darcy_weisbach` or `one_phase_dp`; these return pressure, not head in metres | [Pipe pressure drop](darcy-weisbach-pipe-pressure-drop.md) |

For the full function list, including the Blasius and Prandtl-von Karman-Nikuradse smooth-pipe laws and the von Karman fully rough limit, use the [README function index](../../README.md).
It links each function's formula, stated range and citation record.
The [validation report](../validation-report.json) records measured errors on fixture inputs; these are not full-domain error bounds.

## Use C, JavaScript, WebAssembly or Go

- [C library](../c-api.md): Call the API through the C interface.
- [JavaScript and WebAssembly](../wasm.md): Use the Node or browser wrapper.
- [Go](../go.md): Use the Go port for pipe friction factors and pressure drop.
