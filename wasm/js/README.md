# @ricemath/fluid-friction

This package calculates the Darcy friction factor of single-phase flow in round pipes and the pipe pressure drop.
It has laminar flow, Colebrook, Clamond, Blasius and 31 more correlations.
Every number comes from the packaged .wasm file. The JavaScript wrapper computes nothing.

## Install

```sh
npm install @ricemath/fluid-friction
```

Use Node 22 or later. The package is an ES module only.

## Example (Node)

```js
import { load } from '@ricemath/fluid-friction';

const ff = await load();
console.log(ff.f64.colebrook(1e5, 1e-4).toPrecision(6)); // => 0.0185139
console.log(ff.f64.haaland(1e5, 1e-4).toPrecision(6)); // => 0.0182651
console.log(ff.f64.one_phase_dp(10, 1000, 1e-5, 0.1, 0, 1).toPrecision(6)); // => 63.4345
```

## Example (browser)

`load()` with no argument fetches `ricemath_fluid_friction_wasm.wasm` from the folder of `fluid-friction.js`.
When a bundler moves the .wasm file, fetch it yourself and pass the bytes:

```js
import { load } from '@ricemath/fluid-friction';

const bytes = await (await fetch(wasmUrl)).arrayBuffer();
const ff = await load(bytes);
```

You can also pass a compiled `WebAssembly.Module` to `load()`.

## Functions

`load()` returns `{ version, exports, f64, f32 }`. Use `f64` for double precision and `f32` for single precision.
Both have the same members.

| Function or group | What it does |
|---|---|
| `laminar`, `blasius`, `prandtl_von_karman_nikuradse` | Friction factor from `re`. |
| `von_karman` | Friction factor from `ed`. |
| `colebrook`, `clamond`, `haaland` and the other named correlations | Friction factor from `re` and `ed`. |
| `friction_factor(re, ed)` | Friction factor with the default method. |
| `friction_factor_with(method, re, ed)` | Friction factor with a method name or a number from 0 through 33. |
| `darcy_weisbach(fd, l, d, rho, v)` | Pressure drop in Pa from a known friction factor. |
| `one_phase_dp(m, rho, mu, d, roughness, l)` | Pressure drop in Pa from mass flow and fluid properties. |
| `METHODS` | The 34 method names, in method-number order. |
| `STATUS` | The status constants of the module. |
| `LAMINAR_TRANSITION_PIPE` | The Reynolds number 2040 below which the dispatchers use laminar flow. |
| `WASM_FILE` | The name of the .wasm file. |

## Errors

A failed calculation throws `FrictionError`.
It has `status` (the module status), `code` (the status text) and `input` (the name of the invalid input, or `null`).
The message is, for example, `invalid_input re (status 257)`.
An invalid method name throws status 6, code `unknown_method` and input `method`.
The codes are `invalid_input`, `no_value` and `unknown_method`.
A trapped Rust panic stays a `WebAssembly.RuntimeError`.

## Numbers and accuracy

Every input and result is a JavaScript number.
`re` is the Reynolds number and `ed` is the absolute roughness divided by the pipe diameter. Both have no unit.
For the pressure functions, `l` and `d` are in m, `rho` in kg/m³, `v` in m/s, `m` in kg/s, `mu` in Pa·s and `roughness` in m.
The result of a pressure function is in Pa.
The `f32` functions round each input and result to single precision.
Expect a relative error of a few `f32::EPSILON`. Large `re` or `ed` can overflow or underflow.
The accuracy figures of the validation report apply to the fixture inputs. They are not an error bound over the full domain.

## Documentation

The full API is in https://github.com/ricemath/ricemath-fluid-friction/blob/HEAD/docs/wasm.md

## Licence

MIT OR Apache-2.0, at your option. See LICENSE-MIT, LICENSE-APACHE and NOTICE.
