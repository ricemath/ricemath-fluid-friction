# ricemath-fluid-friction, for Excel

**Languages:** [Rust](https://github.com/ricemath/ricemath-fluid-friction/blob/main/README.md) | [Go](https://github.com/ricemath/ricemath-fluid-friction/blob/main/go/README.md) | [Python](https://github.com/ricemath/ricemath-fluid-friction/blob/main/python/README.md) | [JavaScript and TypeScript](https://github.com/ricemath/ricemath-fluid-friction/blob/main/wasm/js/README.md) | [C](https://github.com/ricemath/ricemath-fluid-friction/blob/main/docs/c-api.md) | [R](https://github.com/ricemath/ricemath-fluid-friction/blob/main/r/README.md) | [Perl](https://github.com/ricemath/ricemath-fluid-friction/blob/main/docs/perl.md) | [Java](https://github.com/ricemath/ricemath-fluid-friction/blob/main/java/README.md) | [Ada](https://github.com/ricemath/ricemath-fluid-friction/blob/main/docs/ada.md) | [Kotlin](https://github.com/ricemath/ricemath-fluid-friction/blob/main/kotlin/README.md) | [Fortran](https://github.com/ricemath/ricemath-fluid-friction/blob/main/fortran/README.md) | [MATLAB and Octave](https://github.com/ricemath/ricemath-fluid-friction/blob/main/docs/matlab.md) | [C# and .NET](https://github.com/ricemath/ricemath-fluid-friction/blob/main/csharp/README.md) | [Excel](https://github.com/ricemath/ricemath-fluid-friction/blob/main/docs/excel.md) | [PHP](https://github.com/ricemath/ricemath-fluid-friction/blob/main/php/README.md) | [Swift](https://github.com/ricemath/ricemath-fluid-friction/blob/main/swift/README.md) | [Visual Basic](https://github.com/ricemath/ricemath-fluid-friction/blob/main/vb/README.md) | [COBOL](https://github.com/ricemath/ricemath-fluid-friction/blob/main/cobol/README.md)

Water, oil and air rub against the wall of a pipe when they flow. This rubbing wastes some of the push that moves the fluid. This library tells you how strong the rubbing is. It gives you one number, the *friction factor*. It can also turn that number into a *pressure drop*, which is the pressure that the fluid loses along the pipe. An engineer who sizes a pump, a plumber who picks a pipe size, and a student who does homework can all use it. For example, you can ask: "Water flows at 10 kg every second in a smooth pipe that is 0.1 m wide and 1 m long. How much pressure does it lose?" The answer is about 63.4 Pa.

This page is for the `FLUIDFRICTION` functions in Excel. There are 43 functions. You type each one in a cell, for example `=FLUIDFRICTION.COLEBROOK(A2,B2)`. All of them use double precision. There is no single-precision function.

## Install

There is no registry install command for these Excel add-ins. Build the functions from a checkout. A checkout is a copy of the repository on your computer. There are two add-ins. Both give the same functions with the same names. Load only one of them at a time.

- **Office add-in (Office.js).** A web page that Excel loads. It works in Excel on the web, on Mac and on Windows. It needs a web server to host the page. It is slower on large sheets.
- **XLL.** A native file for Excel. It works in 64-bit Excel for Windows only. It needs no web server. It is faster on large sheets. The details are in [the XLL page](https://github.com/ricemath/ricemath-fluid-friction/blob/main/docs/excel-xll.md).

Which one to choose:

- Use the XLL if you use Excel on Windows and you have large sheets.
- Use the Office add-in if you use Excel on the web or on Mac.

Supported: Excel with Office.js custom functions (web, Mac, Windows) for the Office add-in. 64-bit Excel for Windows for the XLL. Import line: there is none. After you load the add-in, type the formula in a cell.

### Install the Office add-in

The automatic checks do not run these steps.

1. Build the wasm module (see `docs/wasm.md`) and then the add-in:

   ```sh
   node excel/tools/build-addin.mjs target/excel/dist
   ```

2. Serve `target/excel/dist` over HTTPS on `localhost:3000` with a trusted development certificate.
3. In Excel, upload `manifest.xml`: Insert, Add-ins, Upload My Add-in.
   Or put it in a trusted catalog folder.
4. The URLs in the manifest are placeholders. Change them for a real host.
5. `office-addin-manifest validate` is an online check that you can run.

### Install the XLL

1. Build the XLL as the [XLL page](https://github.com/ricemath/ricemath-fluid-friction/blob/main/docs/excel-xll.md) says. The output is `ricemath_fluid_friction.xll`.
2. Copy the file to a trusted folder.
3. The XLL is not signed. Windows or Excel may warn about it. If you downloaded the file, right-click it, choose Properties, tick Unblock and choose OK.
4. In Excel, open File, Options, Add-ins. Choose Excel Add-ins at Manage, then Go, then Browse. Select the XLL and choose OK.

## Quick start

The program below prints what an Excel user sees. It gets results, and its last two lines show errors. In a sheet, put `100000` in `A2` and `0.0001` in `B2`. Then type `=FLUIDFRICTION.COLEBROOK(A2,B2)` in `C2`. The cell shows `0.0185138660775`. The formula `=FLUIDFRICTION.COLEBROOK(-1,0)` shows `#NUM!`.

```sh
node --experimental-strip-types excel/examples/example.ts target/wasm32-unknown-unknown/release/ricemath_fluid_friction_wasm.wasm
```

<!-- expected output of excel/examples/example.ts -->

```text
Re = 100000, e/D = 0.0001
=FLUIDFRICTION.FRICTION_FACTOR(A2,B2) -> 0.0185138660775
=FLUIDFRICTION.COLEBROOK(A2,B2) -> 0.0185138660775
=FLUIDFRICTION.HAALAND(A2,B2) -> 0.0182650530148
=FLUIDFRICTION.FRICTION_FACTOR_WITH("swamee_jain_1976",A2,B2) -> 0.0184524244319
=FLUIDFRICTION.ONE_PHASE_DP(10,1000,1e-3,0.1,1e-5,100) -> 14359.4050240
=FLUIDFRICTION.COLEBROOK(-1,0) -> #NUM! (invalid input re)
=FLUIDFRICTION.FRICTION_FACTOR_WITH("no_such",A2,B2) -> #VALUE! (unknown_method)
```

The source:

```ts
import { readFileSync } from "node:fs";
import { load } from "../../wasm/js/fluid-friction.js";
import { ExcelFunctionError, setEngine } from "../src/engine.ts";
import * as fns from "../src/functions.ts";

const path = process.argv[2];
if (path === undefined) throw new Error("usage: example.ts <path to the wasm module>");
setEngine(await load(readFileSync(path)));

const re = 1e5;
const ed = 1e-4;

// One row per formula: what the user types and what the cell shows.
const rows: [string, () => number][] = [
  ["=FLUIDFRICTION.FRICTION_FACTOR(A2,B2)", () => fns.frictionFactor(re, ed)],
  ["=FLUIDFRICTION.COLEBROOK(A2,B2)", () => fns.colebrook(re, ed)],
  ["=FLUIDFRICTION.HAALAND(A2,B2)", () => fns.haaland(re, ed)],
  [
    '=FLUIDFRICTION.FRICTION_FACTOR_WITH("swamee_jain_1976",A2,B2)',
    () => fns.frictionFactorWith("swamee_jain_1976", re, ed),
  ],
  [
    "=FLUIDFRICTION.ONE_PHASE_DP(10,1000,1e-3,0.1,1e-5,100)",
    () => fns.onePhaseDp(10, 1000, 1e-3, 0.1, 1e-5, 100),
  ],
  ["=FLUIDFRICTION.COLEBROOK(-1,0)", () => fns.colebrook(-1, 0)],
  [
    '=FLUIDFRICTION.FRICTION_FACTOR_WITH("no_such",A2,B2)',
    () => fns.frictionFactorWith("no_such", re, ed),
  ],
];

console.log(`Re = ${String(re)}, e/D = ${String(ed)}`);
for (const [formula, cell] of rows) {
  try {
    console.log(`${formula} -> ${cell().toPrecision(12)}`);
  } catch (error) {
    if (!(error instanceof ExcelFunctionError)) throw error;
    console.log(`${formula} -> ${error.code} (${error.message})`);
  }
}
```

## Functions

Every name starts with `FLUIDFRICTION.`. Click a name to go to its section.

Not in this language: avci_karagoz_2009_propagate, avci_karagoz_2009_u, barr_1981_propagate, barr_1981_u, blasius_propagate, blasius_u, brkic_2011_1_propagate, brkic_2011_1_u, brkic_2011_2_propagate, brkic_2011_2_u, buzzelli_2008_propagate, buzzelli_2008_u, clamond_propagate, clamond_u, darcy_weisbach_propagate, darcy_weisbach_u, fang_2011_propagate, fang_2011_u, friction_factor_propagate, friction_factor_u, friction_factor_with_propagate, friction_factor_with_u, haaland_propagate, haaland_u, laminar_propagate, laminar_u, manadilli_1997_propagate, manadilli_1997_u, name, one_phase_dp_propagate, one_phase_dp_u, papaevangelo_2010_propagate, papaevangelo_2010_u, prandtl_von_karman_nikuradse_propagate, prandtl_von_karman_nikuradse_u, rao_kumar_2007_propagate, rao_kumar_2007_u, romeo_2002_propagate, romeo_2002_u, round_1980_propagate, round_1980_u, serghides_1_propagate, serghides_1_u, serghides_2_propagate, serghides_2_u, shacham_1980_propagate, shacham_1980_u, sonnad_goudar_2006_propagate, sonnad_goudar_2006_u, tsal_1989_propagate, tsal_1989_u, von_karman_propagate, von_karman_u, zigrang_sylvester_1_propagate, zigrang_sylvester_1_u, zigrang_sylvester_2_propagate, zigrang_sylvester_2_u

| Function | Group | What it gives |
|---|---|---|
| [`LAMINAR`](#laminar) | Exact and limiting solutions | Tells you the friction factor for slow, smooth flow. |
| [`COLEBROOK`](#colebrook) | Exact and limiting solutions | Tells you the friction factor for swirling flow in a pipe with a rough wall, from the standard Colebrook equation. |
| [`CLAMOND`](#clamond) | Exact and limiting solutions | Tells you the friction factor for swirling flow. |
| [`BLASIUS`](#blasius) | Exact and limiting solutions | Tells you the friction factor for swirling flow in a smooth pipe, with a simple formula. |
| [`PRANDTL_VON_KARMAN_NIKURADSE`](#prandtl_von_karman_nikuradse) | Exact and limiting solutions | Tells you the friction factor for swirling flow in a perfectly smooth pipe, from a well known equation. |
| [`VON_KARMAN`](#von_karman) | Exact and limiting solutions | Tells you the friction factor for a very rough pipe when the flow is extremely fast. |
| [`MOODY`](#moody) | Explicit formulas, 1947 to 1973 | Tells you the friction factor for swirling flow in a rough pipe, with the formula of Moody (1947). |
| [`ALSHUL_1952`](#alshul_1952) | Explicit formulas, 1947 to 1973 | Tells you the friction factor for swirling flow in a rough pipe, with the formula of Alshul (1952). |
| [`WOOD_1966`](#wood_1966) | Explicit formulas, 1947 to 1973 | Tells you the friction factor for swirling flow in a rough pipe, with the formula of Wood (1966). |
| [`CHURCHILL_1973`](#churchill_1973) | Explicit formulas, 1947 to 1973 | Tells you the friction factor for swirling flow in a rough pipe, with the formula of Churchill (1973). |
| [`ECK_1973`](#eck_1973) | Explicit formulas, 1947 to 1973 | Tells you the friction factor for swirling flow in a rough pipe, with the formula of Eck (1973). |
| [`JAIN_1976`](#jain_1976) | Explicit formulas, 1976 to 1980 | Tells you the friction factor for swirling flow in a rough pipe, with the formula of Jain (1976). |
| [`SWAMEE_JAIN_1976`](#swamee_jain_1976) | Explicit formulas, 1976 to 1980 | Tells you the friction factor for swirling flow in a rough pipe, with the formula of Swamee and Jain (1976). |
| [`CHURCHILL_1977`](#churchill_1977) | Explicit formulas, 1976 to 1980 | Tells you the friction factor for swirling flow in a rough pipe, with the formula of Churchill (1977). |
| [`CHEN_1979`](#chen_1979) | Explicit formulas, 1976 to 1980 | Tells you the friction factor for swirling flow in a rough pipe, with the formula of Chen (1979). |
| [`ROUND_1980`](#round_1980) | Explicit formulas, 1976 to 1980 | Tells you the friction factor for swirling flow in a rough pipe, with the formula of Round (1980). |
| [`SHACHAM_1980`](#shacham_1980) | Explicit formulas, 1980 to 1983 | Tells you the friction factor for swirling flow in a rough pipe, with the formula of Shacham (1980). |
| [`BARR_1981`](#barr_1981) | Explicit formulas, 1980 to 1983 | Tells you the friction factor for swirling flow in a rough pipe, with the formula of Barr (1981). |
| [`ZIGRANG_SYLVESTER_1`](#zigrang_sylvester_1) | Explicit formulas, 1980 to 1983 | Tells you the friction factor for swirling flow in a rough pipe, with the formula of Zigrang and Sylvester (1982), first formula. |
| [`ZIGRANG_SYLVESTER_2`](#zigrang_sylvester_2) | Explicit formulas, 1980 to 1983 | Tells you the friction factor for swirling flow in a rough pipe, with the formula of Zigrang and Sylvester (1982), second formula. |
| [`HAALAND`](#haaland) | Explicit formulas, 1980 to 1983 | Tells you the friction factor for swirling flow in a rough pipe, with the formula of Haaland (1983). |
| [`SERGHIDES_1`](#serghides_1) | Explicit formulas, 1984 to 2002 | Tells you the friction factor for swirling flow in a rough pipe, with the formula of Serghides (1984), first formula. |
| [`SERGHIDES_2`](#serghides_2) | Explicit formulas, 1984 to 2002 | Tells you the friction factor for swirling flow in a rough pipe, with the formula of Serghides (1984), second formula. |
| [`TSAL_1989`](#tsal_1989) | Explicit formulas, 1984 to 2002 | Tells you the friction factor for swirling flow in a rough pipe, with the formula of Tsal (1989). |
| [`MANADILLI_1997`](#manadilli_1997) | Explicit formulas, 1984 to 2002 | Tells you the friction factor for swirling flow in a rough pipe, with the formula of Manadilli (1997). |
| [`ROMEO_2002`](#romeo_2002) | Explicit formulas, 1984 to 2002 | Tells you the friction factor for swirling flow in a rough pipe, with the formula of Romeo (2002). |
| [`SONNAD_GOUDAR_2006`](#sonnad_goudar_2006) | Explicit formulas, 2006 to 2009 | Tells you the friction factor for swirling flow in a rough pipe, with the formula of Sonnad and Goudar (2006). |
| [`RAO_KUMAR_2007`](#rao_kumar_2007) | Explicit formulas, 2006 to 2009 | Tells you the friction factor for swirling flow in a rough pipe, with the formula of Rao and Kumar (2007). |
| [`BUZZELLI_2008`](#buzzelli_2008) | Explicit formulas, 2006 to 2009 | Tells you the friction factor for swirling flow in a rough pipe, with the formula of Buzzelli (2008). |
| [`AVCI_KARAGOZ_2009`](#avci_karagoz_2009) | Explicit formulas, 2006 to 2009 | Tells you the friction factor for swirling flow in a rough pipe, with the formula of Avci and Karagoz (2009). |
| [`PAPAEVANGELO_2010`](#papaevangelo_2010) | Explicit formulas, 2010 to 2011 | Tells you the friction factor for swirling flow in a rough pipe, with the formula of Papaevangelo (2010). |
| [`BRKIC_2011_1`](#brkic_2011_1) | Explicit formulas, 2010 to 2011 | Tells you the friction factor for swirling flow in a rough pipe, with the formula of Brkic (2011), first formula. |
| [`BRKIC_2011_2`](#brkic_2011_2) | Explicit formulas, 2010 to 2011 | Tells you the friction factor for swirling flow in a rough pipe, with the formula of Brkic (2011), second formula. |
| [`FANG_2011`](#fang_2011) | Explicit formulas, 2010 to 2011 | Tells you the friction factor for swirling flow in a rough pipe, with the formula of Fang (2011). |
| [`FRICTION_FACTOR`](#friction_factor) | Choosing a method | Tells you the friction factor when you do not care which formula is used. |
| [`FRICTION_FACTOR_WITH`](#friction_factor_with) | Choosing a method | Tells you the friction factor with the method that you pick. |
| [`DARCY_WEISBACH`](#darcy_weisbach) | Pressure drop | Tells you how much pressure the fluid loses along a pipe, when you already know the friction factor and the speed. |
| [`ONE_PHASE_DP`](#one_phase_dp) | Pressure drop | Tells you how much pressure a single liquid or gas loses along a round pipe, when you know how much flows and what the fluid is. |
| [`RECTANGULAR_LAMINAR_PRODUCT`](#rectangular_laminar_product) | Non-round ducts | Tells you the laminar friction factor times Reynolds number, rectangular duct. |
| [`ANNULAR_LAMINAR_PRODUCT`](#annular_laminar_product) | Non-round ducts | Tells you the laminar friction factor times Reynolds number, ring gap. |
| [`RECTANGULAR_HYDRAULIC_DIAMETER`](#rectangular_hydraulic_diameter) | Non-round ducts | Tells you the hydraulic diameter of a rectangular duct. |
| [`ANNULAR_HYDRAULIC_DIAMETER`](#annular_hydraulic_diameter) | Non-round ducts | Tells you the hydraulic diameter of a ring gap. |
| [`LAMINAR_TRANSITION_PIPE`](#laminar_transition_pipe) | Non-round ducts | Tells you the Reynolds number of the laminar change in a pipe. |

### `LAMINAR`

- **In plain words:** Tells you the friction factor for slow, smooth flow. You need it when the Reynolds number is below about 2040.
- **Call:** `=FLUIDFRICTION.LAMINAR(re)`
- **Inputs:** Each input is one cell or one typed value. A range of many cells is not an input here.

  | Name | Type | Unit | Meaning | Limits |
  |---|---|---|---|---|
  | `re` | number | none | the Reynolds number | It must be a finite number greater than 0. |
- **Result:** The Darcy friction factor, a number with no unit, greater than 0. In Excel it is a number in one cell. Its unit is no unit.
- **Errors:**
  - `#NUM!` with the hover text `invalid input <name>`: `re` is not a finite number or is 0 or less. Correct the input that the text names.
  - `#NUM!` with the hover text `no value`: the formula gives no positive finite number. Change the inputs so that the result is a positive finite number.
  - Single precision: not available. Every Excel function uses double precision.
- **Example:** Type the formula in a cell. The cell shows the number after the arrow (12 digits).

  ```text
  =FLUIDFRICTION.LAMINAR(1000) -> 0.0640000000000
  ```
- **Method:** It divides 64 by the Reynolds number.

### `COLEBROOK`

- **In plain words:** Tells you the friction factor for swirling flow in a pipe with a rough wall, from the standard Colebrook equation. Use it when you want the exact answer and not an estimate.
- **Call:** `=FLUIDFRICTION.COLEBROOK(re, ed)`
- **Inputs:** Each input is one cell or one typed value. A range of many cells is not an input here.

  | Name | Type | Unit | Meaning | Limits |
  |---|---|---|---|---|
  | `re` | number | none | the Reynolds number | It must be a finite number greater than 0. |
  | `ed` | number | none | the relative roughness (roughness divided by diameter) | It must be a finite number of 0 or more. |
- **Result:** The Darcy friction factor, a number with no unit, greater than 0. In Excel it is a number in one cell. Its unit is no unit.
- **Errors:**
  - `#NUM!` with the hover text `invalid input <name>`: `re` or `ed` is not a finite number, `re` is 0 or less, or `ed` is less than 0. Correct the input that the text names.
  - `#NUM!` with the hover text `no value`: the formula gives no positive finite number. Change the inputs so that the result is a positive finite number.
  - Single precision: not available. Every Excel function uses double precision.
- **Example:** Type the formula in a cell. The cell shows the number after the arrow (12 digits).

  ```text
  =FLUIDFRICTION.COLEBROOK(100000,0.0001) -> 0.0185138660775
  ```
- **Method:** It solves the Colebrook equation with the Lambert W function.

### `CLAMOND`

- **In plain words:** Tells you the friction factor for swirling flow. It is almost as exact as `colebrook` and it is faster. It is the best choice for most work.
- **Call:** `=FLUIDFRICTION.CLAMOND(re, ed)`
- **Inputs:** Each input is one cell or one typed value. A range of many cells is not an input here.

  | Name | Type | Unit | Meaning | Limits |
  |---|---|---|---|---|
  | `re` | number | none | the Reynolds number | It must be a finite number greater than 0. |
  | `ed` | number | none | the relative roughness (roughness divided by diameter) | It must be a finite number of 0 or more. |
- **Result:** The Darcy friction factor, a number with no unit, greater than 0. In Excel it is a number in one cell. Its unit is no unit.
- **Errors:**
  - `#NUM!` with the hover text `invalid input <name>`: `re` or `ed` is not a finite number, `re` is 0 or less, or `ed` is less than 0. Correct the input that the text names.
  - `#NUM!` with the hover text `no value`: the formula gives no positive finite number. Change the inputs so that the result is a positive finite number.
  - Single precision: not available. Every Excel function uses double precision.
- **Example:** Type the formula in a cell. The cell shows the number after the arrow (12 digits).

  ```text
  =FLUIDFRICTION.CLAMOND(100000,0.0001) -> 0.0185138660775
  ```
- **Method:** It solves the Colebrook equation with a short, fast series of steps (the method of Clamond).

### `BLASIUS`

- **In plain words:** Tells you the friction factor for swirling flow in a smooth pipe, with a simple formula. Use it when the wall is very smooth.
- **Call:** `=FLUIDFRICTION.BLASIUS(re)`
- **Inputs:** Each input is one cell or one typed value. A range of many cells is not an input here.

  | Name | Type | Unit | Meaning | Limits |
  |---|---|---|---|---|
  | `re` | number | none | the Reynolds number | It must be a finite number greater than 0. The formula was made for 3000 to 200000. |
- **Result:** The Darcy friction factor, a number with no unit, greater than 0. It ignores the roughness. In Excel it is a number in one cell. Its unit is no unit.
- **Errors:**
  - `#NUM!` with the hover text `invalid input <name>`: `re` is not a finite number or is 0 or less. Correct the input that the text names.
  - `#NUM!` with the hover text `no value`: the formula gives no positive finite number. Change the inputs so that the result is a positive finite number.
  - Single precision: not available. Every Excel function uses double precision.
- **Example:** Type the formula in a cell. The cell shows the number after the arrow (12 digits).

  ```text
  =FLUIDFRICTION.BLASIUS(10000) -> 0.0316400000000
  ```
- **Method:** It divides 0.3164 by the fourth root of the Reynolds number.

### `PRANDTL_VON_KARMAN_NIKURADSE`

- **In plain words:** Tells you the friction factor for swirling flow in a perfectly smooth pipe, from a well known equation. Use it when you need a smooth-pipe value that is more exact than `blasius`.
- **Call:** `=FLUIDFRICTION.PRANDTL_VON_KARMAN_NIKURADSE(re)`
- **Inputs:** Each input is one cell or one typed value. A range of many cells is not an input here.

  | Name | Type | Unit | Meaning | Limits |
  |---|---|---|---|---|
  | `re` | number | none | the Reynolds number | It must be a finite number greater than 0. |
- **Result:** The Darcy friction factor, a number with no unit, greater than 0. It ignores the roughness. In Excel it is a number in one cell. Its unit is no unit.
- **Errors:**
  - `#NUM!` with the hover text `invalid input <name>`: `re` is not a finite number or is 0 or less. Correct the input that the text names.
  - `#NUM!` with the hover text `no value`: the formula gives no positive finite number. Change the inputs so that the result is a positive finite number.
  - Single precision: not available. Every Excel function uses double precision.
- **Example:** Type the formula in a cell. The cell shows the number after the arrow (12 digits).

  ```text
  =FLUIDFRICTION.PRANDTL_VON_KARMAN_NIKURADSE(100000) -> 0.0179897730843
  ```
- **Method:** It solves the Prandtl-von Karman-Nikuradse equation with the Lambert W function.

### `VON_KARMAN`

- **In plain words:** Tells you the friction factor for a very rough pipe when the flow is extremely fast. At that point only the roughness matters, and the speed does not.
- **Call:** `=FLUIDFRICTION.VON_KARMAN(ed)`
- **Inputs:** Each input is one cell or one typed value. A range of many cells is not an input here.

  | Name | Type | Unit | Meaning | Limits |
  |---|---|---|---|---|
  | `ed` | number | none | the relative roughness (roughness divided by diameter) | It must be a finite number of 0 or more. The value 0 gives no result. |
- **Result:** The Darcy friction factor, a number with no unit, greater than 0. In Excel it is a number in one cell. Its unit is no unit.
- **Errors:**
  - `#NUM!` with the hover text `invalid input <name>`: `ed` is not a finite number or is less than 0. Correct the input that the text names.
  - `#NUM!` with the hover text `no value`: the formula gives no positive finite number, for example when `ed` is 0. Change the inputs so that the result is a positive finite number.
  - Single precision: not available. Every Excel function uses double precision.
- **Example:** Type the formula in a cell. The cell shows the number after the arrow (12 digits).

  ```text
  =FLUIDFRICTION.VON_KARMAN(0.0001) -> 0.0119797970833
  ```
- **Method:** It uses the von Karman equation, which depends only on the relative roughness.

### `MOODY`

- **In plain words:** Tells you the friction factor for swirling flow in a rough pipe, with the formula of Moody (1947). You need it when you want to compare this formula with others, or to repeat a published result.
- **Call:** `=FLUIDFRICTION.MOODY(re, ed)`
- **Inputs:** Each input is one cell or one typed value. A range of many cells is not an input here.

  | Name | Type | Unit | Meaning | Limits |
  |---|---|---|---|---|
  | `re` | number | none | the Reynolds number | It must be a finite number greater than 0. Best range: 4000 to 100 million; roughness 0 to below 0.01. |
  | `ed` | number | none | the relative roughness (roughness divided by diameter) | It must be a finite number of 0 or more. |
- **Result:** The Darcy friction factor, a number with no unit, greater than 0. In Excel it is a number in one cell. Its unit is no unit.
- **Errors:**
  - `#NUM!` with the hover text `invalid input <name>`: `re` or `ed` is not a finite number, `re` is 0 or less, or `ed` is less than 0. Correct the input that the text names.
  - `#NUM!` with the hover text `no value`: the formula gives no positive finite number. Change the inputs so that the result is a positive finite number.
  - Single precision: not available. Every Excel function uses double precision.
- **Example:** Type the formula in a cell. The cell shows the number after the arrow (12 digits).

  ```text
  =FLUIDFRICTION.MOODY(100000,0.0001) -> 0.0180918566681
  ```
- **Method:** It uses the formula of Moody (1947), written as one expression.

### `ALSHUL_1952`

- **In plain words:** Tells you the friction factor for swirling flow in a rough pipe, with the formula of Alshul (1952). You need it when you want to compare this formula with others, or to repeat a published result.
- **Call:** `=FLUIDFRICTION.ALSHUL_1952(re, ed)`
- **Inputs:** Each input is one cell or one typed value. A range of many cells is not an input here.

  | Name | Type | Unit | Meaning | Limits |
  |---|---|---|---|---|
  | `re` | number | none | the Reynolds number | It must be a finite number greater than 0. The author gave no range. |
  | `ed` | number | none | the relative roughness (roughness divided by diameter) | It must be a finite number of 0 or more. |
- **Result:** The Darcy friction factor, a number with no unit, greater than 0. In Excel it is a number in one cell. Its unit is no unit.
- **Errors:**
  - `#NUM!` with the hover text `invalid input <name>`: `re` or `ed` is not a finite number, `re` is 0 or less, or `ed` is less than 0. Correct the input that the text names.
  - `#NUM!` with the hover text `no value`: the formula gives no positive finite number. Change the inputs so that the result is a positive finite number.
  - Single precision: not available. Every Excel function uses double precision.
- **Example:** Type the formula in a cell. The cell shows the number after the arrow (12 digits).

  ```text
  =FLUIDFRICTION.ALSHUL_1952(100000,0.0001) -> 0.0183829978257
  ```
- **Method:** It uses the formula of Alshul (1952), written as one expression.

### `WOOD_1966`

- **In plain words:** Tells you the friction factor for swirling flow in a rough pipe, with the formula of Wood (1966). You need it when you want to compare this formula with others, or to repeat a published result.
- **Call:** `=FLUIDFRICTION.WOOD_1966(re, ed)`
- **Inputs:** Each input is one cell or one typed value. A range of many cells is not an input here.

  | Name | Type | Unit | Meaning | Limits |
  |---|---|---|---|---|
  | `re` | number | none | the Reynolds number | It must be a finite number greater than 0. Best range: 4000 to 50 million; roughness 0.00001 to 0.04. |
  | `ed` | number | none | the relative roughness (roughness divided by diameter) | It must be a finite number of 0 or more. |
- **Result:** The Darcy friction factor, a number with no unit, greater than 0. In Excel it is a number in one cell. Its unit is no unit.
- **Errors:**
  - `#NUM!` with the hover text `invalid input <name>`: `re` or `ed` is not a finite number, `re` is 0 or less, or `ed` is less than 0. Correct the input that the text names.
  - `#NUM!` with the hover text `no value`: the formula gives no positive finite number. Change the inputs so that the result is a positive finite number.
  - Single precision: not available. Every Excel function uses double precision.
- **Example:** Type the formula in a cell. The cell shows the number after the arrow (12 digits).

  ```text
  =FLUIDFRICTION.WOOD_1966(100000,0.0001) -> 0.0215875705601
  ```
- **Method:** It uses the formula of Wood (1966), written as one expression.

### `CHURCHILL_1973`

- **In plain words:** Tells you the friction factor for swirling flow in a rough pipe, with the formula of Churchill (1973). You need it when you want to compare this formula with others, or to repeat a published result.
- **Call:** `=FLUIDFRICTION.CHURCHILL_1973(re, ed)`
- **Inputs:** Each input is one cell or one typed value. A range of many cells is not an input here.

  | Name | Type | Unit | Meaning | Limits |
  |---|---|---|---|---|
  | `re` | number | none | the Reynolds number | It must be a finite number greater than 0. The author gave no range. |
  | `ed` | number | none | the relative roughness (roughness divided by diameter) | It must be a finite number of 0 or more. |
- **Result:** The Darcy friction factor, a number with no unit, greater than 0. In Excel it is a number in one cell. Its unit is no unit.
- **Errors:**
  - `#NUM!` with the hover text `invalid input <name>`: `re` or `ed` is not a finite number, `re` is 0 or less, or `ed` is less than 0. Correct the input that the text names.
  - `#NUM!` with the hover text `no value`: the formula gives no positive finite number. Change the inputs so that the result is a positive finite number.
  - Single precision: not available. Every Excel function uses double precision.
- **Example:** Type the formula in a cell. The cell shows the number after the arrow (12 digits).

  ```text
  =FLUIDFRICTION.CHURCHILL_1973(100000,0.0001) -> 0.0184670869448
  ```
- **Method:** It uses the formula of Churchill (1973), written as one expression.

### `ECK_1973`

- **In plain words:** Tells you the friction factor for swirling flow in a rough pipe, with the formula of Eck (1973). You need it when you want to compare this formula with others, or to repeat a published result.
- **Call:** `=FLUIDFRICTION.ECK_1973(re, ed)`
- **Inputs:** Each input is one cell or one typed value. A range of many cells is not an input here.

  | Name | Type | Unit | Meaning | Limits |
  |---|---|---|---|---|
  | `re` | number | none | the Reynolds number | It must be a finite number greater than 0. The author gave no range. |
  | `ed` | number | none | the relative roughness (roughness divided by diameter) | It must be a finite number of 0 or more. |
- **Result:** The Darcy friction factor, a number with no unit, greater than 0. In Excel it is a number in one cell. Its unit is no unit.
- **Errors:**
  - `#NUM!` with the hover text `invalid input <name>`: `re` or `ed` is not a finite number, `re` is 0 or less, or `ed` is less than 0. Correct the input that the text names.
  - `#NUM!` with the hover text `no value`: the formula gives no positive finite number. Change the inputs so that the result is a positive finite number.
  - Single precision: not available. Every Excel function uses double precision.
- **Example:** Type the formula in a cell. The cell shows the number after the arrow (12 digits).

  ```text
  =FLUIDFRICTION.ECK_1973(100000,0.0001) -> 0.0177566697349
  ```
- **Method:** It uses the formula of Eck (1973), written as one expression.

### `JAIN_1976`

- **In plain words:** Tells you the friction factor for swirling flow in a rough pipe, with the formula of Jain (1976). You need it when you want to compare this formula with others, or to repeat a published result.
- **Call:** `=FLUIDFRICTION.JAIN_1976(re, ed)`
- **Inputs:** Each input is one cell or one typed value. A range of many cells is not an input here.

  | Name | Type | Unit | Meaning | Limits |
  |---|---|---|---|---|
  | `re` | number | none | the Reynolds number | It must be a finite number greater than 0. Best range: 5000 to 10 million; roughness 0.00004 to 0.05. |
  | `ed` | number | none | the relative roughness (roughness divided by diameter) | It must be a finite number of 0 or more. |
- **Result:** The Darcy friction factor, a number with no unit, greater than 0. In Excel it is a number in one cell. Its unit is no unit.
- **Errors:**
  - `#NUM!` with the hover text `invalid input <name>`: `re` or `ed` is not a finite number, `re` is 0 or less, or `ed` is less than 0. Correct the input that the text names.
  - `#NUM!` with the hover text `no value`: the formula gives no positive finite number. Change the inputs so that the result is a positive finite number.
  - Single precision: not available. Every Excel function uses double precision.
- **Example:** Type the formula in a cell. The cell shows the number after the arrow (12 digits).

  ```text
  =FLUIDFRICTION.JAIN_1976(100000,0.0001) -> 0.0184365603127
  ```
- **Method:** It uses the formula of Jain (1976), written as one expression.

### `SWAMEE_JAIN_1976`

- **In plain words:** Tells you the friction factor for swirling flow in a rough pipe, with the formula of Swamee and Jain (1976). You need it when you want to compare this formula with others, or to repeat a published result.
- **Call:** `=FLUIDFRICTION.SWAMEE_JAIN_1976(re, ed)`
- **Inputs:** Each input is one cell or one typed value. A range of many cells is not an input here.

  | Name | Type | Unit | Meaning | Limits |
  |---|---|---|---|---|
  | `re` | number | none | the Reynolds number | It must be a finite number greater than 0. Best range: 5000 to 100 million; roughness 0.000001 to 0.05. |
  | `ed` | number | none | the relative roughness (roughness divided by diameter) | It must be a finite number of 0 or more. |
- **Result:** The Darcy friction factor, a number with no unit, greater than 0. In Excel it is a number in one cell. Its unit is no unit.
- **Errors:**
  - `#NUM!` with the hover text `invalid input <name>`: `re` or `ed` is not a finite number, `re` is 0 or less, or `ed` is less than 0. Correct the input that the text names.
  - `#NUM!` with the hover text `no value`: the formula gives no positive finite number. Change the inputs so that the result is a positive finite number.
  - Single precision: not available. Every Excel function uses double precision.
- **Example:** Type the formula in a cell. The cell shows the number after the arrow (12 digits).

  ```text
  =FLUIDFRICTION.SWAMEE_JAIN_1976(100000,0.0001) -> 0.0184524244319
  ```
- **Method:** It uses the formula of Swamee and Jain (1976), written as one expression.

### `CHURCHILL_1977`

- **In plain words:** Tells you the friction factor for swirling flow in a rough pipe, with the formula of Churchill (1977). You need it when you want to compare this formula with others, or to repeat a published result.
- **Call:** `=FLUIDFRICTION.CHURCHILL_1977(re, ed)`
- **Inputs:** Each input is one cell or one typed value. A range of many cells is not an input here.

  | Name | Type | Unit | Meaning | Limits |
  |---|---|---|---|---|
  | `re` | number | none | the Reynolds number | It must be a finite number greater than 0. The author gave no range. |
  | `ed` | number | none | the relative roughness (roughness divided by diameter) | It must be a finite number of 0 or more. |
- **Result:** The Darcy friction factor, a number with no unit, greater than 0. In Excel it is a number in one cell. Its unit is no unit.
- **Errors:**
  - `#NUM!` with the hover text `invalid input <name>`: `re` or `ed` is not a finite number, `re` is 0 or less, or `ed` is less than 0. Correct the input that the text names.
  - `#NUM!` with the hover text `no value`: the formula gives no positive finite number. Change the inputs so that the result is a positive finite number.
  - Single precision: not available. Every Excel function uses double precision.
- **Example:** Type the formula in a cell. The cell shows the number after the arrow (12 digits).

  ```text
  =FLUIDFRICTION.CHURCHILL_1977(100000,0.0001) -> 0.0184626245663
  ```
- **Method:** It uses the formula of Churchill (1977), written as one expression.

### `CHEN_1979`

- **In plain words:** Tells you the friction factor for swirling flow in a rough pipe, with the formula of Chen (1979). You need it when you want to compare this formula with others, or to repeat a published result.
- **Call:** `=FLUIDFRICTION.CHEN_1979(re, ed)`
- **Inputs:** Each input is one cell or one typed value. A range of many cells is not an input here.

  | Name | Type | Unit | Meaning | Limits |
  |---|---|---|---|---|
  | `re` | number | none | the Reynolds number | It must be a finite number greater than 0. Best range: 4000 to 400 million; roughness 0.0000001 to 0.05. |
  | `ed` | number | none | the relative roughness (roughness divided by diameter) | It must be a finite number of 0 or more. |
- **Result:** The Darcy friction factor, a number with no unit, greater than 0. In Excel it is a number in one cell. Its unit is no unit.
- **Errors:**
  - `#NUM!` with the hover text `invalid input <name>`: `re` or `ed` is not a finite number, `re` is 0 or less, or `ed` is less than 0. Correct the input that the text names.
  - `#NUM!` with the hover text `no value`: the formula gives no positive finite number. Change the inputs so that the result is a positive finite number.
  - Single precision: not available. Every Excel function uses double precision.
- **Example:** Type the formula in a cell. The cell shows the number after the arrow (12 digits).

  ```text
  =FLUIDFRICTION.CHEN_1979(100000,0.0001) -> 0.0185528175075
  ```
- **Method:** It uses the formula of Chen (1979), written as one expression.

### `ROUND_1980`

- **In plain words:** Tells you the friction factor for swirling flow in a rough pipe, with the formula of Round (1980). You need it when you want to compare this formula with others, or to repeat a published result.
- **Call:** `=FLUIDFRICTION.ROUND_1980(re, ed)`
- **Inputs:** Each input is one cell or one typed value. A range of many cells is not an input here.

  | Name | Type | Unit | Meaning | Limits |
  |---|---|---|---|---|
  | `re` | number | none | the Reynolds number | It must be a finite number greater than 0. Best range: 4000 to 400 million; roughness 0 to 0.05. |
  | `ed` | number | none | the relative roughness (roughness divided by diameter) | It must be a finite number of 0 or more. |
- **Result:** The Darcy friction factor, a number with no unit, greater than 0. In Excel it is a number in one cell. Its unit is no unit.
- **Errors:**
  - `#NUM!` with the hover text `invalid input <name>`: `re` or `ed` is not a finite number, `re` is 0 or less, or `ed` is less than 0. Correct the input that the text names.
  - `#NUM!` with the hover text `no value`: the formula gives no positive finite number. Change the inputs so that the result is a positive finite number.
  - Single precision: not available. Every Excel function uses double precision.
- **Example:** Type the formula in a cell. The cell shows the number after the arrow (12 digits).

  ```text
  =FLUIDFRICTION.ROUND_1980(100000,0.0001) -> 0.0183147539124
  ```
- **Method:** It uses the formula of Round (1980), written as one expression.

### `SHACHAM_1980`

- **In plain words:** Tells you the friction factor for swirling flow in a rough pipe, with the formula of Shacham (1980). You need it when you want to compare this formula with others, or to repeat a published result.
- **Call:** `=FLUIDFRICTION.SHACHAM_1980(re, ed)`
- **Inputs:** Each input is one cell or one typed value. A range of many cells is not an input here.

  | Name | Type | Unit | Meaning | Limits |
  |---|---|---|---|---|
  | `re` | number | none | the Reynolds number | It must be a finite number greater than 0. Best range: 4000 to 400 million. |
  | `ed` | number | none | the relative roughness (roughness divided by diameter) | It must be a finite number of 0 or more. |
- **Result:** The Darcy friction factor, a number with no unit, greater than 0. In Excel it is a number in one cell. Its unit is no unit.
- **Errors:**
  - `#NUM!` with the hover text `invalid input <name>`: `re` or `ed` is not a finite number, `re` is 0 or less, or `ed` is less than 0. Correct the input that the text names.
  - `#NUM!` with the hover text `no value`: the formula gives no positive finite number. Change the inputs so that the result is a positive finite number.
  - Single precision: not available. Every Excel function uses double precision.
- **Example:** Type the formula in a cell. The cell shows the number after the arrow (12 digits).

  ```text
  =FLUIDFRICTION.SHACHAM_1980(100000,0.0001) -> 0.0186064121510
  ```
- **Method:** It uses the formula of Shacham (1980), written as one expression.

### `BARR_1981`

- **In plain words:** Tells you the friction factor for swirling flow in a rough pipe, with the formula of Barr (1981). You need it when you want to compare this formula with others, or to repeat a published result.
- **Call:** `=FLUIDFRICTION.BARR_1981(re, ed)`
- **Inputs:** Each input is one cell or one typed value. A range of many cells is not an input here.

  | Name | Type | Unit | Meaning | Limits |
  |---|---|---|---|---|
  | `re` | number | none | the Reynolds number | It must be a finite number greater than 0. The author gave no range. |
  | `ed` | number | none | the relative roughness (roughness divided by diameter) | It must be a finite number of 0 or more. |
- **Result:** The Darcy friction factor, a number with no unit, greater than 0. In Excel it is a number in one cell. Its unit is no unit.
- **Errors:**
  - `#NUM!` with the hover text `invalid input <name>`: `re` or `ed` is not a finite number, `re` is 0 or less, or `ed` is less than 0. Correct the input that the text names.
  - `#NUM!` with the hover text `no value`: the formula gives no positive finite number. Change the inputs so that the result is a positive finite number.
  - Single precision: not available. Every Excel function uses double precision.
- **Example:** Type the formula in a cell. The cell shows the number after the arrow (12 digits).

  ```text
  =FLUIDFRICTION.BARR_1981(100000,0.0001) -> 0.0184983603278
  ```
- **Method:** It uses the formula of Barr (1981), written as one expression.

### `ZIGRANG_SYLVESTER_1`

- **In plain words:** Tells you the friction factor for swirling flow in a rough pipe, with the formula of Zigrang and Sylvester (1982), first formula. You need it when you want to compare this formula with others, or to repeat a published result.
- **Call:** `=FLUIDFRICTION.ZIGRANG_SYLVESTER_1(re, ed)`
- **Inputs:** Each input is one cell or one typed value. A range of many cells is not an input here.

  | Name | Type | Unit | Meaning | Limits |
  |---|---|---|---|---|
  | `re` | number | none | the Reynolds number | It must be a finite number greater than 0. Best range: 4000 to 100 million; roughness 0.00004 to 0.05. |
  | `ed` | number | none | the relative roughness (roughness divided by diameter) | It must be a finite number of 0 or more. |
- **Result:** The Darcy friction factor, a number with no unit, greater than 0. In Excel it is a number in one cell. Its unit is no unit.
- **Errors:**
  - `#NUM!` with the hover text `invalid input <name>`: `re` or `ed` is not a finite number, `re` is 0 or less, or `ed` is less than 0. Correct the input that the text names.
  - `#NUM!` with the hover text `no value`: the formula gives no positive finite number. Change the inputs so that the result is a positive finite number.
  - Single precision: not available. Every Excel function uses double precision.
- **Example:** Type the formula in a cell. The cell shows the number after the arrow (12 digits).

  ```text
  =FLUIDFRICTION.ZIGRANG_SYLVESTER_1(100000,0.0001) -> 0.0186468924260
  ```
- **Method:** It uses the formula of Zigrang and Sylvester (1982), first formula, written as one expression.

### `ZIGRANG_SYLVESTER_2`

- **In plain words:** Tells you the friction factor for swirling flow in a rough pipe, with the formula of Zigrang and Sylvester (1982), second formula. You need it when you want to compare this formula with others, or to repeat a published result.
- **Call:** `=FLUIDFRICTION.ZIGRANG_SYLVESTER_2(re, ed)`
- **Inputs:** Each input is one cell or one typed value. A range of many cells is not an input here.

  | Name | Type | Unit | Meaning | Limits |
  |---|---|---|---|---|
  | `re` | number | none | the Reynolds number | It must be a finite number greater than 0. Best range: 4000 to 100 million; roughness 0.00004 to 0.05. |
  | `ed` | number | none | the relative roughness (roughness divided by diameter) | It must be a finite number of 0 or more. |
- **Result:** The Darcy friction factor, a number with no unit, greater than 0. In Excel it is a number in one cell. Its unit is no unit.
- **Errors:**
  - `#NUM!` with the hover text `invalid input <name>`: `re` or `ed` is not a finite number, `re` is 0 or less, or `ed` is less than 0. Correct the input that the text names.
  - `#NUM!` with the hover text `no value`: the formula gives no positive finite number. Change the inputs so that the result is a positive finite number.
  - Single precision: not available. Every Excel function uses double precision.
- **Example:** Type the formula in a cell. The cell shows the number after the arrow (12 digits).

  ```text
  =FLUIDFRICTION.ZIGRANG_SYLVESTER_2(100000,0.0001) -> 0.0185002131236
  ```
- **Method:** It uses the formula of Zigrang and Sylvester (1982), second formula, written as one expression.

### `HAALAND`

- **In plain words:** Tells you the friction factor for swirling flow in a rough pipe, with the formula of Haaland (1983). You need it when you want to compare this formula with others, or to repeat a published result.
- **Call:** `=FLUIDFRICTION.HAALAND(re, ed)`
- **Inputs:** Each input is one cell or one typed value. A range of many cells is not an input here.

  | Name | Type | Unit | Meaning | Limits |
  |---|---|---|---|---|
  | `re` | number | none | the Reynolds number | It must be a finite number greater than 0. Best range: 4000 to 100 million; roughness 0.000001 to 0.05. |
  | `ed` | number | none | the relative roughness (roughness divided by diameter) | It must be a finite number of 0 or more. |
- **Result:** The Darcy friction factor, a number with no unit, greater than 0. In Excel it is a number in one cell. Its unit is no unit.
- **Errors:**
  - `#NUM!` with the hover text `invalid input <name>`: `re` or `ed` is not a finite number, `re` is 0 or less, or `ed` is less than 0. Correct the input that the text names.
  - `#NUM!` with the hover text `no value`: the formula gives no positive finite number. Change the inputs so that the result is a positive finite number.
  - Single precision: not available. Every Excel function uses double precision.
- **Example:** Type the formula in a cell. The cell shows the number after the arrow (12 digits).

  ```text
  =FLUIDFRICTION.HAALAND(100000,0.0001) -> 0.0182650530148
  ```
- **Method:** It uses the formula of Haaland (1983), written as one expression.

### `SERGHIDES_1`

- **In plain words:** Tells you the friction factor for swirling flow in a rough pipe, with the formula of Serghides (1984), first formula. You need it when you want to compare this formula with others, or to repeat a published result.
- **Call:** `=FLUIDFRICTION.SERGHIDES_1(re, ed)`
- **Inputs:** Each input is one cell or one typed value. A range of many cells is not an input here.

  | Name | Type | Unit | Meaning | Limits |
  |---|---|---|---|---|
  | `re` | number | none | the Reynolds number | It must be a finite number greater than 0. The author gave no range. |
  | `ed` | number | none | the relative roughness (roughness divided by diameter) | It must be a finite number of 0 or more. |
- **Result:** The Darcy friction factor, a number with no unit, greater than 0. In Excel it is a number in one cell. Its unit is no unit.
- **Errors:**
  - `#NUM!` with the hover text `invalid input <name>`: `re` or `ed` is not a finite number, `re` is 0 or less, or `ed` is less than 0. Correct the input that the text names.
  - `#NUM!` with the hover text `no value`: the formula gives no positive finite number. Change the inputs so that the result is a positive finite number.
  - Single precision: not available. Every Excel function uses double precision.
- **Example:** Type the formula in a cell. The cell shows the number after the arrow (12 digits).

  ```text
  =FLUIDFRICTION.SERGHIDES_1(100000,0.0001) -> 0.0185135898318
  ```
- **Method:** It uses the formula of Serghides (1984), first formula, written as one expression.

### `SERGHIDES_2`

- **In plain words:** Tells you the friction factor for swirling flow in a rough pipe, with the formula of Serghides (1984), second formula. You need it when you want to compare this formula with others, or to repeat a published result.
- **Call:** `=FLUIDFRICTION.SERGHIDES_2(re, ed)`
- **Inputs:** Each input is one cell or one typed value. A range of many cells is not an input here.

  | Name | Type | Unit | Meaning | Limits |
  |---|---|---|---|---|
  | `re` | number | none | the Reynolds number | It must be a finite number greater than 0. The author gave no range. |
  | `ed` | number | none | the relative roughness (roughness divided by diameter) | It must be a finite number of 0 or more. |
- **Result:** The Darcy friction factor, a number with no unit, greater than 0. In Excel it is a number in one cell. Its unit is no unit.
- **Errors:**
  - `#NUM!` with the hover text `invalid input <name>`: `re` or `ed` is not a finite number, `re` is 0 or less, or `ed` is less than 0. Correct the input that the text names.
  - `#NUM!` with the hover text `no value`: the formula gives no positive finite number. Change the inputs so that the result is a positive finite number.
  - Single precision: not available. Every Excel function uses double precision.
- **Example:** Type the formula in a cell. The cell shows the number after the arrow (12 digits).

  ```text
  =FLUIDFRICTION.SERGHIDES_2(100000,0.0001) -> 0.0184863775607
  ```
- **Method:** It uses the formula of Serghides (1984), second formula, written as one expression.

### `TSAL_1989`

- **In plain words:** Tells you the friction factor for swirling flow in a rough pipe, with the formula of Tsal (1989). You need it when you want to compare this formula with others, or to repeat a published result.
- **Call:** `=FLUIDFRICTION.TSAL_1989(re, ed)`
- **Inputs:** Each input is one cell or one typed value. A range of many cells is not an input here.

  | Name | Type | Unit | Meaning | Limits |
  |---|---|---|---|---|
  | `re` | number | none | the Reynolds number | It must be a finite number greater than 0. Best range: 4000 to 100 million; roughness 0 to 0.05. |
  | `ed` | number | none | the relative roughness (roughness divided by diameter) | It must be a finite number of 0 or more. |
- **Result:** The Darcy friction factor, a number with no unit, greater than 0. In Excel it is a number in one cell. Its unit is no unit.
- **Errors:**
  - `#NUM!` with the hover text `invalid input <name>`: `re` or `ed` is not a finite number, `re` is 0 or less, or `ed` is less than 0. Correct the input that the text names.
  - `#NUM!` with the hover text `no value`: the formula gives no positive finite number. Change the inputs so that the result is a positive finite number.
  - Single precision: not available. Every Excel function uses double precision.
- **Example:** Type the formula in a cell. The cell shows the number after the arrow (12 digits).

  ```text
  =FLUIDFRICTION.TSAL_1989(100000,0.0001) -> 0.0183829978257
  ```
- **Method:** It uses the formula of Tsal (1989), written as one expression.

### `MANADILLI_1997`

- **In plain words:** Tells you the friction factor for swirling flow in a rough pipe, with the formula of Manadilli (1997). You need it when you want to compare this formula with others, or to repeat a published result.
- **Call:** `=FLUIDFRICTION.MANADILLI_1997(re, ed)`
- **Inputs:** Each input is one cell or one typed value. A range of many cells is not an input here.

  | Name | Type | Unit | Meaning | Limits |
  |---|---|---|---|---|
  | `re` | number | none | the Reynolds number | It must be a finite number greater than 0. Best range: 5245 to 100 million; roughness 0 to 0.05. |
  | `ed` | number | none | the relative roughness (roughness divided by diameter) | It must be a finite number of 0 or more. |
- **Result:** The Darcy friction factor, a number with no unit, greater than 0. In Excel it is a number in one cell. Its unit is no unit.
- **Errors:**
  - `#NUM!` with the hover text `invalid input <name>`: `re` or `ed` is not a finite number, `re` is 0 or less, or `ed` is less than 0. Correct the input that the text names.
  - `#NUM!` with the hover text `no value`: the formula gives no positive finite number. Change the inputs so that the result is a positive finite number.
  - Single precision: not available. Every Excel function uses double precision.
- **Example:** Type the formula in a cell. The cell shows the number after the arrow (12 digits).

  ```text
  =FLUIDFRICTION.MANADILLI_1997(100000,0.0001) -> 0.0185696464972
  ```
- **Method:** It uses the formula of Manadilli (1997), written as one expression.

### `ROMEO_2002`

- **In plain words:** Tells you the friction factor for swirling flow in a rough pipe, with the formula of Romeo (2002). You need it when you want to compare this formula with others, or to repeat a published result.
- **Call:** `=FLUIDFRICTION.ROMEO_2002(re, ed)`
- **Inputs:** Each input is one cell or one typed value. A range of many cells is not an input here.

  | Name | Type | Unit | Meaning | Limits |
  |---|---|---|---|---|
  | `re` | number | none | the Reynolds number | It must be a finite number greater than 0. Best range: 3000 to 150 million; roughness 0 to 0.05. |
  | `ed` | number | none | the relative roughness (roughness divided by diameter) | It must be a finite number of 0 or more. |
- **Result:** The Darcy friction factor, a number with no unit, greater than 0. In Excel it is a number in one cell. Its unit is no unit.
- **Errors:**
  - `#NUM!` with the hover text `invalid input <name>`: `re` or `ed` is not a finite number, `re` is 0 or less, or `ed` is less than 0. Correct the input that the text names.
  - `#NUM!` with the hover text `no value`: the formula gives no positive finite number. Change the inputs so that the result is a positive finite number.
  - Single precision: not available. Every Excel function uses double precision.
- **Example:** Type the formula in a cell. The cell shows the number after the arrow (12 digits).

  ```text
  =FLUIDFRICTION.ROMEO_2002(100000,0.0001) -> 0.0185302912197
  ```
- **Method:** It uses the formula of Romeo (2002), written as one expression.

### `SONNAD_GOUDAR_2006`

- **In plain words:** Tells you the friction factor for swirling flow in a rough pipe, with the formula of Sonnad and Goudar (2006). You need it when you want to compare this formula with others, or to repeat a published result.
- **Call:** `=FLUIDFRICTION.SONNAD_GOUDAR_2006(re, ed)`
- **Inputs:** Each input is one cell or one typed value. A range of many cells is not an input here.

  | Name | Type | Unit | Meaning | Limits |
  |---|---|---|---|---|
  | `re` | number | none | the Reynolds number | It must be a finite number greater than 0. Best range: 4000 to 100 million; roughness 0.000001 to 0.05. |
  | `ed` | number | none | the relative roughness (roughness divided by diameter) | It must be a finite number of 0 or more. |
- **Result:** The Darcy friction factor, a number with no unit, greater than 0. In Excel it is a number in one cell. Its unit is no unit.
- **Errors:**
  - `#NUM!` with the hover text `invalid input <name>`: `re` or `ed` is not a finite number, `re` is 0 or less, or `ed` is less than 0. Correct the input that the text names.
  - `#NUM!` with the hover text `no value`: the formula gives no positive finite number. Change the inputs so that the result is a positive finite number.
  - Single precision: not available. Every Excel function uses double precision.
- **Example:** Type the formula in a cell. The cell shows the number after the arrow (12 digits).

  ```text
  =FLUIDFRICTION.SONNAD_GOUDAR_2006(100000,0.0001) -> 0.0185971269898
  ```
- **Method:** It uses the formula of Sonnad and Goudar (2006), written as one expression.

### `RAO_KUMAR_2007`

- **In plain words:** Tells you the friction factor for swirling flow in a rough pipe, with the formula of Rao and Kumar (2007). You need it when you want to compare this formula with others, or to repeat a published result.
- **Call:** `=FLUIDFRICTION.RAO_KUMAR_2007(re, ed)`
- **Inputs:** Each input is one cell or one typed value. A range of many cells is not an input here.

  | Name | Type | Unit | Meaning | Limits |
  |---|---|---|---|---|
  | `re` | number | none | the Reynolds number | It must be a finite number greater than 0. The author gave no range. |
  | `ed` | number | none | the relative roughness (roughness divided by diameter) | It must be a finite number of 0 or more. |
- **Result:** The Darcy friction factor, a number with no unit, greater than 0. In Excel it is a number in one cell. Its unit is no unit.
- **Errors:**
  - `#NUM!` with the hover text `invalid input <name>`: `re` or `ed` is not a finite number, `re` is 0 or less, or `ed` is less than 0. Correct the input that the text names.
  - `#NUM!` with the hover text `no value`: the formula gives no positive finite number. Change the inputs so that the result is a positive finite number.
  - Single precision: not available. Every Excel function uses double precision.
- **Example:** Type the formula in a cell. The cell shows the number after the arrow (12 digits).

  ```text
  =FLUIDFRICTION.RAO_KUMAR_2007(100000,0.0001) -> 0.0119775933460
  ```
- **Method:** It uses the formula of Rao and Kumar (2007), written as one expression.

### `BUZZELLI_2008`

- **In plain words:** Tells you the friction factor for swirling flow in a rough pipe, with the formula of Buzzelli (2008). You need it when you want to compare this formula with others, or to repeat a published result.
- **Call:** `=FLUIDFRICTION.BUZZELLI_2008(re, ed)`
- **Inputs:** Each input is one cell or one typed value. A range of many cells is not an input here.

  | Name | Type | Unit | Meaning | Limits |
  |---|---|---|---|---|
  | `re` | number | none | the Reynolds number | It must be a finite number greater than 0. The author gave no range. |
  | `ed` | number | none | the relative roughness (roughness divided by diameter) | It must be a finite number of 0 or more. |
- **Result:** The Darcy friction factor, a number with no unit, greater than 0. In Excel it is a number in one cell. Its unit is no unit.
- **Errors:**
  - `#NUM!` with the hover text `invalid input <name>`: `re` or `ed` is not a finite number, `re` is 0 or less, or `ed` is less than 0. Correct the input that the text names.
  - `#NUM!` with the hover text `no value`: the formula gives no positive finite number. Change the inputs so that the result is a positive finite number.
  - Single precision: not available. Every Excel function uses double precision.
- **Example:** Type the formula in a cell. The cell shows the number after the arrow (12 digits).

  ```text
  =FLUIDFRICTION.BUZZELLI_2008(100000,0.0001) -> 0.0185139484014
  ```
- **Method:** It uses the formula of Buzzelli (2008), written as one expression.

### `AVCI_KARAGOZ_2009`

- **In plain words:** Tells you the friction factor for swirling flow in a rough pipe, with the formula of Avci and Karagoz (2009). You need it when you want to compare this formula with others, or to repeat a published result.
- **Call:** `=FLUIDFRICTION.AVCI_KARAGOZ_2009(re, ed)`
- **Inputs:** Each input is one cell or one typed value. A range of many cells is not an input here.

  | Name | Type | Unit | Meaning | Limits |
  |---|---|---|---|---|
  | `re` | number | none | the Reynolds number | It must be a finite number greater than 0. The author gave no range. |
  | `ed` | number | none | the relative roughness (roughness divided by diameter) | It must be a finite number of 0 or more. |
- **Result:** The Darcy friction factor, a number with no unit, greater than 0. In Excel it is a number in one cell. Its unit is no unit.
- **Errors:**
  - `#NUM!` with the hover text `invalid input <name>`: `re` or `ed` is not a finite number, `re` is 0 or less, or `ed` is less than 0. Correct the input that the text names.
  - `#NUM!` with the hover text `no value`: the formula gives no positive finite number. Change the inputs so that the result is a positive finite number.
  - Single precision: not available. Every Excel function uses double precision.
- **Example:** Type the formula in a cell. The cell shows the number after the arrow (12 digits).

  ```text
  =FLUIDFRICTION.AVCI_KARAGOZ_2009(100000,0.0001) -> 0.0185705806107
  ```
- **Method:** It uses the formula of Avci and Karagoz (2009), written as one expression.

### `PAPAEVANGELO_2010`

- **In plain words:** Tells you the friction factor for swirling flow in a rough pipe, with the formula of Papaevangelo (2010). You need it when you want to compare this formula with others, or to repeat a published result.
- **Call:** `=FLUIDFRICTION.PAPAEVANGELO_2010(re, ed)`
- **Inputs:** Each input is one cell or one typed value. A range of many cells is not an input here.

  | Name | Type | Unit | Meaning | Limits |
  |---|---|---|---|---|
  | `re` | number | none | the Reynolds number | It must be a finite number greater than 0. Best range: 10000 to 10 million; roughness 0.00001 to 0.001. |
  | `ed` | number | none | the relative roughness (roughness divided by diameter) | It must be a finite number of 0 or more. |
- **Result:** The Darcy friction factor, a number with no unit, greater than 0. In Excel it is a number in one cell. Its unit is no unit.
- **Errors:**
  - `#NUM!` with the hover text `invalid input <name>`: `re` or `ed` is not a finite number, `re` is 0 or less, or `ed` is less than 0. Correct the input that the text names.
  - `#NUM!` with the hover text `no value`: the formula gives no positive finite number. Change the inputs so that the result is a positive finite number.
  - Single precision: not available. Every Excel function uses double precision.
- **Example:** Type the formula in a cell. The cell shows the number after the arrow (12 digits).

  ```text
  =FLUIDFRICTION.PAPAEVANGELO_2010(100000,0.0001) -> 0.0185251284215
  ```
- **Method:** It uses the formula of Papaevangelo (2010), written as one expression.

### `BRKIC_2011_1`

- **In plain words:** Tells you the friction factor for swirling flow in a rough pipe, with the formula of Brkic (2011), first formula. You need it when you want to compare this formula with others, or to repeat a published result.
- **Call:** `=FLUIDFRICTION.BRKIC_2011_1(re, ed)`
- **Inputs:** Each input is one cell or one typed value. A range of many cells is not an input here.

  | Name | Type | Unit | Meaning | Limits |
  |---|---|---|---|---|
  | `re` | number | none | the Reynolds number | It must be a finite number greater than 0. The author gave no range. |
  | `ed` | number | none | the relative roughness (roughness divided by diameter) | It must be a finite number of 0 or more. |
- **Result:** The Darcy friction factor, a number with no unit, greater than 0. In Excel it is a number in one cell. Its unit is no unit.
- **Errors:**
  - `#NUM!` with the hover text `invalid input <name>`: `re` or `ed` is not a finite number, `re` is 0 or less, or `ed` is less than 0. Correct the input that the text names.
  - `#NUM!` with the hover text `no value`: the formula gives no positive finite number. Change the inputs so that the result is a positive finite number.
  - Single precision: not available. Every Excel function uses double precision.
- **Example:** Type the formula in a cell. The cell shows the number after the arrow (12 digits).

  ```text
  =FLUIDFRICTION.BRKIC_2011_1(100000,0.0001) -> 0.0181245587414
  ```
- **Method:** It uses the formula of Brkic (2011), first formula, written as one expression.

### `BRKIC_2011_2`

- **In plain words:** Tells you the friction factor for swirling flow in a rough pipe, with the formula of Brkic (2011), second formula. You need it when you want to compare this formula with others, or to repeat a published result.
- **Call:** `=FLUIDFRICTION.BRKIC_2011_2(re, ed)`
- **Inputs:** Each input is one cell or one typed value. A range of many cells is not an input here.

  | Name | Type | Unit | Meaning | Limits |
  |---|---|---|---|---|
  | `re` | number | none | the Reynolds number | It must be a finite number greater than 0. The author gave no range. |
  | `ed` | number | none | the relative roughness (roughness divided by diameter) | It must be a finite number of 0 or more. |
- **Result:** The Darcy friction factor, a number with no unit, greater than 0. In Excel it is a number in one cell. Its unit is no unit.
- **Errors:**
  - `#NUM!` with the hover text `invalid input <name>`: `re` or `ed` is not a finite number, `re` is 0 or less, or `ed` is less than 0. Correct the input that the text names.
  - `#NUM!` with the hover text `no value`: the formula gives no positive finite number. Change the inputs so that the result is a positive finite number.
  - Single precision: not available. Every Excel function uses double precision.
- **Example:** Type the formula in a cell. The cell shows the number after the arrow (12 digits).

  ```text
  =FLUIDFRICTION.BRKIC_2011_2(100000,0.0001) -> 0.0186197454107
  ```
- **Method:** It uses the formula of Brkic (2011), second formula, written as one expression.

### `FANG_2011`

- **In plain words:** Tells you the friction factor for swirling flow in a rough pipe, with the formula of Fang (2011). You need it when you want to compare this formula with others, or to repeat a published result.
- **Call:** `=FLUIDFRICTION.FANG_2011(re, ed)`
- **Inputs:** Each input is one cell or one typed value. A range of many cells is not an input here.

  | Name | Type | Unit | Meaning | Limits |
  |---|---|---|---|---|
  | `re` | number | none | the Reynolds number | It must be a finite number greater than 0. Best range: 3000 to 100 million; roughness 0 to 0.05. |
  | `ed` | number | none | the relative roughness (roughness divided by diameter) | It must be a finite number of 0 or more. |
- **Result:** The Darcy friction factor, a number with no unit, greater than 0. In Excel it is a number in one cell. Its unit is no unit.
- **Errors:**
  - `#NUM!` with the hover text `invalid input <name>`: `re` or `ed` is not a finite number, `re` is 0 or less, or `ed` is less than 0. Correct the input that the text names.
  - `#NUM!` with the hover text `no value`: the formula gives no positive finite number. Change the inputs so that the result is a positive finite number.
  - Single precision: not available. Every Excel function uses double precision.
- **Example:** Type the formula in a cell. The cell shows the number after the arrow (12 digits).

  ```text
  =FLUIDFRICTION.FANG_2011(100000,0.0001) -> 0.0184813906830
  ```
- **Method:** It uses the formula of Fang (2011), written as one expression.

### `FRICTION_FACTOR`

- **In plain words:** Tells you the friction factor when you do not care which formula is used. It uses the smooth-flow formula for slow flow and the Clamond solution for fast flow.
- **Call:** `=FLUIDFRICTION.FRICTION_FACTOR(re, ed)`
- **Inputs:** Each input is one cell or one typed value. A range of many cells is not an input here.

  | Name | Type | Unit | Meaning | Limits |
  |---|---|---|---|---|
  | `re` | number | none | the Reynolds number | It must be a finite number greater than 0. |
  | `ed` | number | none | the relative roughness (roughness divided by diameter) | It must be a finite number of 0 or more. |
- **Result:** The Darcy friction factor, a number with no unit, greater than 0. In Excel it is a number in one cell. Its unit is no unit.
- **Errors:**
  - `#NUM!` with the hover text `invalid input <name>`: `re` or `ed` is not a finite number, `re` is 0 or less, or `ed` is less than 0. Correct the input that the text names.
  - `#NUM!` with the hover text `no value`: the formula gives no positive finite number. Change the inputs so that the result is a positive finite number.
  - Single precision: not available. Every Excel function uses double precision.
- **Example:** Type the formula in a cell. The cell shows the number after the arrow (12 digits).

  ```text
  =FLUIDFRICTION.FRICTION_FACTOR(100000,0.0001) -> 0.0185138660775
  ```
- **Method:** It calls `friction_factor_with` with the method `Clamond`.

### `FRICTION_FACTOR_WITH`

- **In plain words:** Tells you the friction factor with the method that you pick. Use it when you want to compare methods or to repeat the work of a book.
- **Call:** `=FLUIDFRICTION.FRICTION_FACTOR_WITH(method, re, ed)`
- **Inputs:** Each input is one cell or one typed value. A range of many cells is not an input here.

  | Name | Type | Unit | Meaning | Limits |
  |---|---|---|---|---|
  | `method` | text | none | the name of the method | One name from the method list below, in any case |
  | `re` | number | none | the Reynolds number | It must be a finite number greater than 0. |
  | `ed` | number | none | the relative roughness (roughness divided by diameter) | It must be a finite number of 0 or more. The function checks both inputs, even when the method does not use `ed`. |

  Method names: laminar, colebrook, clamond, blasius, prandtl_von_karman_nikuradse, von_karman, moody, alshul_1952, wood_1966, churchill_1973, eck_1973, jain_1976, swamee_jain_1976, churchill_1977, chen_1979, round_1980, shacham_1980, barr_1981, zigrang_sylvester_1, zigrang_sylvester_2, haaland, serghides_1, serghides_2, tsal_1989, manadilli_1997, romeo_2002, sonnad_goudar_2006, rao_kumar_2007, buzzelli_2008, avci_karagoz_2009, papaevangelo_2010, brkic_2011_1, brkic_2011_2, fang_2011.
- **Result:** The Darcy friction factor, a number with no unit, greater than 0. Below the Reynolds number 2040 every method gives the laminar value. In Excel it is a number in one cell. Its unit is no unit.
- **Errors:**
  - `#NUM!` with the hover text `invalid input <name>`: `re` or `ed` is not a finite number, `re` is 0 or less, or `ed` is less than 0. Correct the input that the text names.
  - `#NUM!` with the hover text `no value`: the formula gives no positive finite number. Change the inputs so that the result is a positive finite number.
  - `#VALUE!` with the hover text `unknown_method`: the name is not in the method list. Use a name from the list above.
  - Single precision: not available. Every Excel function uses double precision.
- **Example:** Type the formula in a cell. The cell shows the number after the arrow (12 digits).

  ```text
  =FLUIDFRICTION.FRICTION_FACTOR_WITH("swamee_jain_1976",100000,0.0001) -> 0.0184524244319
  ```
- **Method:** It checks the inputs, uses the laminar formula below 2040, and calls the chosen function above it.

### `DARCY_WEISBACH`

- **In plain words:** Tells you how much pressure the fluid loses along a pipe, when you already know the friction factor and the speed.
- **Call:** `=FLUIDFRICTION.DARCY_WEISBACH(fd, l, d, rho, v)`
- **Inputs:** Each input is one cell or one typed value. A range of many cells is not an input here.

  | Name | Type | Unit | Meaning | Limits |
  |---|---|---|---|---|
  | `fd` | number | none | the Darcy friction factor | It must be finite and greater than 0. |
  | `l` | number | m | the pipe length in m | It must be finite and greater than 0. |
  | `d` | number | m | the inside diameter in m | It must be finite and greater than 0. |
  | `rho` | number | kg/m3 | the fluid density in kg/m3 | It must be finite and greater than 0. |
  | `v` | number | m/s | the mean speed in m/s | It must be finite and 0 or more. |
- **Result:** The pressure drop in Pa, greater than 0. In Excel it is a number in one cell. Its unit is Pa.
- **Errors:**
  - `#NUM!` with the hover text `invalid input <name>`: `fd`, `l`, `d` or `rho` is not finite or is 0 or less, or `v` is not finite or is less than 0. Correct the input that the text names.
  - `#NUM!` with the hover text `no value`: the result is not positive and finite, for example when `v` is 0. Change the inputs so that the result is a positive finite number.
  - Single precision: not available. Every Excel function uses double precision.
- **Example:** Type the formula in a cell. The cell shows the number after the arrow (12 digits).

  ```text
  =FLUIDFRICTION.DARCY_WEISBACH(0.02,100,0.1,1000,2) -> 40000.0000000
  ```
- **Method:** It multiplies the friction factor, the length divided by the diameter, and half of the density times the speed squared.

### `ONE_PHASE_DP`

- **In plain words:** Tells you how much pressure a single liquid or gas loses along a round pipe, when you know how much flows and what the fluid is.
- **Call:** `=FLUIDFRICTION.ONE_PHASE_DP(m, rho, mu, d, roughness, l)`
- **Inputs:** Each input is one cell or one typed value. A range of many cells is not an input here.

  | Name | Type | Unit | Meaning | Limits |
  |---|---|---|---|---|
  | `m` | number | kg/s | the mass flow in kg/s | It must be finite and greater than 0. |
  | `rho` | number | kg/m3 | the fluid density in kg/m3 | It must be finite and greater than 0. |
  | `mu` | number | Pa s | the dynamic viscosity in Pa s | It must be finite and greater than 0. |
  | `d` | number | m | the inside diameter in m | It must be finite and greater than 0. |
  | `roughness` | number | m | the wall roughness in m (not divided by the diameter) | It must be finite and 0 or more. Use 0 for a smooth pipe. |
  | `l` | number | m | the pipe length in m | It must be finite and greater than 0. |
- **Result:** The pressure drop in Pa, greater than 0. In Excel it is a number in one cell. Its unit is Pa.
- **Errors:**
  - `#NUM!` with the hover text `invalid input <name>`: An input is outside its range. Correct the input that the text names.
  - `#NUM!` with the hover text `no value`: a value that the function works out, such as the speed, is not finite, or when the result is not positive and finite. Change the inputs so that the result is a positive finite number.
  - Single precision: not available. Every Excel function uses double precision.
- **Example:** Type the formula in a cell. The cell shows the number after the arrow (12 digits).

  ```text
  =FLUIDFRICTION.ONE_PHASE_DP(10,1000,0.001,0.1,0.00001,100) -> 14359.4050240
  ```
- **Method:** It works out the speed and the Reynolds number, finds the friction factor with `friction_factor`, and then uses `darcy_weisbach`.

## Errors

A function that fails shows an Excel error value. The hover text gives a message.

| Excel shows | When | Message |
|---|---|---|
| `#NUM!` | an input is not valid or is outside its range | `invalid input <argument>` |
| `#NUM!` | the result has no value, for example `v` = 0 in `DARCY_WEISBACH` | `no value` |
| `#VALUE!` | the `method` name is not in the method list | `unknown_method` |

Each function section lists the causes and what to correct. In the XLL, `FRICTION_FACTOR_WITH` takes a method number from 0 to 33 and gives `#VALUE!` outside it.

## Measured inputs with a standard deviation

Existing formulas do not change: every function above keeps its name, arguments and result.
A measured input is a second, optional step.
The same name cannot take it, because a cell holds one number.
For each function that has a measured form, a function with `_U` at the end of its name exists.
It takes the inputs in the same order, then one standard deviation for each input in the same order.
The result is one row of three cells: value, std_dev and note.

| Plain formula | Measured formula |
|---|---|
| `=FLUIDFRICTION.COLEBROOK(A2,B2)` | `=FLUIDFRICTION.COLEBROOK_U(A2,B2,C2,D2)` |

Here `C2` is the standard deviation of `A2` and `D2` is the standard deviation of `B2`.
The formula fills three cells: the value, which has the same bits as the plain result, the standard deviation of the result, and a note.
An empty standard deviation cell counts as 0, which is an exact input.
When all standard deviations are 0, std_dev of the result is 0.
The inputs are independent.

The note cell is empty, or it holds the text `near_limit` and the name of the input that is within two standard deviations of its range.
The result is complete in that case.
An output that is unavailable has `#N/A` in the first two cells and the reason in the note cell.
A refused call (a standard deviation that is negative, infinite or not a number, or an input that the plain call refuses) shows `#NUM!` or `#VALUE!` in the first two cells, as for a plain call, and the reason in the note cell; the reason names `std_dev` for a bad standard deviation.

The measured functions are `FRICTION_FACTOR_U`, `FRICTION_FACTOR_WITH_U`, `DARCY_WEISBACH_U`, `ONE_PHASE_DP_U`, `LAMINAR_U`, `COLEBROOK_U`, `CLAMOND_U`, `BLASIUS_U`, `PRANDTL_VON_KARMAN_NIKURADSE_U`, `VON_KARMAN_U`, `MOODY_U`, `ALSHUL_1952_U`, `WOOD_1966_U`, `CHURCHILL_1973_U`, `ECK_1973_U`, `JAIN_1976_U`, `SWAMEE_JAIN_1976_U`, `CHURCHILL_1977_U`, `CHEN_1979_U`, `ROUND_1980_U`, `SHACHAM_1980_U`, `BARR_1981_U`, `ZIGRANG_SYLVESTER_1_U`, `ZIGRANG_SYLVESTER_2_U`, `HAALAND_U`, `SERGHIDES_1_U`, `SERGHIDES_2_U`, `TSAL_1989_U`, `MANADILLI_1997_U`, `ROMEO_2002_U`, `SONNAD_GOUDAR_2006_U`, `RAO_KUMAR_2007_U`, `BUZZELLI_2008_U`, `AVCI_KARAGOZ_2009_U`, `PAPAEVANGELO_2010_U`, `BRKIC_2011_1_U`, `BRKIC_2011_2_U`, `FANG_2011_U`, `RECTANGULAR_HYDRAULIC_DIAMETER_U` and `ANNULAR_HYDRAULIC_DIAMETER_U`.

`RECTANGULAR_LAMINAR_PRODUCT`, `ANNULAR_LAMINAR_PRODUCT` and `LAMINAR_TRANSITION_PIPE` are not in scope for a measured form and have no `_U` function.

## Number types

- Every argument is a number, except `method` of `FRICTION_FACTOR_WITH`. That one is text.
- Excel numbers are `double`. The result is a `double` too. There is no single-precision function.
- The functions take one value in each argument. Fill the formula down a column to work on many rows.
- The functions do not check the validity range of a correlation unless the section says so. The hover text of the argument gives the best range.
- `FRICTION_FACTOR` and `FRICTION_FACTOR_WITH` use the laminar formula below Re = 2040. Above it, `FRICTION_FACTOR` uses Clamond.

## Accuracy

The library was compared with two independent references on test inputs. The first reference is a calculation with 60 digits (the `mpmath` package). The second reference is the `fluids` package in double precision. The full results are in the [validation report](https://github.com/ricemath/ricemath-fluid-friction/blob/main/docs/validation-report.json).

- Double precision: 4,484 test inputs. The largest error against the 60-digit reference is 13.6 machine-epsilon units (one unit is the size of the smallest relative step of a `double`, about 2.2e-16). The largest relative difference from `fluids` is 1.09e-14.
- Single precision: the largest error against the 60-digit reference is 9.9 machine-epsilon units (one unit is about 1.2e-7). The largest relative difference from `fluids` is 1.19e-06.
- These values hold for the test inputs. They are not a bound for all inputs.
- The MATLAB and Octave functions and the Excel functions give the same bits as the Rust core. A test replays the core results through each binding and compares every bit.

## Release notes

Newest first. The full list is in [CHANGELOG.md](https://github.com/ricemath/ricemath-fluid-friction/blob/main/CHANGELOG.d/_frame.md).

- The Excel functions are built from a checkout as described above.
- 0.1.1 (2026-12-08): the Rust core, that the add-ins call, is on crates.io as `ricemath-fluid-friction` 0.1.1.
- 0.1.0 (2026-12-08): first release of the Rust core, with all 38 functions.

## Help

To report a fault or ask a question, use the [issues page](https://github.com/ricemath/ricemath-fluid-friction/issues).

### `RECTANGULAR_LAMINAR_PRODUCT`

- **In plain words:** Gives the laminar friction factor times the Reynolds number for a rectangular duct.
- **Call:** `=FLUIDFRICTION.RECTANGULAR_LAMINAR_PRODUCT(aspect_ratio)`
- **Inputs:** Each input is one cell or one typed value. A range of many cells is not an input here.

  | Name | Type | Unit | Meaning | Limits |
  |---|---|---|---|---|
  | `aspect_ratio` | number | 1 | the short side divided by the long side | It must be finite and 0 to 1. |
- **Result:** A number without unit. The Reynolds number uses the hydraulic diameter.
- **Errors:**
  - `#NUM!` with the hover text `invalid input aspect_ratio`: An input is outside its range. Correct the input that the text names.
  - Single precision: not available. Every Excel function uses double precision.
- **Example:** Type the formula in a cell. The cell shows the number after the arrow.

  ```text
  =FLUIDFRICTION.RECTANGULAR_LAMINAR_PRODUCT(0.5) -> 62.1922246
  ```

### `ANNULAR_LAMINAR_PRODUCT`

- **In plain words:** Gives the laminar friction factor times the Reynolds number for a ring-shaped gap between two round pipes.
- **Call:** `=FLUIDFRICTION.ANNULAR_LAMINAR_PRODUCT(radius_ratio)`
- **Inputs:** Each input is one cell or one typed value. A range of many cells is not an input here.

  | Name | Type | Unit | Meaning | Limits |
  |---|---|---|---|---|
  | `radius_ratio` | number | 1 | the inner radius divided by the outer radius | It must be finite and 0 or more and less than 1. |
- **Result:** A number without unit. The Reynolds number uses the hydraulic diameter.
- **Errors:**
  - `#NUM!` with the hover text `invalid input radius_ratio`: An input is outside its range. Correct the input that the text names.
  - Single precision: not available. Every Excel function uses double precision.
- **Example:** Type the formula in a cell. The cell shows the number after the arrow.

  ```text
  =FLUIDFRICTION.ANNULAR_LAMINAR_PRODUCT(0.5) -> 95.2501606
  ```

### `RECTANGULAR_HYDRAULIC_DIAMETER`

- **In plain words:** Gives the hydraulic diameter of a rectangular duct.
- **Call:** `=FLUIDFRICTION.RECTANGULAR_HYDRAULIC_DIAMETER(width, height)`
- **Inputs:** Each input is one cell or one typed value. A range of many cells is not an input here.

  | Name | Type | Unit | Meaning | Limits |
  |---|---|---|---|---|
  | `width` | number | m | the width of the duct | It must be finite and greater than 0. |
  | `height` | number | m | the height of the duct | It must be finite and greater than 0. |
- **Result:** The diameter in m (same unit as the inputs).
- **Errors:**
  - `#NUM!` with the hover text `invalid input <name>`: An input is outside its range. Correct the input that the text names.
  - Single precision: not available. Every Excel function uses double precision.
- **Example:** Type the formula in a cell. The cell shows the number after the arrow.

  ```text
  =FLUIDFRICTION.RECTANGULAR_HYDRAULIC_DIAMETER(0.2,0.1) -> 0.1333333
  ```

### `ANNULAR_HYDRAULIC_DIAMETER`

- **In plain words:** Gives the hydraulic diameter of a ring-shaped gap between two round pipes.
- **Call:** `=FLUIDFRICTION.ANNULAR_HYDRAULIC_DIAMETER(inner_radius, outer_radius)`
- **Inputs:** Each input is one cell or one typed value. A range of many cells is not an input here.

  | Name | Type | Unit | Meaning | Limits |
  |---|---|---|---|---|
  | `inner_radius` | number | m | the inner radius | It must be finite and 0 or more and less than outer_radius. |
  | `outer_radius` | number | m | the outer radius | It must be finite and greater than inner_radius. |
- **Result:** The diameter in m (same unit as the inputs).
- **Errors:**
  - `#NUM!` with the hover text `invalid input <name>`: An input is outside its range. Correct the input that the text names.
  - Single precision: not available. Every Excel function uses double precision.
- **Example:** Type the formula in a cell. The cell shows the number after the arrow.

  ```text
  =FLUIDFRICTION.ANNULAR_HYDRAULIC_DIAMETER(0.02,0.05) -> 0.0600000
  ```

### `LAMINAR_TRANSITION_PIPE`

- **In plain words:** Gives the Reynolds number where the library changes from the laminar to the turbulent formula in a round pipe.
- **Call:** `=FLUIDFRICTION.LAMINAR_TRANSITION_PIPE()`
- **Inputs:** none.
- **Result:** The number 2040. It has no unit.
- **Errors:**
  - `#NUM!` with the hover text `none`: none: this function has no input.
  - Single precision: not available. Every Excel function uses double precision.
- **Example:** Type the formula in a cell. The cell shows the number after the arrow.

  ```text
  =FLUIDFRICTION.LAMINAR_TRANSITION_PIPE() -> 2040
  ```

## Technical notes

> **Scope.** The scope statement of release 0.1 lists other languages and the Python package as later work, outside the 0.1 core crate. This binding is an extra layer over the core contract and is not part of the 0.1 scope statement; that statement is unchanged. Inputs are dimensionless (`re`, `ed = roughness / diameter`). For `f32` each item rounds separately: expect a relative error of a few `f32::EPSILON`, and large `re` or `ed` can overflow or underflow, which the core reports as an error.

`excel/` holds Office.js custom functions in TypeScript over the WebAssembly module of `wasm/`. The add-in has no formula of its own: every function calls the module and returns the bits of the Rust result.

### Status

Office.js parts 1 to 4 are done: the functions, the replay against the test results, `functions.json`, the manifest, the runtime page, the build and this document. The XLL is described in [the XLL page](https://github.com/ricemath/ricemath-fluid-friction/blob/main/docs/excel-xll.md). Nothing is published.

### How it works

The shared runtime page loads the wasm module once, then associates the functions with their ids.
`excel/generated/functions.json` is generated from the JSDoc of `excel/src/functions.ts` by `excel/tools/gen-functions-json.mjs`.
The official generator is an npm package that the offline gate cannot install.
The results are the Rust bits, as the replay test shows: it compares every function with the fixture results bit for bit.

### Lint and tests

The gate runs these Excel steps:

- `tsc --strict --noEmit` (the options are in `excel/tsconfig.json`);
- eslint with `typescript-eslint` `strictTypeChecked`;
- `prettier --check`;
- the check that `excel/generated/functions.json` matches the JSDoc;
- the offline manifest check;
- the Node tests, `excel/tests/*.test.ts`.

The host tool set is in one npm prefix:

```sh
npm install --prefix ~/.local/share/ricemath-js-tools typescript eslint typescript-eslint prettier @types/node
```

Use the versions with which the row was tested; the gate prints the tool versions it finds.
A lint exception is written as `// eslint-disable-next-line <rule> -- <reason>`.

The test `excel/tests/docs.test.ts` also reads every example line of the function sections above. It calls the same function through the binding code and compares the printed value with the page.

Not in this language: alshul_1952_propagate, alshul_1952_u, avci_karagoz_2009_propagate, avci_karagoz_2009_u, blasius_propagate, blasius_u, brkic_2011_1_propagate, brkic_2011_1_u, brkic_2011_2_propagate, brkic_2011_2_u, chen_1979_propagate, chen_1979_u, churchill_1973_propagate, churchill_1973_u, churchill_1977_propagate, churchill_1977_u, clamond_propagate, clamond_u, colebrook_propagate, colebrook_u, darcy_weisbach_propagate, darcy_weisbach_u, eck_1973_propagate, eck_1973_u, fang_2011_propagate, fang_2011_u, friction_factor_propagate, friction_factor_u, friction_factor_with_propagate, friction_factor_with_u, jain_1976_propagate, jain_1976_u, laminar_propagate, laminar_u, moody_propagate, moody_u, one_phase_dp_propagate, one_phase_dp_u, papaevangelo_2010_propagate, papaevangelo_2010_u, prandtl_von_karman_nikuradse_propagate, prandtl_von_karman_nikuradse_u, swamee_jain_1976_propagate, swamee_jain_1976_u, von_karman_propagate, von_karman_u, wood_1966_propagate, wood_1966_u

---
**[justanyone.com](https://justanyone.com)** is the home page of Kevin J. Rice, who makes this library.

Copyright (c) 2026 Kevin J. Rice. Licensed under the [MIT licence](https://github.com/ricemath/ricemath-fluid-friction/blob/main/LICENSE-MIT) or the [Apache Licence 2.0](https://github.com/ricemath/ricemath-fluid-friction/blob/main/LICENSE-APACHE), at your option.

<!-- user-page -->

## Method metadata

`METHOD_COUNT` takes no arguments and returns the number of friction methods.
`METHOD_NAME` takes a zero-based integer index and returns the method name as text.
For example, `=FLUIDFRICTION.METHOD_NAME(0)` returns `laminar`.
An index outside the method list, a fraction or a nonfinite value gives `#VALUE!`.
