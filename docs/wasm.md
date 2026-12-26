# WebAssembly module and JavaScript wrapper

> **Scope.** PLAN.md (scope of release 0.1) lists other languages and the Python package as later work, outside the 0.1 core crate. This binding is an extra layer over the core contract and is not part of the 0.1 scope statement; PLAN.md is unchanged. Inputs are dimensionless (`re`, `ed = roughness / diameter`). For `f32` each item rounds separately: expect a relative error of a few `f32::EPSILON`, and large `re` or `ed` can overflow or underflow, which the core reports as an error.

`wasm/` is a thin layer over `capi/` with no formula of its own.
The module has no import and is not published.

## Install from npm

```sh
npm install @ricemath/fluid-friction
```

Use Node 22 or later. The npm page is https://www.npmjs.com/package/@ricemath/fluid-friction

## Build

From the repository root, install the target once as an owner step:

```sh
rustup target add wasm32-unknown-unknown
```

The gate does not install targets. Build the release module:

```sh
cargo build --release --target wasm32-unknown-unknown -p ricemath-fluid-friction-wasm
```

The output is `target/wasm32-unknown-unknown/release/ricemath_fluid_friction_wasm.wasm`.
No wasm-bindgen, wasm-pack or npm is needed.

## Module ABI

| Export | Arguments | Result |
|---|---|---|
| `rm_friction_wasm_direct` | method: u32, re: f64, ed: f64 | status: i32 |
| `rm_friction_wasm_direct_f32` | method: u32, re: f32, ed: f32 | status: i32 |
| `rm_friction_wasm_friction_factor` | re: f64, ed: f64 | status: i32 |
| `rm_friction_wasm_friction_factor_f32` | re: f32, ed: f32 | status: i32 |
| `rm_friction_wasm_friction_factor_with` | method: u32, re: f64, ed: f64 | status: i32 |
| `rm_friction_wasm_friction_factor_with_f32` | method: u32, re: f32, ed: f32 | status: i32 |
| `rm_friction_wasm_darcy_weisbach` | fd, l, d, rho, v: f64 | status: i32 |
| `rm_friction_wasm_darcy_weisbach_f32` | fd, l, d, rho, v: f32 | status: i32 |
| `rm_friction_wasm_one_phase_dp` | m, rho, mu, d, roughness, l: f64 | status: i32 |
| `rm_friction_wasm_one_phase_dp_f32` | m, rho, mu, d, roughness, l: f32 | status: i32 |
| `rm_friction_wasm_pipe_pressure_drop` | volume_flow, density, viscosity, diameter, roughness, length, gravity: f64 | status: i32 |
| `rm_friction_wasm_pipe_pressure_drop_f32` | volume_flow, density, viscosity, diameter, roughness, length, gravity: f32 | status: i32 |
| `rm_friction_wasm_record_ptr` | none | f64 record address: u32 (8 f64, then the regime as i32) |
| `rm_friction_wasm_record_ptr_f32` | none | f32 record address: u32 (8 f32, then the regime as i32) |
| `rm_friction_wasm_out_ptr` | none | f64 buffer address: u32 |
| `rm_friction_wasm_out_ptr_f32` | none | f32 buffer address: u32 |
| `rm_friction_wasm_method_count` | none | 34: u32 |
| `rm_friction_wasm_method_name` | method: u32 | nul-terminated text address: u32 |
| `rm_friction_wasm_status_name` | status: i32 | nul-terminated text address: u32 |
| `rm_friction_wasm_version` | none | nul-terminated text address: u32 |
| `rm_friction_wasm_laminar_transition_pipe` | none | 2040.0: f64 |

One instance is for one thread; serialize calls and buffer reads. There is one static `UnsafeCell<Buffers>` allocation with separate f64 and f32 outputs. Each value call supplies a local output to `capi/` and copies it to its precision's buffer only for status 0; errors leave both buffers unchanged. Read a result before another successful call of the same precision. Pointer exports return `ptr as usize as u32`, offsets in the module's exported linear memory. Rust panics trap: `catch_unwind` catches nothing there, and JavaScript receives a `WebAssembly.RuntimeError`.

Statuses pass through unchanged from `capi/`: 0 is success; 2 is no value; 6 is unknown method. Invalid input is `1 + 256 * (k + 1)` with the C function's parameter position: direct two-input functions use re 0 and ed 1; laminar, blasius, prandtl_von_karman_nikuradse and von_karman use their sole input at 0. Explicit dispatch uses method 0, re 1 and ed 2; pressure functions use signature order. Direct calls select the numbered C function without a laminar switch; automatic and explicit dispatch retain C dispatch behavior. Unsupported methods, including numbers above `i32::MAX`, return 6; unsupported method names return `unknown`.

## JavaScript wrapper

`wasm/js/fluid-friction.js` is an ES module for Node 22 and browsers, with no dependencies.
Its exports are `STATUS` (frozen status constants), `METHODS` (34 frozen method names in
method-number order), `LAMINAR_TRANSITION_PIPE` (2040), `FrictionError`, and `load`.
`load(source)` accepts an ArrayBuffer, typed array, or WebAssembly.Module. `load()` with no argument
loads `ricemath_fluid_friction_wasm.wasm` next to `fluid-friction.js` (file read in Node, fetch in a browser).
It instantiates with `{}` and returns `{ version, exports, f64, f32 }`. `exports` exposes
`instance.exports` for expert use. A method-count, method-name, or transition mismatch
throws `Error("module and wrapper do not match")`.

Both `f64` and `f32` have these 42 members. Every input and result is a JavaScript number,
except `method`, which accepts a method name or an integer from 0 through 33.

| Members | Inputs |
|---|---|
| `laminar`, `blasius`, `prandtl_von_karman_nikuradse` | `re` |
| `von_karman` | `ed` |
| `colebrook`, `clamond`, `moody`, `alshul_1952`, `wood_1966` | `re, ed` |
| `churchill_1973`, `eck_1973`, `jain_1976`, `swamee_jain_1976`, `churchill_1977` | `re, ed` |
| `chen_1979`, `round_1980`, `shacham_1980`, `barr_1981` | `re, ed` |
| `zigrang_sylvester_1`, `zigrang_sylvester_2`, `haaland`, `serghides_1`, `serghides_2` | `re, ed` |
| `tsal_1989`, `manadilli_1997`, `romeo_2002`, `sonnad_goudar_2006`, `rao_kumar_2007` | `re, ed` |
| `buzzelli_2008`, `avci_karagoz_2009`, `papaevangelo_2010`, `brkic_2011_1`, `brkic_2011_2`, `fang_2011` | `re, ed` |
| `friction_factor` | `re, ed` |
| `friction_factor_with` | `method, re, ed` |
| `darcy_weisbach` | `fd, l, d, rho, v` |
| `one_phase_dp` | `m, rho, mu, d, roughness, l` |
| `pipe_pressure_drop` | one object: `volume_flow, density, viscosity, diameter, roughness, length, gravity` |
| `rectangular_laminar_product` | `aspect_ratio` |
| `annular_laminar_product` | `radius_ratio` |
| `rectangular_hydraulic_diameter` | `width, height` |
| `annular_hydraulic_diameter` | `inner_radius, outer_radius` |

The four duct members return the laminar Darcy factor times Reynolds number or the hydraulic diameter; an invalid input throws `FrictionError` with the C status. `laminar_transition_pipe` is a getter on the module exports (`rm_friction_wasm_laminar_transition_pipe`, 2040) and is used by the Excel add-in.

`re` is Reynolds number and `ed` is relative roughness. Pressure inputs are friction
factor `fd`, length `l` (m), diameter `d` (m), density `rho` (kg/m³), velocity `v` (m/s),
mass flow `m` (kg/s), dynamic viscosity `mu` (Pa·s), and absolute `roughness` (m).
Members return a Darcy friction factor or pressure drop in Pa. The `f32` calls use the
module's `_f32` exports; WebAssembly rounds their numeric inputs as `Math.fround`.
The wrapper refreshes its output views after memory grows.

A failed calculation throws `FrictionError`: `status` is the full module status,
`code` is the module's status text, and `input` is the invalid input name or `null`.
Its message is, for example, `invalid_input re (status 257)`.
An invalid method throws status 6, code `unknown_method`, input `method`, before any
module call. A trapped Rust panic remains a `WebAssembly.RuntimeError`.
Hand-written declarations in `fluid-friction.d.ts` also export the types `MethodName`,
`Functions`, and `FluidFriction`. The npm package `@ricemath/fluid-friction` ships the `.wasm` file: `wasm/build-npm.sh` stages it in
`wasm/js/` (git-ignored), and `.github/workflows/npm.yml` publishes on a tag `npm-v*`.

## Use from Node

In an ES module at the repository root, read the built module and pass its bytes to `load`:

```js
import { readFileSync } from 'node:fs';
import { load } from './wasm/js/fluid-friction.js';

const bytes = readFileSync('target/wasm32-unknown-unknown/release/ricemath_fluid_friction_wasm.wasm');
const ff = await load(bytes);
console.log(ff.f64.colebrook(1e5, 1e-4));
```

Use `ff.f64` for double precision or `ff.f32` for single precision.
Use `METHODS` with `friction_factor_with` to select a correlation by name.

## Rules

- One instance is for one thread. Serialize calls and output-buffer reads.
- The module imports nothing and allocates nothing at runtime; its output buffers are static.
- A value function returns a number or throws a `FrictionError` with `status`, `code` and `input`.
  The reason text of a Rust `Error` is not given to JavaScript.
- A Rust panic is a `WebAssembly.RuntimeError` (a trap).
- `@ricemath/fluid-friction` in `wasm/js/package.json` is private and not published.
- A browser example page is not made yet.

## Example

Run `wasm/js/example.mjs` from the repository root after the gate has copied the module:

```sh
node wasm/js/example.mjs target/wasm/ricemath_fluid_friction_wasm.wasm
```

The example prints Colebrook in f64, Haaland in f32, all 34 named methods,
a pressure drop in Pa, and the status, code and input of an invalid Reynolds number.
All numeric results come from the module's Rust `libm` calculations.

<!-- expected output of wasm/js/example.mjs -->
```text
0.0185138660774716
0.0182651
laminar 0.000640000000000
colebrook 0.0185138660775
clamond 0.0185138660775
blasius 0.0177924795290
prandtl_von_karman_nikuradse 0.0179897730843
von_karman 0.0119797970833
moody 0.0180918566681
alshul_1952 0.0183829978257
wood_1966 0.0215875705601
churchill_1973 0.0184670869448
eck_1973 0.0177566697349
jain_1976 0.0184365603127
swamee_jain_1976 0.0184524244319
churchill_1977 0.0184626245663
chen_1979 0.0185528175075
round_1980 0.0183147539124
shacham_1980 0.0186064121510
barr_1981 0.0184983603278
zigrang_sylvester_1 0.0186468924260
zigrang_sylvester_2 0.0185002131236
haaland 0.0182650530148
serghides_1 0.0185135898318
serghides_2 0.0184863775607
tsal_1989 0.0183829978257
manadilli_1997 0.0185696464972
romeo_2002 0.0185302912197
sonnad_goudar_2006 0.0185971269898
rao_kumar_2007 0.0119775933460
buzzelli_2008 0.0185139484014
avci_karagoz_2009 0.0185705806107
papaevangelo_2010 0.0185251284215
brkic_2011_1 0.0181245587414
brkic_2011_2 0.0186197454107
fang_2011 0.0184813906830
63.4344732110 Pa
257 invalid_input re
```

## Measured inputs

Plain calls do not change. They take numbers and return a number, as shown above.

If you also know how far each input can be wrong, pass `{ value, stdDev }` in the place of a number. The arguments keep their order, and a plain number is exact. The call then returns `value`, `stdDev`, `gradient` and `warnings`. Both calls below give the same `value` bits:

```js
const f = ff.f64.colebrook(1e5, 1e-4);
// f is a number.

const m = ff.f64.colebrook({ value: 1e5, stdDev: 500 }, 1e-4);
// m.value === f; m.stdDev is the standard deviation of the result;
// m.gradient holds the slope of the result for each input, in the order of the arguments.
```

- The standard deviation has the unit of its value. It must be finite and not negative. Otherwise the call throws a `FrictionError` with `code` `bad_std_dev`, `input` set to the name of the argument and `detail` equal to `std_dev`.
- The inputs are treated as independent: the combined deviation is the square root of the sum of the squares of each slope times its deviation. If two of your inputs share a source of error, they are correlated, and this result is wrong for them. Use the gradient with your own correlations: the variance is the sum over all pairs of `gradient[i] * gradient[j] * correlation[i][j] * stdDev[i] * stdDev[j]`.
- A RiceMath `Uncertain` object is refused with a `TypeError`, because it would lose its correlations here. Pass `{ value, stdDev }` records.
- A value within two standard deviations of a limit of the function, or of a seam where the formula changes, gives `warnings` with `{ kind: "near_limit", input }`. The same text goes to `console.warn`. At a seam the deviation is `u + s`, where `u` is the largest deviation over the nearby sides and `s` is the step of the output. If `s` is more than `0.01 * u`, the result is not available and the call throws a `FrictionError` with `code` `unavailable`.
- `rectangular_laminar_product` and `annular_laminar_product` take plain numbers only.

## Status

| Part | Content | Status |
|---|---|---|
| 1 | crate wasm/: plain C exports over capi/ | done |
| 2 | JavaScript wrapper wasm/js/ | done |
| 3 | gate step under Node | done |
| 4 | fixture replay with equal bits | done |
| 5 | document, example, README | done |

## Tests

Run `nice -n 10 tools/gate.sh`. The step
`WebAssembly: module builds; wrapper smoke test and types check under Node`
builds the release module offline and copies it to
`target/wasm/ricemath_fluid_friction_wasm.wasm`. It skips with a message if Node
or the `wasm32-unknown-unknown` target is missing.

The step `WebAssembly: example of docs/wasm.md, output as in the document`
runs `wasm/js/example.mjs` with the copied module and compares stdout with the
marked `text` block in this document. It requires a nonempty expected block and
fails on any output difference. It uses the same Node and target skip checks.

`node tools/wasm-replay/check-types.mjs <wasm file>` compares wrapper exports,
value declarations, both numeric APIs, instance members and method names.
It also checks the private ES-module package metadata; no TypeScript compiler is needed.

`node tools/wasm-replay/smoke.mjs <wasm file>` checks the import-free module,
both precisions and dispatch forms, reference values, errors and recovery.
It also checks repeated calls, the crate version and the laminar transition.

## Proof of equal bits

The native example `wasm/examples/fixture_results.rs` reads all four fixture files
and calls the Rust core directly. It emits tab-separated input bits, C status codes,
and result bits: `F` for direct friction functions, `W` for method dispatch,
`P` for `one_phase_dp`, and `Q` for `darcy_weisbach`, followed by an `END` count.
Numbers in f32 fixtures are parsed as f64 and then rounded to f32.
For every friction function in both precisions it also emits invalid inputs:
Reynolds numbers 0, -1, NaN and infinity; relative roughness -1e-3, NaN and infinity,
where the function takes that input.

`tools/wasm-replay/replay.mjs` reconstructs inputs with `DataView`, calls the
JavaScript wrapper under Node, and compares each status and each successful
result's bits with the native core. It requires the END count and calls to all
42 members in each precision. For successful direct f64 laminar calls it also
requires `Object.is(value, 64 / re)` in JavaScript.
The gate runs the example and replay offline after building the module.
The replay prints **18,810 calls with equal bits (f64 and f32)** and
**12 laminar values equal to 64 / re in JavaScript**.
