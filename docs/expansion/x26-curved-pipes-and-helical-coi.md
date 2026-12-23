# X26: curved pipes, helical coils, non-round ducts

Rectangular and concentric annular laminar ducts are implemented in Rust as of 2026-12-22.
The derivations are in `src/duct_laminar.rs`; no external source or fitted constant was used.

## Rust signatures

All four names are public in `ricemath_fluid_friction::duct_laminar`. They have no root
aliases because the root API is checked for complete Go port parity; bindings are deferred
by this task. Later binding tasks can add aliases with their ports.

```rust
pub fn rectangular_laminar_product<T: Float>(aspect_ratio: T) -> Result<T, Error>
pub fn annular_laminar_product<T: Float>(radius_ratio: T) -> Result<T, Error>
pub fn rectangular_hydraulic_diameter<T: Float>(width: T, height: T) -> Result<T, Error>
pub fn annular_hydraulic_diameter<T: Float>(inner_radius: T, outer_radius: T) -> Result<T, Error>
```

`Float` is f32 or f64. Products are dimensionless Darcy factor times Reynolds number,
with Reynolds number based on hydraulic diameter. Rectangle aspect ratio is smaller/larger
side in [0, 1]; zero denotes parallel plates. Annulus radius ratio is inner/outer in [0, 1);
zero denotes a round pipe. Radii and sides use one common length unit, also used by the result.
Rectangular sides are finite and positive. Annular radii satisfy finite 0 <= inner < outer.
Errors use the existing `InvalidInput` and `NoValue` types.

## Languages

Rust, the C library, Python, MATLAB, WebAssembly (`wasm/`, four duct exports and the transition getter) and the Excel add-in (`excel/`, five functions that call the wasm library) have these functions. The Excel XLL waits for the row FLUIDFRICTION-LANG-REST-XLL.

## Left out

- Curved pipes, helical coils and their transitions: separate scope; they need their own derivations
  and independent validation.
- Turbulent duct correlations and other cross sections: outside the laminar two-shape scope.
- All language bindings, including C and WebAssembly: subsequent tasks consume the signatures above.
  No binding or existing function result changes in this task.

## Validation

`tools/oracle/gen_duct_laminar.py` generates `tests/data/duct_laminar.tsv` and its integrity manifest
from 90-digit velocity solutions. Velocity quadrature provides a separate check; geometry uses exact
arithmetic. `tests/duct_laminar.rs` replays both float types, limits, invalid inputs and geometry
properties. Existing round-pipe reference files are unchanged.

## Language binding progress

C and Java expose all four functions in both precisions. Python exposes them
through ctypes and pyo3. MATLAB and Octave expose the four generated wrappers
through the MEX gateway, with native replay and checked examples.
Python tests replay native results and the independent
reference table and exercise concurrent calls and documented examples.
Go (native port, `go/duct_laminar.go`) and Ada (`Generic_Duct_Laminar`) have the four functions as of 2026-12-23.
The remaining language bindings are pending.
