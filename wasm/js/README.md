# @ricemath/fluid-friction, for JavaScript and TypeScript

**Languages:** [Rust](https://github.com/ricemath/ricemath-fluid-friction/blob/main/README.md) | [Go](https://github.com/ricemath/ricemath-fluid-friction/blob/main/go/README.md) | [Python](https://github.com/ricemath/ricemath-fluid-friction/blob/main/python/README.md) | [JavaScript and TypeScript](https://github.com/ricemath/ricemath-fluid-friction/blob/main/wasm/js/README.md) | [C](https://github.com/ricemath/ricemath-fluid-friction/blob/main/docs/c-api.md) | [R](https://github.com/ricemath/ricemath-fluid-friction/blob/main/r/README.md) | [Perl](https://github.com/ricemath/ricemath-fluid-friction/blob/main/docs/perl.md) | [Java](https://github.com/ricemath/ricemath-fluid-friction/blob/main/java/README.md) | [Ada](https://github.com/ricemath/ricemath-fluid-friction/blob/main/docs/ada.md) | [Kotlin](https://github.com/ricemath/ricemath-fluid-friction/blob/main/kotlin/README.md) | [Fortran](https://github.com/ricemath/ricemath-fluid-friction/blob/main/fortran/README.md) | [MATLAB and Octave](https://github.com/ricemath/ricemath-fluid-friction/blob/main/docs/matlab.md) | [C# and .NET](https://github.com/ricemath/ricemath-fluid-friction/blob/main/csharp/README.md) | [Excel](https://github.com/ricemath/ricemath-fluid-friction/blob/main/docs/excel.md) | [PHP](https://github.com/ricemath/ricemath-fluid-friction/blob/main/php/README.md) | [Swift](https://github.com/ricemath/ricemath-fluid-friction/blob/main/swift/README.md) | [Visual Basic](https://github.com/ricemath/ricemath-fluid-friction/blob/main/vb/README.md) | [COBOL](https://github.com/ricemath/ricemath-fluid-friction/blob/main/cobol/README.md)

Water, oil and air rub against the wall of a pipe when they flow. This rubbing wastes some of the push that moves the fluid. This library tells you how strong the rubbing is. It gives you one number, the *friction factor*. It can also turn that number into a *pressure drop*, which is the pressure that the fluid loses along the pipe. An engineer who sizes a pump, a plumber who picks a pipe size, and a student who does homework can all use it. For example, you can ask: "Water flows at 10 kg every second in a smooth pipe that is 0.1 m wide and 1 m long. How much pressure does it lose?" The answer is about 63.4 Pa.

## Install

```sh
npm install @ricemath/fluid-friction
```

- Use Node 22 or later, or a browser with WebAssembly. The package has no native code, so it works on every platform that runs Node 22.
- The package is an ES module only. It has no dependency.
- Import line: `import { load } from '@ricemath/fluid-friction';`
- TypeScript types are in the package (`fluid-friction.d.ts`).

## Quick start

### Node

```js
import { load } from '@ricemath/fluid-friction';

const ff = await load();
console.log(ff.f64.colebrook(1e5, 1e-4));
console.log(ff.f32.haaland(1e5, 1e-4));
console.log(ff.f64.one_phase_dp(10, 1000, 1e-5, 0.1, 0, 1), 'Pa');
```

Prints:

```text
0.018513866077471644
0.01826505735516548
63.43447321097366 Pa
```

### Browser

`load()` with no argument fetches `ricemath_fluid_friction_wasm.wasm` from the folder of `fluid-friction.js`.
When a bundler moves the .wasm file, fetch it yourself and pass the bytes:

```js
import { load } from '@ricemath/fluid-friction';

const bytes = await (await fetch(wasmUrl)).arrayBuffer();
const ff = await load(bytes);
console.log(ff.f64.colebrook(1e5, 1e-4));
```

You can also pass a compiled `WebAssembly.Module` to `load()`.

### An error

```js
import { FrictionError, load } from '@ricemath/fluid-friction';

const ff = await load();
try {
  ff.f64.colebrook(-1, 1e-4);
} catch (error) {
  if (!(error instanceof FrictionError)) throw error;
  console.log(error.status, error.code, error.input);
  console.log(error.message);
}
```

Prints:

```text
257 invalid_input re
invalid_input re (status 257)
```

## Functions

`load()` gives an object `{ version, exports, f64, f32 }`. Use `ff.f64` for double precision and `ff.f32` for single precision.
Both have the same 38 functions. The examples below use the object `ff` of the Node quick start.

| Function | What it does |
|---|---|
| [`laminar`](#laminar) | Tells you the friction factor for slow, smooth flow. |
| [`colebrook`](#colebrook) | Tells you the friction factor for swirling flow in a pipe with a rough wall, from the standard Colebrook equation. |
| [`clamond`](#clamond) | Tells you the friction factor for swirling flow. |
| [`blasius`](#blasius) | Tells you the friction factor for swirling flow in a smooth pipe, with a simple formula. |
| [`prandtl_von_karman_nikuradse`](#prandtl_von_karman_nikuradse) | Tells you the friction factor for swirling flow in a perfectly smooth pipe, from a well known equation. |
| [`von_karman`](#von_karman) | Tells you the friction factor for a very rough pipe when the flow is extremely fast. |
| [`moody`](#moody) | Tells you the friction factor for swirling flow in a rough pipe, with the formula of Moody (1947). You need it when you want to compare this formula with others, or to repeat a published result. |
| [`alshul_1952`](#alshul_1952) | Tells you the friction factor for swirling flow in a rough pipe, with the formula of Alshul (1952). You need it when you want to compare this formula with others, or to repeat a published result. |
| [`wood_1966`](#wood_1966) | Tells you the friction factor for swirling flow in a rough pipe, with the formula of Wood (1966). You need it when you want to compare this formula with others, or to repeat a published result. |
| [`churchill_1973`](#churchill_1973) | Tells you the friction factor for swirling flow in a rough pipe, with the formula of Churchill (1973). You need it when you want to compare this formula with others, or to repeat a published result. |
| [`eck_1973`](#eck_1973) | Tells you the friction factor for swirling flow in a rough pipe, with the formula of Eck (1973). You need it when you want to compare this formula with others, or to repeat a published result. |
| [`jain_1976`](#jain_1976) | Tells you the friction factor for swirling flow in a rough pipe, with the formula of Jain (1976). You need it when you want to compare this formula with others, or to repeat a published result. |
| [`swamee_jain_1976`](#swamee_jain_1976) | Tells you the friction factor for swirling flow in a rough pipe, with the formula of Swamee and Jain (1976). You need it when you want to compare this formula with others, or to repeat a published result. |
| [`churchill_1977`](#churchill_1977) | Tells you the friction factor for swirling flow in a rough pipe, with the formula of Churchill (1977). You need it when you want to compare this formula with others, or to repeat a published result. |
| [`chen_1979`](#chen_1979) | Tells you the friction factor for swirling flow in a rough pipe, with the formula of Chen (1979). You need it when you want to compare this formula with others, or to repeat a published result. |
| [`round_1980`](#round_1980) | Tells you the friction factor for swirling flow in a rough pipe, with the formula of Round (1980). You need it when you want to compare this formula with others, or to repeat a published result. |
| [`shacham_1980`](#shacham_1980) | Tells you the friction factor for swirling flow in a rough pipe, with the formula of Shacham (1980). You need it when you want to compare this formula with others, or to repeat a published result. |
| [`barr_1981`](#barr_1981) | Tells you the friction factor for swirling flow in a rough pipe, with the formula of Barr (1981). You need it when you want to compare this formula with others, or to repeat a published result. |
| [`zigrang_sylvester_1`](#zigrang_sylvester_1) | Tells you the friction factor for swirling flow in a rough pipe, with the formula of Zigrang and Sylvester (1982), first formula. |
| [`zigrang_sylvester_2`](#zigrang_sylvester_2) | Tells you the friction factor for swirling flow in a rough pipe, with the formula of Zigrang and Sylvester (1982), second formula. |
| [`haaland`](#haaland) | Tells you the friction factor for swirling flow in a rough pipe, with the formula of Haaland (1983). You need it when you want to compare this formula with others, or to repeat a published result. |
| [`serghides_1`](#serghides_1) | Tells you the friction factor for swirling flow in a rough pipe, with the formula of Serghides (1984), first formula. |
| [`serghides_2`](#serghides_2) | Tells you the friction factor for swirling flow in a rough pipe, with the formula of Serghides (1984), second formula. |
| [`tsal_1989`](#tsal_1989) | Tells you the friction factor for swirling flow in a rough pipe, with the formula of Tsal (1989). You need it when you want to compare this formula with others, or to repeat a published result. |
| [`manadilli_1997`](#manadilli_1997) | Tells you the friction factor for swirling flow in a rough pipe, with the formula of Manadilli (1997). You need it when you want to compare this formula with others, or to repeat a published result. |
| [`romeo_2002`](#romeo_2002) | Tells you the friction factor for swirling flow in a rough pipe, with the formula of Romeo (2002). You need it when you want to compare this formula with others, or to repeat a published result. |
| [`sonnad_goudar_2006`](#sonnad_goudar_2006) | Tells you the friction factor for swirling flow in a rough pipe, with the formula of Sonnad and Goudar (2006). You need it when you want to compare this formula with others, or to repeat a published result. |
| [`rao_kumar_2007`](#rao_kumar_2007) | Tells you the friction factor for swirling flow in a rough pipe, with the formula of Rao and Kumar (2007). You need it when you want to compare this formula with others, or to repeat a published result. |
| [`buzzelli_2008`](#buzzelli_2008) | Tells you the friction factor for swirling flow in a rough pipe, with the formula of Buzzelli (2008). You need it when you want to compare this formula with others, or to repeat a published result. |
| [`avci_karagoz_2009`](#avci_karagoz_2009) | Tells you the friction factor for swirling flow in a rough pipe, with the formula of Avci and Karagoz (2009). You need it when you want to compare this formula with others, or to repeat a published result. |
| [`papaevangelo_2010`](#papaevangelo_2010) | Tells you the friction factor for swirling flow in a rough pipe, with the formula of Papaevangelo (2010). You need it when you want to compare this formula with others, or to repeat a published result. |
| [`brkic_2011_1`](#brkic_2011_1) | Tells you the friction factor for swirling flow in a rough pipe, with the formula of Brkic (2011), first formula. |
| [`brkic_2011_2`](#brkic_2011_2) | Tells you the friction factor for swirling flow in a rough pipe, with the formula of Brkic (2011), second formula. |
| [`fang_2011`](#fang_2011) | Tells you the friction factor for swirling flow in a rough pipe, with the formula of Fang (2011). You need it when you want to compare this formula with others, or to repeat a published result. |
| [`friction_factor`](#friction_factor) | Tells you the friction factor when you do not care which formula is used. |
| [`friction_factor_with`](#friction_factor_with) | Tells you the friction factor with the method that you pick. |
| [`darcy_weisbach`](#darcy_weisbach) | Tells you how much pressure the fluid loses along a pipe, when you already know the friction factor and the speed. |
| [`one_phase_dp`](#one_phase_dp) | Tells you how much pressure a single liquid or gas loses along a round pipe, when you know how much flows and what the fluid is. |
| [`pipe_pressure_drop`](#pipe_pressure_drop) | Gives you the whole answer for a full straight round pipe in one call: speed, Reynolds number, friction factor, pressure drop, head loss and pumping power. This function is in Rust, C, WebAssembly and Python now. |

Other exports:

- `METHODS`: the 34 method names, in method-number order.
- `STATUS`: the status numbers of the module.
- `LAMINAR_TRANSITION_PIPE`: the Reynolds number 2040. Below it the dispatchers use laminar flow.
- `WASM_FILE`: the name of the .wasm file.

### `laminar`

**In plain words:** Tells you the friction factor for slow, smooth flow. You need it when the Reynolds number is below about 2040.

- **Call:** `ff.f64.laminar(re)` in double precision, `ff.f32.laminar(re)` in single precision.
  The single precision form takes the same inputs and rounds each input and the result to single precision.

**Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `re` | `number` | none | the Reynolds number | a finite number greater than 0. |

- **Result:** `number`, unit none. The Darcy friction factor, a number with no unit, greater than 0.
- **Errors:** `re` is not a finite number or is 0 or less (`FrictionError`, code `invalid_input`). It also fails when the formula gives no positive finite number (`FrictionError`, code `no_value`). Correct the input that `error.input` names.
- **Example:**

```js
console.log(ff.f64.laminar(1500));
console.log(ff.f32.laminar(1500));
```

Prints:

```text
0.042666666666666665
0.04266666620969772
```

- **Method:** It divides 64 by the Reynolds number.

### `colebrook`

**In plain words:** Tells you the friction factor for swirling flow in a pipe with a rough wall, from the standard Colebrook equation. Use it when you want the exact answer and not an estimate.

- **Call:** `ff.f64.colebrook(re, ed)` in double precision, `ff.f32.colebrook(re, ed)` in single precision.
  The single precision form takes the same inputs and rounds each input and the result to single precision.

**Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `re` | `number` | none | the Reynolds number | a finite number greater than 0. |
| `ed` | `number` | none | the relative roughness (roughness divided by diameter) | a finite number of 0 or more. |

- **Result:** `number`, unit none. The Darcy friction factor, a number with no unit, greater than 0.
- **Errors:** `re` or `ed` is not a finite number, `re` is 0 or less, or `ed` is less than 0 (`FrictionError`, code `invalid_input`). It also fails when the formula gives no positive finite number (`FrictionError`, code `no_value`). Correct the input that `error.input` names.
- **Example:**

```js
console.log(ff.f64.colebrook(1e5, 1e-4));
console.log(ff.f32.colebrook(1e5, 1e-4));
```

Prints:

```text
0.018513866077471644
0.018513865768909454
```

- **Method:** It solves the Colebrook equation with the Lambert W function.

### `clamond`

**In plain words:** Tells you the friction factor for swirling flow. It is almost as exact as `colebrook` and it is faster. It is the best choice for most work.

- **Call:** `ff.f64.clamond(re, ed)` in double precision, `ff.f32.clamond(re, ed)` in single precision.
  The single precision form takes the same inputs and rounds each input and the result to single precision.

**Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `re` | `number` | none | the Reynolds number | a finite number greater than 0. |
| `ed` | `number` | none | the relative roughness (roughness divided by diameter) | a finite number of 0 or more. |

- **Result:** `number`, unit none. The Darcy friction factor, a number with no unit, greater than 0.
- **Errors:** `re` or `ed` is not a finite number, `re` is 0 or less, or `ed` is less than 0 (`FrictionError`, code `invalid_input`). It also fails when the formula gives no positive finite number (`FrictionError`, code `no_value`). Correct the input that `error.input` names.
- **Example:**

```js
console.log(ff.f64.clamond(1e5, 1e-4));
console.log(ff.f32.clamond(1e5, 1e-4));
```

Prints:

```text
0.01851386607747165
0.018513863906264305
```

- **Method:** It solves the Colebrook equation with a short, fast series of steps (the method of Clamond).

### `blasius`

**In plain words:** Tells you the friction factor for swirling flow in a smooth pipe, with a simple formula. Use it when the wall is very smooth.

- **Call:** `ff.f64.blasius(re)` in double precision, `ff.f32.blasius(re)` in single precision.
  The single precision form takes the same inputs and rounds each input and the result to single precision.

**Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `re` | `number` | none | the Reynolds number | a finite number greater than 0. The formula was made for 3000 to 200000. |

- **Result:** `number`, unit none. The Darcy friction factor, a number with no unit, greater than 0. It ignores the roughness.
- **Errors:** `re` is not a finite number or is 0 or less (`FrictionError`, code `invalid_input`). It also fails when the formula gives no positive finite number (`FrictionError`, code `no_value`). Correct the input that `error.input` names.
- **Example:**

```js
console.log(ff.f64.blasius(1e5));
console.log(ff.f32.blasius(1e5));
```

Prints:

```text
0.017792479529022645
0.017792480066418648
```

- **Method:** It divides 0.3164 by the fourth root of the Reynolds number.

### `prandtl_von_karman_nikuradse`

**In plain words:** Tells you the friction factor for swirling flow in a perfectly smooth pipe, from a well known equation. Use it when you need a smooth-pipe value that is more exact than `blasius`.

- **Call:** `ff.f64.prandtl_von_karman_nikuradse(re)` in double precision, `ff.f32.prandtl_von_karman_nikuradse(re)` in single precision.
  The single precision form takes the same inputs and rounds each input and the result to single precision.

**Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `re` | `number` | none | the Reynolds number | a finite number greater than 0. |

- **Result:** `number`, unit none. The Darcy friction factor, a number with no unit, greater than 0. It ignores the roughness.
- **Errors:** `re` is not a finite number or is 0 or less (`FrictionError`, code `invalid_input`). It also fails when the formula gives no positive finite number (`FrictionError`, code `no_value`). Correct the input that `error.input` names.
- **Example:**

```js
console.log(ff.f64.prandtl_von_karman_nikuradse(1e5));
console.log(ff.f32.prandtl_von_karman_nikuradse(1e5));
```

Prints:

```text
0.017989773084273842
0.01798977330327034
```

- **Method:** It solves the Prandtl-von Karman-Nikuradse equation with the Lambert W function.

### `von_karman`

**In plain words:** Tells you the friction factor for a very rough pipe when the flow is extremely fast. At that point only the roughness matters, and the speed does not.

- **Call:** `ff.f64.von_karman(ed)` in double precision, `ff.f32.von_karman(ed)` in single precision.
  The single precision form takes the same inputs and rounds each input and the result to single precision.

**Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `ed` | `number` | none | the relative roughness (roughness divided by diameter) | a finite number of 0 or more. The value 0 gives no result. |

- **Result:** `number`, unit none. The Darcy friction factor, a number with no unit, greater than 0.
- **Errors:** `ed` is not a finite number or is less than 0 (`FrictionError`, code `invalid_input`). It also fails when the formula gives no positive finite number, for example when `ed` is 0 (`FrictionError`, code `no_value`). Correct the input that `error.input` names.
- **Example:**

```js
console.log(ff.f64.von_karman(1e-4));
console.log(ff.f32.von_karman(1e-4));
```

Prints:

```text
0.011979797083255311
0.01197979785501957
```

- **Method:** It uses the von Karman equation, which depends only on the relative roughness.

### `moody`

**In plain words:** Tells you the friction factor for swirling flow in a rough pipe, with the formula of Moody (1947). You need it when you want to compare this formula with others, or to repeat a published result.

- **Call:** `ff.f64.moody(re, ed)` in double precision, `ff.f32.moody(re, ed)` in single precision.
  The single precision form takes the same inputs and rounds each input and the result to single precision.

**Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `re` | `number` | none | the Reynolds number | a finite number greater than 0. Best range: 4000 to 100 million; roughness 0 to below 0.01. |
| `ed` | `number` | none | the relative roughness (roughness divided by diameter) | a finite number of 0 or more. |

- **Result:** `number`, unit none. The Darcy friction factor, a number with no unit, greater than 0.
- **Errors:** `re` or `ed` is not a finite number, `re` is 0 or less, or `ed` is less than 0 (`FrictionError`, code `invalid_input`). It also fails when the formula gives no positive finite number (`FrictionError`, code `no_value`). Correct the input that `error.input` names.
- **Example:**

```js
console.log(ff.f64.moody(1e5, 1e-4));
console.log(ff.f32.moody(1e5, 1e-4));
```

Prints:

```text
0.01809185666808665
0.018091855570673943
```

- **Method:** It uses the formula of Moody (1947), written as one expression.

### `alshul_1952`

**In plain words:** Tells you the friction factor for swirling flow in a rough pipe, with the formula of Alshul (1952). You need it when you want to compare this formula with others, or to repeat a published result.

- **Call:** `ff.f64.alshul_1952(re, ed)` in double precision, `ff.f32.alshul_1952(re, ed)` in single precision.
  The single precision form takes the same inputs and rounds each input and the result to single precision.

**Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `re` | `number` | none | the Reynolds number | a finite number greater than 0. The author gave no range. |
| `ed` | `number` | none | the relative roughness (roughness divided by diameter) | a finite number of 0 or more. |

- **Result:** `number`, unit none. The Darcy friction factor, a number with no unit, greater than 0.
- **Errors:** `re` or `ed` is not a finite number, `re` is 0 or less, or `ed` is less than 0 (`FrictionError`, code `invalid_input`). It also fails when the formula gives no positive finite number (`FrictionError`, code `no_value`). Correct the input that `error.input` names.
- **Example:**

```js
console.log(ff.f64.alshul_1952(1e5, 1e-4));
console.log(ff.f32.alshul_1952(1e5, 1e-4));
```

Prints:

```text
0.018382997825686878
0.018382998183369637
```

- **Method:** It uses the formula of Alshul (1952), written as one expression.

### `wood_1966`

**In plain words:** Tells you the friction factor for swirling flow in a rough pipe, with the formula of Wood (1966). You need it when you want to compare this formula with others, or to repeat a published result.

- **Call:** `ff.f64.wood_1966(re, ed)` in double precision, `ff.f32.wood_1966(re, ed)` in single precision.
  The single precision form takes the same inputs and rounds each input and the result to single precision.

**Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `re` | `number` | none | the Reynolds number | a finite number greater than 0. Best range: 4000 to 50 million; roughness 0.00001 to 0.04. |
| `ed` | `number` | none | the relative roughness (roughness divided by diameter) | a finite number of 0 or more. |

- **Result:** `number`, unit none. The Darcy friction factor, a number with no unit, greater than 0.
- **Errors:** `re` or `ed` is not a finite number, `re` is 0 or less, or `ed` is less than 0 (`FrictionError`, code `invalid_input`). It also fails when the formula gives no positive finite number (`FrictionError`, code `no_value`). Correct the input that `error.input` names.
- **Example:**

```js
console.log(ff.f64.wood_1966(1e5, 1e-4));
console.log(ff.f32.wood_1966(1e5, 1e-4));
```

Prints:

```text
0.02158757056009076
0.021587569266557693
```

- **Method:** It uses the formula of Wood (1966), written as one expression.

### `churchill_1973`

**In plain words:** Tells you the friction factor for swirling flow in a rough pipe, with the formula of Churchill (1973). You need it when you want to compare this formula with others, or to repeat a published result.

- **Call:** `ff.f64.churchill_1973(re, ed)` in double precision, `ff.f32.churchill_1973(re, ed)` in single precision.
  The single precision form takes the same inputs and rounds each input and the result to single precision.

**Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `re` | `number` | none | the Reynolds number | a finite number greater than 0. The author gave no range. |
| `ed` | `number` | none | the relative roughness (roughness divided by diameter) | a finite number of 0 or more. |

- **Result:** `number`, unit none. The Darcy friction factor, a number with no unit, greater than 0.
- **Errors:** `re` or `ed` is not a finite number, `re` is 0 or less, or `ed` is less than 0 (`FrictionError`, code `invalid_input`). It also fails when the formula gives no positive finite number (`FrictionError`, code `no_value`). Correct the input that `error.input` names.
- **Example:**

```js
console.log(ff.f64.churchill_1973(1e5, 1e-4));
console.log(ff.f32.churchill_1973(1e5, 1e-4));
```

Prints:

```text
0.01846708694482294
0.01846708543598652
```

- **Method:** It uses the formula of Churchill (1973), written as one expression.

### `eck_1973`

**In plain words:** Tells you the friction factor for swirling flow in a rough pipe, with the formula of Eck (1973). You need it when you want to compare this formula with others, or to repeat a published result.

- **Call:** `ff.f64.eck_1973(re, ed)` in double precision, `ff.f32.eck_1973(re, ed)` in single precision.
  The single precision form takes the same inputs and rounds each input and the result to single precision.

**Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `re` | `number` | none | the Reynolds number | a finite number greater than 0. The author gave no range. |
| `ed` | `number` | none | the relative roughness (roughness divided by diameter) | a finite number of 0 or more. |

- **Result:** `number`, unit none. The Darcy friction factor, a number with no unit, greater than 0.
- **Errors:** `re` or `ed` is not a finite number, `re` is 0 or less, or `ed` is less than 0 (`FrictionError`, code `invalid_input`). It also fails when the formula gives no positive finite number (`FrictionError`, code `no_value`). Correct the input that `error.input` names.
- **Example:**

```js
console.log(ff.f64.eck_1973(1e5, 1e-4));
console.log(ff.f32.eck_1973(1e5, 1e-4));
```

Prints:

```text
0.01775666973488564
0.017756668850779533
```

- **Method:** It uses the formula of Eck (1973), written as one expression.

### `jain_1976`

**In plain words:** Tells you the friction factor for swirling flow in a rough pipe, with the formula of Jain (1976). You need it when you want to compare this formula with others, or to repeat a published result.

- **Call:** `ff.f64.jain_1976(re, ed)` in double precision, `ff.f32.jain_1976(re, ed)` in single precision.
  The single precision form takes the same inputs and rounds each input and the result to single precision.

**Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `re` | `number` | none | the Reynolds number | a finite number greater than 0. Best range: 5000 to 10 million; roughness 0.00004 to 0.05. |
| `ed` | `number` | none | the relative roughness (roughness divided by diameter) | a finite number of 0 or more. |

- **Result:** `number`, unit none. The Darcy friction factor, a number with no unit, greater than 0.
- **Errors:** `re` or `ed` is not a finite number, `re` is 0 or less, or `ed` is less than 0 (`FrictionError`, code `invalid_input`). It also fails when the formula gives no positive finite number (`FrictionError`, code `no_value`). Correct the input that `error.input` names.
- **Example:**

```js
console.log(ff.f64.jain_1976(1e5, 1e-4));
console.log(ff.f32.jain_1976(1e5, 1e-4));
```

Prints:

```text
0.018436560312693324
0.01843656226992607
```

- **Method:** It uses the formula of Jain (1976), written as one expression.

### `swamee_jain_1976`

**In plain words:** Tells you the friction factor for swirling flow in a rough pipe, with the formula of Swamee and Jain (1976). You need it when you want to compare this formula with others, or to repeat a published result.

- **Call:** `ff.f64.swamee_jain_1976(re, ed)` in double precision, `ff.f32.swamee_jain_1976(re, ed)` in single precision.
  The single precision form takes the same inputs and rounds each input and the result to single precision.

**Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `re` | `number` | none | the Reynolds number | a finite number greater than 0. Best range: 5000 to 100 million; roughness 0.000001 to 0.05. |
| `ed` | `number` | none | the relative roughness (roughness divided by diameter) | a finite number of 0 or more. |

- **Result:** `number`, unit none. The Darcy friction factor, a number with no unit, greater than 0.
- **Errors:** `re` or `ed` is not a finite number, `re` is 0 or less, or `ed` is less than 0 (`FrictionError`, code `invalid_input`). It also fails when the formula gives no positive finite number (`FrictionError`, code `no_value`). Correct the input that `error.input` names.
- **Example:**

```js
console.log(ff.f64.swamee_jain_1976(1e5, 1e-4));
console.log(ff.f32.swamee_jain_1976(1e5, 1e-4));
```

Prints:

```text
0.018452424431901808
0.018452424556016922
```

- **Method:** It uses the formula of Swamee and Jain (1976), written as one expression.

### `churchill_1977`

**In plain words:** Tells you the friction factor for swirling flow in a rough pipe, with the formula of Churchill (1977). You need it when you want to compare this formula with others, or to repeat a published result.

- **Call:** `ff.f64.churchill_1977(re, ed)` in double precision, `ff.f32.churchill_1977(re, ed)` in single precision.
  The single precision form takes the same inputs and rounds each input and the result to single precision.

**Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `re` | `number` | none | the Reynolds number | a finite number greater than 0. The author gave no range. |
| `ed` | `number` | none | the relative roughness (roughness divided by diameter) | a finite number of 0 or more. |

- **Result:** `number`, unit none. The Darcy friction factor, a number with no unit, greater than 0.
- **Errors:** `re` or `ed` is not a finite number, `re` is 0 or less, or `ed` is less than 0 (`FrictionError`, code `invalid_input`). It also fails when the formula gives no positive finite number (`FrictionError`, code `no_value`). Correct the input that `error.input` names.
- **Example:**

```js
console.log(ff.f64.churchill_1977(1e5, 1e-4));
console.log(ff.f32.churchill_1977(1e5, 1e-4));
```

Prints:

```text
0.018462624566280075
0.01846262440085411
```

- **Method:** It uses the formula of Churchill (1977), written as one expression.

### `chen_1979`

**In plain words:** Tells you the friction factor for swirling flow in a rough pipe, with the formula of Chen (1979). You need it when you want to compare this formula with others, or to repeat a published result.

- **Call:** `ff.f64.chen_1979(re, ed)` in double precision, `ff.f32.chen_1979(re, ed)` in single precision.
  The single precision form takes the same inputs and rounds each input and the result to single precision.

**Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `re` | `number` | none | the Reynolds number | a finite number greater than 0. Best range: 4000 to 400 million; roughness 0.0000001 to 0.05. |
| `ed` | `number` | none | the relative roughness (roughness divided by diameter) | a finite number of 0 or more. |

- **Result:** `number`, unit none. The Darcy friction factor, a number with no unit, greater than 0.
- **Errors:** `re` or `ed` is not a finite number, `re` is 0 or less, or `ed` is less than 0 (`FrictionError`, code `invalid_input`). It also fails when the formula gives no positive finite number (`FrictionError`, code `no_value`). Correct the input that `error.input` names.
- **Example:**

```js
console.log(ff.f64.chen_1979(1e5, 1e-4));
console.log(ff.f32.chen_1979(1e5, 1e-4));
```

Prints:

```text
0.01855281750747213
0.018552817404270172
```

- **Method:** It uses the formula of Chen (1979), written as one expression.

### `round_1980`

**In plain words:** Tells you the friction factor for swirling flow in a rough pipe, with the formula of Round (1980). You need it when you want to compare this formula with others, or to repeat a published result.

- **Call:** `ff.f64.round_1980(re, ed)` in double precision, `ff.f32.round_1980(re, ed)` in single precision.
  The single precision form takes the same inputs and rounds each input and the result to single precision.

**Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `re` | `number` | none | the Reynolds number | a finite number greater than 0. Best range: 4000 to 400 million; roughness 0 to 0.05. |
| `ed` | `number` | none | the relative roughness (roughness divided by diameter) | a finite number of 0 or more. |

- **Result:** `number`, unit none. The Darcy friction factor, a number with no unit, greater than 0.
- **Errors:** `re` or `ed` is not a finite number, `re` is 0 or less, or `ed` is less than 0 (`FrictionError`, code `invalid_input`). It also fails when the formula gives no positive finite number (`FrictionError`, code `no_value`). Correct the input that `error.input` names.
- **Example:**

```js
console.log(ff.f64.round_1980(1e5, 1e-4));
console.log(ff.f32.round_1980(1e5, 1e-4));
```

Prints:

```text
0.01831475391244354
0.018314756453037262
```

- **Method:** It uses the formula of Round (1980), written as one expression.

### `shacham_1980`

**In plain words:** Tells you the friction factor for swirling flow in a rough pipe, with the formula of Shacham (1980). You need it when you want to compare this formula with others, or to repeat a published result.

- **Call:** `ff.f64.shacham_1980(re, ed)` in double precision, `ff.f32.shacham_1980(re, ed)` in single precision.
  The single precision form takes the same inputs and rounds each input and the result to single precision.

**Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `re` | `number` | none | the Reynolds number | a finite number greater than 0. Best range: 4000 to 400 million. |
| `ed` | `number` | none | the relative roughness (roughness divided by diameter) | a finite number of 0 or more. |

- **Result:** `number`, unit none. The Darcy friction factor, a number with no unit, greater than 0.
- **Errors:** `re` or `ed` is not a finite number, `re` is 0 or less, or `ed` is less than 0 (`FrictionError`, code `invalid_input`). It also fails when the formula gives no positive finite number (`FrictionError`, code `no_value`). Correct the input that `error.input` names.
- **Example:**

```js
console.log(ff.f64.shacham_1980(1e5, 1e-4));
console.log(ff.f32.shacham_1980(1e5, 1e-4));
```

Prints:

```text
0.01860641215097828
0.018606411293148994
```

- **Method:** It uses the formula of Shacham (1980), written as one expression.

### `barr_1981`

**In plain words:** Tells you the friction factor for swirling flow in a rough pipe, with the formula of Barr (1981). You need it when you want to compare this formula with others, or to repeat a published result.

- **Call:** `ff.f64.barr_1981(re, ed)` in double precision, `ff.f32.barr_1981(re, ed)` in single precision.
  The single precision form takes the same inputs and rounds each input and the result to single precision.

**Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `re` | `number` | none | the Reynolds number | a finite number greater than 0. The author gave no range. |
| `ed` | `number` | none | the relative roughness (roughness divided by diameter) | a finite number of 0 or more. |

- **Result:** `number`, unit none. The Darcy friction factor, a number with no unit, greater than 0.
- **Errors:** `re` or `ed` is not a finite number, `re` is 0 or less, or `ed` is less than 0 (`FrictionError`, code `invalid_input`). It also fails when the formula gives no positive finite number (`FrictionError`, code `no_value`). Correct the input that `error.input` names.
- **Example:**

```js
console.log(ff.f64.barr_1981(1e5, 1e-4));
console.log(ff.f32.barr_1981(1e5, 1e-4));
```

Prints:

```text
0.01849836032779929
0.018498359248042107
```

- **Method:** It uses the formula of Barr (1981), written as one expression.

### `zigrang_sylvester_1`

**In plain words:** Tells you the friction factor for swirling flow in a rough pipe, with the formula of Zigrang and Sylvester (1982), first formula. You need it when you want to compare this formula with others, or to repeat a published result.

- **Call:** `ff.f64.zigrang_sylvester_1(re, ed)` in double precision, `ff.f32.zigrang_sylvester_1(re, ed)` in single precision.
  The single precision form takes the same inputs and rounds each input and the result to single precision.

**Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `re` | `number` | none | the Reynolds number | a finite number greater than 0. Best range: 4000 to 100 million; roughness 0.00004 to 0.05. |
| `ed` | `number` | none | the relative roughness (roughness divided by diameter) | a finite number of 0 or more. |

- **Result:** `number`, unit none. The Darcy friction factor, a number with no unit, greater than 0.
- **Errors:** `re` or `ed` is not a finite number, `re` is 0 or less, or `ed` is less than 0 (`FrictionError`, code `invalid_input`). It also fails when the formula gives no positive finite number (`FrictionError`, code `no_value`). Correct the input that `error.input` names.
- **Example:**

```js
console.log(ff.f64.zigrang_sylvester_1(1e5, 1e-4));
console.log(ff.f32.zigrang_sylvester_1(1e5, 1e-4));
```

Prints:

```text
0.018646892425980794
0.01864689029753208
```

- **Method:** It uses the formula of Zigrang and Sylvester (1982), first formula, written as one expression.

### `zigrang_sylvester_2`

**In plain words:** Tells you the friction factor for swirling flow in a rough pipe, with the formula of Zigrang and Sylvester (1982), second formula. You need it when you want to compare this formula with others, or to repeat a published result.

- **Call:** `ff.f64.zigrang_sylvester_2(re, ed)` in double precision, `ff.f32.zigrang_sylvester_2(re, ed)` in single precision.
  The single precision form takes the same inputs and rounds each input and the result to single precision.

**Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `re` | `number` | none | the Reynolds number | a finite number greater than 0. Best range: 4000 to 100 million; roughness 0.00004 to 0.05. |
| `ed` | `number` | none | the relative roughness (roughness divided by diameter) | a finite number of 0 or more. |

- **Result:** `number`, unit none. The Darcy friction factor, a number with no unit, greater than 0.
- **Errors:** `re` or `ed` is not a finite number, `re` is 0 or less, or `ed` is less than 0 (`FrictionError`, code `invalid_input`). It also fails when the formula gives no positive finite number (`FrictionError`, code `no_value`). Correct the input that `error.input` names.
- **Example:**

```js
console.log(ff.f64.zigrang_sylvester_2(1e5, 1e-4));
console.log(ff.f32.zigrang_sylvester_2(1e5, 1e-4));
```

Prints:

```text
0.01850021312358548
0.01850021444261074
```

- **Method:** It uses the formula of Zigrang and Sylvester (1982), second formula, written as one expression.

### `haaland`

**In plain words:** Tells you the friction factor for swirling flow in a rough pipe, with the formula of Haaland (1983). You need it when you want to compare this formula with others, or to repeat a published result.

- **Call:** `ff.f64.haaland(re, ed)` in double precision, `ff.f32.haaland(re, ed)` in single precision.
  The single precision form takes the same inputs and rounds each input and the result to single precision.

**Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `re` | `number` | none | the Reynolds number | a finite number greater than 0. Best range: 4000 to 100 million; roughness 0.000001 to 0.05. |
| `ed` | `number` | none | the relative roughness (roughness divided by diameter) | a finite number of 0 or more. |

- **Result:** `number`, unit none. The Darcy friction factor, a number with no unit, greater than 0.
- **Errors:** `re` or `ed` is not a finite number, `re` is 0 or less, or `ed` is less than 0 (`FrictionError`, code `invalid_input`). It also fails when the formula gives no positive finite number (`FrictionError`, code `no_value`). Correct the input that `error.input` names.
- **Example:**

```js
console.log(ff.f64.haaland(1e5, 1e-4));
console.log(ff.f32.haaland(1e5, 1e-4));
```

Prints:

```text
0.018265053014793857
0.01826505735516548
```

- **Method:** It uses the formula of Haaland (1983), written as one expression.

### `serghides_1`

**In plain words:** Tells you the friction factor for swirling flow in a rough pipe, with the formula of Serghides (1984), first formula. You need it when you want to compare this formula with others, or to repeat a published result.

- **Call:** `ff.f64.serghides_1(re, ed)` in double precision, `ff.f32.serghides_1(re, ed)` in single precision.
  The single precision form takes the same inputs and rounds each input and the result to single precision.

**Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `re` | `number` | none | the Reynolds number | a finite number greater than 0. The author gave no range. |
| `ed` | `number` | none | the relative roughness (roughness divided by diameter) | a finite number of 0 or more. |

- **Result:** `number`, unit none. The Darcy friction factor, a number with no unit, greater than 0.
- **Errors:** `re` or `ed` is not a finite number, `re` is 0 or less, or `ed` is less than 0 (`FrictionError`, code `invalid_input`). It also fails when the formula gives no positive finite number (`FrictionError`, code `no_value`). Correct the input that `error.input` names.
- **Example:**

```js
console.log(ff.f64.serghides_1(1e5, 1e-4));
console.log(ff.f32.serghides_1(1e5, 1e-4));
```

Prints:

```text
0.01851358983180063
0.018513590097427368
```

- **Method:** It uses the formula of Serghides (1984), first formula, written as one expression.

### `serghides_2`

**In plain words:** Tells you the friction factor for swirling flow in a rough pipe, with the formula of Serghides (1984), second formula. You need it when you want to compare this formula with others, or to repeat a published result.

- **Call:** `ff.f64.serghides_2(re, ed)` in double precision, `ff.f32.serghides_2(re, ed)` in single precision.
  The single precision form takes the same inputs and rounds each input and the result to single precision.

**Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `re` | `number` | none | the Reynolds number | a finite number greater than 0. The author gave no range. |
| `ed` | `number` | none | the relative roughness (roughness divided by diameter) | a finite number of 0 or more. |

- **Result:** `number`, unit none. The Darcy friction factor, a number with no unit, greater than 0.
- **Errors:** `re` or `ed` is not a finite number, `re` is 0 or less, or `ed` is less than 0 (`FrictionError`, code `invalid_input`). It also fails when the formula gives no positive finite number (`FrictionError`, code `no_value`). Correct the input that `error.input` names.
- **Example:**

```js
console.log(ff.f64.serghides_2(1e5, 1e-4));
console.log(ff.f32.serghides_2(1e5, 1e-4));
```

Prints:

```text
0.018486377560664482
0.018486376851797104
```

- **Method:** It uses the formula of Serghides (1984), second formula, written as one expression.

### `tsal_1989`

**In plain words:** Tells you the friction factor for swirling flow in a rough pipe, with the formula of Tsal (1989). You need it when you want to compare this formula with others, or to repeat a published result.

- **Call:** `ff.f64.tsal_1989(re, ed)` in double precision, `ff.f32.tsal_1989(re, ed)` in single precision.
  The single precision form takes the same inputs and rounds each input and the result to single precision.

**Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `re` | `number` | none | the Reynolds number | a finite number greater than 0. Best range: 4000 to 100 million; roughness 0 to 0.05. |
| `ed` | `number` | none | the relative roughness (roughness divided by diameter) | a finite number of 0 or more. |

- **Result:** `number`, unit none. The Darcy friction factor, a number with no unit, greater than 0.
- **Errors:** `re` or `ed` is not a finite number, `re` is 0 or less, or `ed` is less than 0 (`FrictionError`, code `invalid_input`). It also fails when the formula gives no positive finite number (`FrictionError`, code `no_value`). Correct the input that `error.input` names.
- **Example:**

```js
console.log(ff.f64.tsal_1989(1e5, 1e-4));
console.log(ff.f32.tsal_1989(1e5, 1e-4));
```

Prints:

```text
0.018382997825686878
0.018382998183369637
```

- **Method:** It uses the formula of Tsal (1989), written as one expression.

### `manadilli_1997`

**In plain words:** Tells you the friction factor for swirling flow in a rough pipe, with the formula of Manadilli (1997). You need it when you want to compare this formula with others, or to repeat a published result.

- **Call:** `ff.f64.manadilli_1997(re, ed)` in double precision, `ff.f32.manadilli_1997(re, ed)` in single precision.
  The single precision form takes the same inputs and rounds each input and the result to single precision.

**Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `re` | `number` | none | the Reynolds number | a finite number greater than 0. Best range: 5245 to 100 million; roughness 0 to 0.05. |
| `ed` | `number` | none | the relative roughness (roughness divided by diameter) | a finite number of 0 or more. |

- **Result:** `number`, unit none. The Darcy friction factor, a number with no unit, greater than 0.
- **Errors:** `re` or `ed` is not a finite number, `re` is 0 or less, or `ed` is less than 0 (`FrictionError`, code `invalid_input`). It also fails when the formula gives no positive finite number (`FrictionError`, code `no_value`). Correct the input that `error.input` names.
- **Example:**

```js
console.log(ff.f64.manadilli_1997(1e5, 1e-4));
console.log(ff.f32.manadilli_1997(1e5, 1e-4));
```

Prints:

```text
0.01856964649724108
0.01856965199112892
```

- **Method:** It uses the formula of Manadilli (1997), written as one expression.

### `romeo_2002`

**In plain words:** Tells you the friction factor for swirling flow in a rough pipe, with the formula of Romeo (2002). You need it when you want to compare this formula with others, or to repeat a published result.

- **Call:** `ff.f64.romeo_2002(re, ed)` in double precision, `ff.f32.romeo_2002(re, ed)` in single precision.
  The single precision form takes the same inputs and rounds each input and the result to single precision.

**Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `re` | `number` | none | the Reynolds number | a finite number greater than 0. Best range: 3000 to 150 million; roughness 0 to 0.05. |
| `ed` | `number` | none | the relative roughness (roughness divided by diameter) | a finite number of 0 or more. |

- **Result:** `number`, unit none. The Darcy friction factor, a number with no unit, greater than 0.
- **Errors:** `re` or `ed` is not a finite number, `re` is 0 or less, or `ed` is less than 0 (`FrictionError`, code `invalid_input`). It also fails when the formula gives no positive finite number (`FrictionError`, code `no_value`). Correct the input that `error.input` names.
- **Example:**

```js
console.log(ff.f64.romeo_2002(1e5, 1e-4));
console.log(ff.f32.romeo_2002(1e5, 1e-4));
```

Prints:

```text
0.018530291219676177
0.018530290573835373
```

- **Method:** It uses the formula of Romeo (2002), written as one expression.

### `sonnad_goudar_2006`

**In plain words:** Tells you the friction factor for swirling flow in a rough pipe, with the formula of Sonnad and Goudar (2006). You need it when you want to compare this formula with others, or to repeat a published result.

- **Call:** `ff.f64.sonnad_goudar_2006(re, ed)` in double precision, `ff.f32.sonnad_goudar_2006(re, ed)` in single precision.
  The single precision form takes the same inputs and rounds each input and the result to single precision.

**Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `re` | `number` | none | the Reynolds number | a finite number greater than 0. Best range: 4000 to 100 million; roughness 0.000001 to 0.05. |
| `ed` | `number` | none | the relative roughness (roughness divided by diameter) | a finite number of 0 or more. |

- **Result:** `number`, unit none. The Darcy friction factor, a number with no unit, greater than 0.
- **Errors:** `re` or `ed` is not a finite number, `re` is 0 or less, or `ed` is less than 0 (`FrictionError`, code `invalid_input`). It also fails when the formula gives no positive finite number (`FrictionError`, code `no_value`). Correct the input that `error.input` names.
- **Example:**

```js
console.log(ff.f64.sonnad_goudar_2006(1e5, 1e-4));
console.log(ff.f32.sonnad_goudar_2006(1e5, 1e-4));
```

Prints:

```text
0.018597126989816203
0.018597127869725227
```

- **Method:** It uses the formula of Sonnad and Goudar (2006), written as one expression.

### `rao_kumar_2007`

**In plain words:** Tells you the friction factor for swirling flow in a rough pipe, with the formula of Rao and Kumar (2007). You need it when you want to compare this formula with others, or to repeat a published result.

- **Call:** `ff.f64.rao_kumar_2007(re, ed)` in double precision, `ff.f32.rao_kumar_2007(re, ed)` in single precision.
  The single precision form takes the same inputs and rounds each input and the result to single precision.

**Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `re` | `number` | none | the Reynolds number | a finite number greater than 0. The author gave no range. |
| `ed` | `number` | none | the relative roughness (roughness divided by diameter) | a finite number of 0 or more. |

- **Result:** `number`, unit none. The Darcy friction factor, a number with no unit, greater than 0.
- **Errors:** `re` or `ed` is not a finite number, `re` is 0 or less, or `ed` is less than 0 (`FrictionError`, code `invalid_input`). It also fails when the formula gives no positive finite number (`FrictionError`, code `no_value`). Correct the input that `error.input` names.
- **Example:**

```js
console.log(ff.f64.rao_kumar_2007(1e5, 1e-4));
console.log(ff.f32.rao_kumar_2007(1e5, 1e-4));
```

Prints:

```text
0.011977593346009256
0.01197759248316288
```

- **Method:** It uses the formula of Rao and Kumar (2007), written as one expression.

### `buzzelli_2008`

**In plain words:** Tells you the friction factor for swirling flow in a rough pipe, with the formula of Buzzelli (2008). You need it when you want to compare this formula with others, or to repeat a published result.

- **Call:** `ff.f64.buzzelli_2008(re, ed)` in double precision, `ff.f32.buzzelli_2008(re, ed)` in single precision.
  The single precision form takes the same inputs and rounds each input and the result to single precision.

**Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `re` | `number` | none | the Reynolds number | a finite number greater than 0. The author gave no range. |
| `ed` | `number` | none | the relative roughness (roughness divided by diameter) | a finite number of 0 or more. |

- **Result:** `number`, unit none. The Darcy friction factor, a number with no unit, greater than 0.
- **Errors:** `re` or `ed` is not a finite number, `re` is 0 or less, or `ed` is less than 0 (`FrictionError`, code `invalid_input`). It also fails when the formula gives no positive finite number (`FrictionError`, code `no_value`). Correct the input that `error.input` names.
- **Example:**

```js
console.log(ff.f64.buzzelli_2008(1e5, 1e-4));
console.log(ff.f32.buzzelli_2008(1e5, 1e-4));
```

Prints:

```text
0.01851394840136528
0.01851394772529602
```

- **Method:** It uses the formula of Buzzelli (2008), written as one expression.

### `avci_karagoz_2009`

**In plain words:** Tells you the friction factor for swirling flow in a rough pipe, with the formula of Avci and Karagoz (2009). You need it when you want to compare this formula with others, or to repeat a published result.

- **Call:** `ff.f64.avci_karagoz_2009(re, ed)` in double precision, `ff.f32.avci_karagoz_2009(re, ed)` in single precision.
  The single precision form takes the same inputs and rounds each input and the result to single precision.

**Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `re` | `number` | none | the Reynolds number | a finite number greater than 0. The author gave no range. |
| `ed` | `number` | none | the relative roughness (roughness divided by diameter) | a finite number of 0 or more. |

- **Result:** `number`, unit none. The Darcy friction factor, a number with no unit, greater than 0.
- **Errors:** `re` or `ed` is not a finite number, `re` is 0 or less, or `ed` is less than 0 (`FrictionError`, code `invalid_input`). It also fails when the formula gives no positive finite number (`FrictionError`, code `no_value`). Correct the input that `error.input` names.
- **Example:**

```js
console.log(ff.f64.avci_karagoz_2009(1e5, 1e-4));
console.log(ff.f32.avci_karagoz_2009(1e5, 1e-4));
```

Prints:

```text
0.018570580610664987
0.01857057772576809
```

- **Method:** It uses the formula of Avci and Karagoz (2009), written as one expression.

### `papaevangelo_2010`

**In plain words:** Tells you the friction factor for swirling flow in a rough pipe, with the formula of Papaevangelo (2010). You need it when you want to compare this formula with others, or to repeat a published result.

- **Call:** `ff.f64.papaevangelo_2010(re, ed)` in double precision, `ff.f32.papaevangelo_2010(re, ed)` in single precision.
  The single precision form takes the same inputs and rounds each input and the result to single precision.

**Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `re` | `number` | none | the Reynolds number | a finite number greater than 0. Best range: 10000 to 10 million; roughness 0.00001 to 0.001. |
| `ed` | `number` | none | the relative roughness (roughness divided by diameter) | a finite number of 0 or more. |

- **Result:** `number`, unit none. The Darcy friction factor, a number with no unit, greater than 0.
- **Errors:** `re` or `ed` is not a finite number, `re` is 0 or less, or `ed` is less than 0 (`FrictionError`, code `invalid_input`). It also fails when the formula gives no positive finite number (`FrictionError`, code `no_value`). Correct the input that `error.input` names.
- **Example:**

```js
console.log(ff.f64.papaevangelo_2010(1e5, 1e-4));
console.log(ff.f32.papaevangelo_2010(1e5, 1e-4));
```

Prints:

```text
0.018525128421514474
0.018525127321481705
```

- **Method:** It uses the formula of Papaevangelo (2010), written as one expression.

### `brkic_2011_1`

**In plain words:** Tells you the friction factor for swirling flow in a rough pipe, with the formula of Brkic (2011), first formula. You need it when you want to compare this formula with others, or to repeat a published result.

- **Call:** `ff.f64.brkic_2011_1(re, ed)` in double precision, `ff.f32.brkic_2011_1(re, ed)` in single precision.
  The single precision form takes the same inputs and rounds each input and the result to single precision.

**Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `re` | `number` | none | the Reynolds number | a finite number greater than 0. The author gave no range. |
| `ed` | `number` | none | the relative roughness (roughness divided by diameter) | a finite number of 0 or more. |

- **Result:** `number`, unit none. The Darcy friction factor, a number with no unit, greater than 0.
- **Errors:** `re` or `ed` is not a finite number, `re` is 0 or less, or `ed` is less than 0 (`FrictionError`, code `invalid_input`). It also fails when the formula gives no positive finite number (`FrictionError`, code `no_value`). Correct the input that `error.input` names.
- **Example:**

```js
console.log(ff.f64.brkic_2011_1(1e5, 1e-4));
console.log(ff.f32.brkic_2011_1(1e5, 1e-4));
```

Prints:

```text
0.01812455874141297
0.01812455803155899
```

- **Method:** It uses the formula of Brkic (2011), first formula, written as one expression.

### `brkic_2011_2`

**In plain words:** Tells you the friction factor for swirling flow in a rough pipe, with the formula of Brkic (2011), second formula. You need it when you want to compare this formula with others, or to repeat a published result.

- **Call:** `ff.f64.brkic_2011_2(re, ed)` in double precision, `ff.f32.brkic_2011_2(re, ed)` in single precision.
  The single precision form takes the same inputs and rounds each input and the result to single precision.

**Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `re` | `number` | none | the Reynolds number | a finite number greater than 0. The author gave no range. |
| `ed` | `number` | none | the relative roughness (roughness divided by diameter) | a finite number of 0 or more. |

- **Result:** `number`, unit none. The Darcy friction factor, a number with no unit, greater than 0.
- **Errors:** `re` or `ed` is not a finite number, `re` is 0 or less, or `ed` is less than 0 (`FrictionError`, code `invalid_input`). It also fails when the formula gives no positive finite number (`FrictionError`, code `no_value`). Correct the input that `error.input` names.
- **Example:**

```js
console.log(ff.f64.brkic_2011_2(1e5, 1e-4));
console.log(ff.f32.brkic_2011_2(1e5, 1e-4));
```

Prints:

```text
0.018619745410688716
0.01861974410712719
```

- **Method:** It uses the formula of Brkic (2011), second formula, written as one expression.

### `fang_2011`

**In plain words:** Tells you the friction factor for swirling flow in a rough pipe, with the formula of Fang (2011). You need it when you want to compare this formula with others, or to repeat a published result.

- **Call:** `ff.f64.fang_2011(re, ed)` in double precision, `ff.f32.fang_2011(re, ed)` in single precision.
  The single precision form takes the same inputs and rounds each input and the result to single precision.

**Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `re` | `number` | none | the Reynolds number | a finite number greater than 0. Best range: 3000 to 100 million; roughness 0 to 0.05. |
| `ed` | `number` | none | the relative roughness (roughness divided by diameter) | a finite number of 0 or more. |

- **Result:** `number`, unit none. The Darcy friction factor, a number with no unit, greater than 0.
- **Errors:** `re` or `ed` is not a finite number, `re` is 0 or less, or `ed` is less than 0 (`FrictionError`, code `invalid_input`). It also fails when the formula gives no positive finite number (`FrictionError`, code `no_value`). Correct the input that `error.input` names.
- **Example:**

```js
console.log(ff.f64.fang_2011(1e5, 1e-4));
console.log(ff.f32.fang_2011(1e5, 1e-4));
```

Prints:

```text
0.018481390682985432
0.018481388688087463
```

- **Method:** It uses the formula of Fang (2011), written as one expression.

### `friction_factor`

**In plain words:** Tells you the friction factor when you do not care which formula is used. It uses the smooth-flow formula for slow flow and the Clamond solution for fast flow.

- **Call:** `ff.f64.friction_factor(re, ed)` in double precision, `ff.f32.friction_factor(re, ed)` in single precision.
  The single precision form takes the same inputs and rounds each input and the result to single precision.

**Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `re` | `number` | none | the Reynolds number | a finite number greater than 0. |
| `ed` | `number` | none | the relative roughness (roughness divided by diameter) | a finite number of 0 or more. |

- **Result:** `number`, unit none. The Darcy friction factor, a number with no unit, greater than 0.
- **Errors:** `re` or `ed` is not a finite number, `re` is 0 or less, or `ed` is less than 0 (`FrictionError`, code `invalid_input`). It also fails when the formula gives no positive finite number (`FrictionError`, code `no_value`). Correct the input that `error.input` names.
- **Example:**

```js
console.log(ff.f64.friction_factor(1e5, 1e-4));
console.log(ff.f32.friction_factor(1e5, 1e-4));
```

Prints:

```text
0.01851386607747165
0.018513863906264305
```

- **Method:** It calls `friction_factor_with` with the method `clamond`.

### `friction_factor_with`

**In plain words:** Tells you the friction factor with the method that you pick. Use it when you want to compare methods or to repeat the work of a book.

- **Call:** `ff.f64.friction_factor_with(method, re, ed)` in double precision, `ff.f32.friction_factor_with(method, re, ed)` in single precision.
  The single precision form takes the same inputs and rounds each input and the result to single precision.

**Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `method` | `MethodName` or integer | none | the method to use | a name from `METHODS` or an integer from 0 through 33. Any other value gives code `unknown_method`. |
| `re` | `number` | none | the Reynolds number | a finite number greater than 0. |
| `ed` | `number` | none | the relative roughness (roughness divided by diameter) | a finite number of 0 or more. The function checks both inputs, even when the method does not use `ed`. |

- **Result:** `number`, unit none. The Darcy friction factor, a number with no unit, greater than 0. Below the Reynolds number 2040 every method gives the laminar value.
- **Errors:** `re` or `ed` is not a finite number, `re` is 0 or less, or `ed` is less than 0 (`FrictionError`, code `invalid_input`). It also fails when the formula gives no positive finite number (`FrictionError`, code `no_value`). A bad `method` gives code `unknown_method` before the module runs. Correct the input that `error.input` names.
- **Example:**

```js
console.log(ff.f64.friction_factor_with('haaland', 1e5, 1e-4));
console.log(ff.f32.friction_factor_with('haaland', 1e5, 1e-4));
```

Prints:

```text
0.018265053014793857
0.01826505735516548
```

- **Method:** It checks the inputs, uses the laminar formula below 2040, and calls the chosen function above it.

### `darcy_weisbach`

**In plain words:** Tells you how much pressure the fluid loses along a pipe, when you already know the friction factor and the speed.

- **Call:** `ff.f64.darcy_weisbach(fd, l, d, rho, v)` in double precision, `ff.f32.darcy_weisbach(fd, l, d, rho, v)` in single precision.
  The single precision form takes the same inputs and rounds each input and the result to single precision.

**Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `fd` | `number` | none | the Darcy friction factor | finite and greater than 0. |
| `l` | `number` | m | the pipe length | finite and greater than 0. |
| `d` | `number` | m | the inside diameter | finite and greater than 0. |
| `rho` | `number` | kg/m³ | the fluid density | finite and greater than 0. |
| `v` | `number` | m/s | the mean speed/s | finite and 0 or more. |

- **Result:** `number`, unit Pa. The pressure drop in Pa, greater than 0.
- **Errors:** `fd`, `l`, `d` or `rho` is not finite or is 0 or less, or `v` is not finite or is less than 0 (`FrictionError`, code `invalid_input`). It also fails when the result is not positive and finite, for example when `v` is 0 (`FrictionError`, code `no_value`). Correct the input that `error.input` names.
- **Example:**

```js
console.log(ff.f64.darcy_weisbach(0.02, 100, 0.1, 1000, 2));
console.log(ff.f32.darcy_weisbach(0.02, 100, 0.1, 1000, 2));
```

Prints:

```text
40000
40000
```

- **Method:** It multiplies the friction factor, the length divided by the diameter, and half of the density times the speed squared.

### `one_phase_dp`

**In plain words:** Tells you how much pressure a single liquid or gas loses along a round pipe, when you know how much flows and what the fluid is.

- **Call:** `ff.f64.one_phase_dp(m, rho, mu, d, roughness, l)` in double precision, `ff.f32.one_phase_dp(m, rho, mu, d, roughness, l)` in single precision.
  The single precision form takes the same inputs and rounds each input and the result to single precision.

**Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `m` | `number` | kg/s | the mass flow | finite and greater than 0. |
| `rho` | `number` | kg/m³ | the fluid density | finite and greater than 0. |
| `mu` | `number` | Pa·s | the dynamic viscosity | finite and greater than 0. |
| `d` | `number` | m | the inside diameter | finite and greater than 0. |
| `roughness` | `number` | m | the wall roughness (not divided by the diameter) | finite and 0 or more. Use 0 for a smooth pipe. |
| `l` | `number` | m | the pipe length | finite and greater than 0. |

- **Result:** `number`, unit Pa. The pressure drop in Pa, greater than 0.
- **Errors:** An input is outside its range (`FrictionError`, code `invalid_input`). It also fails when a value that the function works out, such as the speed, is not finite, or when the result is not positive and finite (`FrictionError`, code `no_value`). Correct the input that `error.input` names.
- **Example:**

```js
console.log(ff.f64.one_phase_dp(10, 1000, 1e-5, 0.1, 0, 100));
console.log(ff.f32.one_phase_dp(10, 1000, 1e-5, 0.1, 0, 100));
```

Prints:

```text
6343.4473210973665
6343.4482421875
```

- **Method:** It works out the speed and the Reynolds number, finds the friction factor with `friction_factor`, and then uses `darcy_weisbach`.

### `pipe_pressure_drop`

**In plain words:** Gives you the whole answer for a full straight round pipe in one call: speed, Reynolds number, friction factor, pressure drop, head loss and pumping power. This function is in Rust, C, WebAssembly and Python now.

- **Call:** `ff.f64.pipe_pressure_drop({ volume_flow, density, viscosity, diameter, roughness, length, gravity })` in double precision, `ff.f32.pipe_pressure_drop(...)` in single precision. It takes one object with named inputs.

**Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `volume_flow` | `number` | m³/s | the volume flow | finite and greater than 0. |
| `density` | `number` | kg/m³ | the fluid density | finite and greater than 0. |
| `viscosity` | `number` | Pa·s | the dynamic viscosity | finite and greater than 0. |
| `diameter` | `number` | m | the inside diameter | finite and greater than 0. |
| `roughness` | `number` | m | the absolute wall roughness | finite, 0 or more, and less than the diameter. |
| `length` | `number` | m | the pipe length | finite and greater than 0. |
| `gravity` | `number` | m/s² | the gravity | finite and greater than 0. Give 9.80665 for standard gravity. |

- **Result:** `PipePressureDrop`, a plain object with `velocity` (m/s), `reynolds`, `relative_roughness`, `regime` (`"laminar"` or `"turbulent"`), `friction_factor`, `pressure_drop` (Pa), `head_loss` (m), `pressure_gradient` (Pa/m) and `pumping_power` (W). For measured inputs (a value with an uncertainty) a caller uses `one_phase_dp_u`, `friction_factor_u` and `darcy_weisbach_u`; this function takes plain numbers.
- **Errors:** An input is outside its range (`FrictionError`, code `invalid_input`), or a result is not finite (`FrictionError`, code `no_value`). `error.input` names the argument.
- **Example:**

```js
const r = ff.f64.pipe_pressure_drop({
  volume_flow: 0.005, density: 998.2, viscosity: 1.002e-3, diameter: 0.08,
  roughness: 4.5e-5, length: 100, gravity: 9.80665,
});
console.log(r.regime, r.pressure_drop);
```

Prints:

```text
turbulent 13098.203484334586
```

- **Method:** It works out the speed and the Reynolds number, finds the friction factor with `friction_factor`, uses `darcy_weisbach` for the pressure drop, and adds the head loss, the gradient and the hydraulic pumping power.

## Errors

A failed calculation throws `FrictionError`. The class extends `Error`. It has these fields:

- `status`: the full status number of the module.
- `code`: the status text.
- `input`: the name of the invalid input, for example `re`, or `null`.

The message looks like `invalid_input re (status 257)`.

| `code` | When it is thrown | What to correct |
|---|---|---|
| `invalid_input` | An input is not a finite number or is outside its limits. `input` names it. | Give a value inside the limits of the function. |
| `no_value` | The inputs are valid, but the formula gives no positive finite number. | Change the inputs. |
| `unknown_method` | `friction_factor_with` got a method name or number that does not exist. `input` is `method`. | Use a name from `METHODS` or an integer from 0 through 33. |

A trapped Rust panic stays a `WebAssembly.RuntimeError`. It is not a `FrictionError`.

## Measured inputs

The [guide to numbers with an uncertainty](https://github.com/ricemath/ricemath-fluid-friction/blob/main/docs/guide/numbers-with-an-uncertainty.md) shows the plain and the uncertain call side by side.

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
- `rectangular_laminar_product` and `annular_laminar_product` take a plain number or a `{ value, stdDev }` record, like the other functions.

## Number types

- Every input and every result is a JavaScript number (a double). The TypeScript type is `number`.
- The only exception is `method` of `friction_factor_with`. It is a method name (type `MethodName`) or an integer.
- `ff.f64` works in double precision.
- `ff.f32` rounds each input and the result to single precision, as `Math.fround` does. Expect a relative error of a few single-precision epsilons (about 1.2e-7 each).
- Large `re` or `ed` can overflow or underflow.

Each function of `ff.f64` also has three forms. Add the ending to the name of the function.

- `name_f32` takes numbers, rounds each one to single precision, and gives a single-precision number. An input above the range of single precision is an error.
- `name_ratio` takes for each real input a `bigint` or a `{ num, den }` ratio with `bigint` parts, also mixed. The library rounds each ratio one time to a double, then gives the result of the plain function, as a number. A `bigint` that is not in the range of a 64-bit integer is an error. A `bigint` that a double cannot hold exactly, such as 2^53 + 1, is an error. A denominator of 0 is an error.
- `name_i64` takes only `bigint` values, with the same rules.

The error is a `FrictionError` with the code `invalid_input` and the name of the input.

```js
import { load } from "@ricemath/fluid-friction";
const ff = await load();
console.log(ff.f64.colebrook_f32(1e5, 1e-4) === Math.fround(ff.f64.colebrook_f32(1e5, 1e-4)));
console.log(ff.f64.colebrook_ratio(100000n, { num: 1n, den: 10000n }) === ff.f64.colebrook(1e5, 1e-4));
console.log(ff.f64.colebrook_i64(100000n, 0n) === ff.f64.colebrook(1e5, 0));
```

Prints:

```text
true
true
true
```

The functions that have no such form are `friction_factor_batch`, `friction_factor_with_batch` and `darcy_weisbach_batch`. They take arrays and a work buffer, and the module has no binding for them: the library would have to allocate the memory for them, and this package does not. Use the scalar functions in a loop. `batch_kernel` has no real number.

## Accuracy

The library was tested against reference values. Each formula was compared with a 60-digit calculation of the same formula.
The functions were also compared with the Python library `fluids` in double precision.
The test inputs were 4484 rows for double precision and 4482 rows for single precision.

- The error is counted in machine epsilon, the smallest relative step of the number type.
- The largest error in double precision was 13.6 epsilon, for `colebrook`.
- The largest error in single precision was 9.95 epsilon, for `clamond`.
- Each function has an error limit that the tests enforce.

These numbers apply to the test inputs. They are not an error bound for all inputs.
A correlation (a formula fitted to measured data) can differ from the Colebrook equation by a few percent. This is a property of the formula, not an error of the library.
The full list is in the [validation report](https://github.com/ricemath/ricemath-fluid-friction/blob/main/docs/validation-report.json).

## Release notes

- **0.1.1, 2026-12-10:** the first npm release of `@ricemath/fluid-friction`. It runs the WebAssembly module and works with TypeScript.
- **Not released yet:** no change that a JavaScript user can see.

The full list is in [CHANGELOG.md](https://github.com/ricemath/ricemath-fluid-friction/blob/main/CHANGELOG.d/_frame.md).

## Help

To ask a question or report a fault, open an issue at [the issues page](https://github.com/ricemath/ricemath-fluid-friction/issues).

## Technical notes

- The wrapper `fluid-friction.js` computes nothing. Every number comes from the packaged .wasm file.
- The .wasm file imports nothing and allocates nothing at run time. One instance is for one thread: do not call it from two threads at once.
- If the module and the wrapper do not match (method count, method names or transition value), `load()` throws `Error("module and wrapper do not match")`.
- `load()` returns `exports` (the `instance.exports`, for expert use) and `version` (the version of the Rust core).
- The test `wasm/tests/readme.mjs` runs every example of this page and compares the output with the block after it.
- The full description of the binding is in [docs/wasm.md](https://github.com/ricemath/ricemath-fluid-friction/blob/main/docs/wasm.md).

Not in this language: alshul_1952_propagate, alshul_1952_u, avci_karagoz_2009_propagate, avci_karagoz_2009_u, barr_1981_propagate, barr_1981_u, blasius_propagate, blasius_u, brkic_2011_1_propagate, brkic_2011_1_u, brkic_2011_2_propagate, brkic_2011_2_u, buzzelli_2008_propagate, buzzelli_2008_u, chen_1979_propagate, chen_1979_u, churchill_1973_propagate, churchill_1973_u, churchill_1977_propagate, churchill_1977_u, clamond_propagate, clamond_u, colebrook_propagate, colebrook_u, darcy_weisbach_propagate, darcy_weisbach_u, eck_1973_propagate, eck_1973_u, fang_2011_propagate, fang_2011_u, friction_factor_propagate, friction_factor_u, friction_factor_with_propagate, friction_factor_with_u, haaland_propagate, haaland_u, jain_1976_propagate, jain_1976_u, laminar_propagate, laminar_u, manadilli_1997_propagate, manadilli_1997_u, moody_propagate, moody_u, one_phase_dp_propagate, one_phase_dp_u, papaevangelo_2010_propagate, papaevangelo_2010_u, prandtl_von_karman_nikuradse_propagate, prandtl_von_karman_nikuradse_u, rao_kumar_2007_propagate, rao_kumar_2007_u, romeo_2002_propagate, romeo_2002_u, round_1980_propagate, round_1980_u, serghides_1_propagate, serghides_1_u, serghides_2_propagate, serghides_2_u, shacham_1980_propagate, shacham_1980_u, sonnad_goudar_2006_propagate, sonnad_goudar_2006_u, swamee_jain_1976_propagate, swamee_jain_1976_u, tsal_1989_propagate, tsal_1989_u, von_karman_propagate, von_karman_u, wood_1966_propagate, wood_1966_u, zigrang_sylvester_1_propagate, zigrang_sylvester_1_u, zigrang_sylvester_2_propagate, zigrang_sylvester_2_u

---
**[justanyone.com](https://justanyone.com)** is the home page of Kevin J. Rice, who makes this library.

Copyright (c) 2026 Kevin J. Rice. Licensed under the [MIT licence](https://github.com/ricemath/ricemath-fluid-friction/blob/main/LICENSE-MIT) or the [Apache Licence 2.0](https://github.com/ricemath/ricemath-fluid-friction/blob/main/LICENSE-APACHE), at your option.

<!-- user-page -->
