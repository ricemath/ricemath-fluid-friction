# Worked examples

Each example below is a task from daily pipe work. Each one shows the Rust call, the same call in Python, and the printed result.

## Find the pressure drop in a water pipe from the flow

Water flows at 0.6 kg/s through a 10 m long pipe with an inside diameter of 0.05 m. The water density is 1000 kg/m3 and its viscosity is 0.001 Pa s. The pipe roughness is 0.00001 m.

```rust
use ricemath_fluid_friction::{Error, one_phase_dp};
let dp = one_phase_dp(0.6, 1000.0, 1e-3, 0.05, 1e-5, 10.0)?;
println!("Pressure drop: {dp:.1} Pa");
```

```python
import pyrmathfluidfriction as friction
dp = friction.one_phase_dp(0.6, 1000.0, 1e-3, 0.05, 1e-5, 10.0)
print(f"Pressure drop: {dp:.1f} Pa")
```

```text
Pressure drop: 262.0 Pa
```

The pump must supply this pressure to push the water through the pipe.

## Find the friction factor of a steel pipe at high flow

Water flows in a pipe with a Reynolds number of 100000 (dimensionless). The roughness divided by the inside diameter is 0.0001 (dimensionless).

```rust
use ricemath_fluid_friction::{Error, colebrook};
let fd = colebrook(1e5, 1e-4)?;
println!("Friction factor: {fd:.4}");
```

```python
import pyrmathfluidfriction as friction
fd = friction.colebrook(1e5, 1e-4)
print(f"Friction factor: {fd:.4f}")
```

```text
Friction factor: 0.0185
```

The friction factor is the number that the pressure drop formula needs. This value comes from the Colebrook solution.

## Find the pressure drop from a known friction factor

Water flows at 2.0 m/s through a 100 m pipe with an inside diameter of 0.1 m. The friction factor is 0.02 (dimensionless) and the density is 1000 kg/m3.

```rust
use ricemath_fluid_friction::{Error, darcy_weisbach};
let dp = darcy_weisbach(0.02, 100.0, 0.1, 1000.0, 2.0)?;
println!("Pressure drop: {dp:.1} Pa");
```

```python
import pyrmathfluidfriction as friction
dp = friction.darcy_weisbach(0.02, 100.0, 0.1, 1000.0, 2.0)
print(f"Pressure drop: {dp:.1f} Pa")
```

```text
Pressure drop: 40000.0 Pa
```

This is the pressure that the pipe takes from the water over its full 100 m length.

## Find the friction factor of oil in slow flow

Oil flows in a round pipe with a Reynolds number of 1200 (dimensionless). The flow is laminar because the Reynolds number is below 2040.

```rust
use ricemath_fluid_friction::{Error, laminar};
let fd = laminar(1200.0)?;
println!("Friction factor: {fd:.4}");
```

```python
import pyrmathfluidfriction as friction
fd = friction.laminar(1200.0)
print(f"Friction factor: {fd:.4f}")
```

```text
Friction factor: 0.0533
```

For slow flow, the friction factor is 64 divided by the Reynolds number, so this value is the laminar result for the pipe.

## Find the friction product of a rectangular air duct

A rectangular air duct is 0.4 m wide and 0.1 m high. Its aspect ratio is 0.25 (dimensionless), the height divided by the width.

```rust
use ricemath_fluid_friction::duct_laminar::rectangular_laminar_product;
let product = rectangular_laminar_product(0.25)?;
println!("Friction factor times Reynolds number: {product:.4}");
```

```python
import pyrmathfluidfriction as friction
product = friction.rectangular_laminar_product(0.25)
print(f"Friction factor times Reynolds number: {product:.4f}")
```

```text
Friction factor times Reynolds number: 72.9311
```

For laminar flow in this duct, divide this product by the Reynolds number to get the friction factor.
