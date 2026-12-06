# Excel add-in (Office.js custom functions)

> **Scope.** PLAN.md (scope of release 0.1) lists other languages and the Python package as later work, outside the 0.1 core crate. This binding is an extra layer over the core contract and is not part of the 0.1 scope statement; PLAN.md is unchanged. Inputs are dimensionless (`re`, `ed = roughness / diameter`). For `f32` each item rounds separately: expect a relative error of a few `f32::EPSILON`, and large `re` or `ed` can overflow or underflow, which the core reports as an error.

`excel/` holds Office.js custom functions in TypeScript over the WebAssembly module of `wasm/`.
The add-in has no formula of its own: every function calls the module and returns the bits of the Rust result.

## Status

Office.js parts 1 to 4 are done: the functions, the replay against the fixtures, `functions.json`, the manifest, the runtime page, the build and this document.
The XLL chain follows.
Nothing is published.

## Functions

The namespace is `FLUIDFRICTION`, so a cell holds `=FLUIDFRICTION.COLEBROOK(A2,B2)`.
There are 38 functions. All of them use double precision only; there is no single-precision function.
Every argument is a number, except `method`, which is text.
The Rust function is in the crate root of `ricemath-fluid-friction`; its name is the Excel name in lower case.

The general rule for `re` and `ed` is: finite, `re` positive, `ed` nonnegative.
A correlation with a stated range also checks that range; the hover text of the argument gives it.

| Excel name | Arguments (unit, range) | Rust function |
|---|---|---|
| `FRICTION_FACTOR` | `re` (-), `ed` (-); laminar below Re = 2040, else Clamond | `friction_factor` |
| `FRICTION_FACTOR_WITH` | `method` (text, a name from the method list, any case), `re`, `ed` | `friction_factor_with` |
| `DARCY_WEISBACH` | `fd` (-), `l` (m), `d` (m), `rho` (kg/m³), `v` (m/s, nonnegative); result in Pa | `darcy_weisbach` |
| `ONE_PHASE_DP` | `m` (kg/s), `rho` (kg/m³), `mu` (Pa s), `d` (m), `roughness` (m, nonnegative), `l` (m); result in Pa | `one_phase_dp` |
| `LAMINAR` | `re` (-) | `laminar` |
| `COLEBROOK` | `re` (-), `ed` (-, below 3.7) | `colebrook` |
| `CLAMOND` | `re`, `ed` | `clamond` |
| `BLASIUS` | `re` | `blasius` |
| `PRANDTL_VON_KARMAN_NIKURADSE` | `re` | `prandtl_von_karman_nikuradse` |
| `VON_KARMAN` | `ed` only | `von_karman` |
| `MOODY` | `re` 4000 to 1e8, `ed` 0 to below 0.01 | `moody` |
| `ALSHUL_1952` | `re`, `ed` | `alshul_1952` |
| `WOOD_1966` | `re` 4000 to 5e7, `ed` 1e-5 to 0.04 | `wood_1966` |
| `CHURCHILL_1973` | `re`, `ed` | `churchill_1973` |
| `ECK_1973` | `re`, `ed` | `eck_1973` |
| `JAIN_1976` | `re` 5e3 to 1e7, `ed` 4e-5 to 5e-2 | `jain_1976` |
| `SWAMEE_JAIN_1976` | `re` 5e3 to 1e8, `ed` 1e-6 to 5e-2 | `swamee_jain_1976` |
| `CHURCHILL_1977` | `re`, `ed` | `churchill_1977` |
| `CHEN_1979` | `re` 4e3 to 4e8, `ed` 1e-7 to 5e-2 | `chen_1979` |
| `ROUND_1980` | `re` 4e3 to 4e8, `ed` 0 to 5e-2 | `round_1980` |
| `SHACHAM_1980` | `re` 4e3 to 4e8, `ed` | `shacham_1980` |
| `BARR_1981` | `re`, `ed` | `barr_1981` |
| `ZIGRANG_SYLVESTER_1` | `re` 4e3 to 1e8, `ed` 4e-5 to 5e-2 | `zigrang_sylvester_1` |
| `ZIGRANG_SYLVESTER_2` | `re` 4e3 to 1e8, `ed` 4e-5 to 5e-2 | `zigrang_sylvester_2` |
| `HAALAND` | `re` 4e3 to 1e8, `ed` 1e-6 to 5e-2 | `haaland` |
| `SERGHIDES_1` | `re`, `ed` | `serghides_1` |
| `SERGHIDES_2` | `re`, `ed` | `serghides_2` |
| `TSAL_1989` | `re` 4e3 to 1e8, `ed` 0 to 5e-2 | `tsal_1989` |
| `MANADILLI_1997` | `re` 5.245e3 to 1e8, `ed` 0 to 5e-2 | `manadilli_1997` |
| `ROMEO_2002` | `re` 3e3 to 1.5e8, `ed` 0 to 5e-2 | `romeo_2002` |
| `SONNAD_GOUDAR_2006` | `re` 4e3 to 1e8, `ed` 1e-6 to 5e-2 | `sonnad_goudar_2006` |
| `RAO_KUMAR_2007` | `re`, `ed` | `rao_kumar_2007` |
| `BUZZELLI_2008` | `re`, `ed` | `buzzelli_2008` |
| `AVCI_KARAGOZ_2009` | `re`, `ed` | `avci_karagoz_2009` |
| `PAPAEVANGELO_2010` | `re` 1e4 to 1e7, `ed` 1e-5 to 1e-3 | `papaevangelo_2010` |
| `BRKIC_2011_1` | `re`, `ed` | `brkic_2011_1` |
| `BRKIC_2011_2` | `re`, `ed` | `brkic_2011_2` |
| `FANG_2011` | `re` 3e3 to 1e8, `ed` 0 to 5e-2 | `fang_2011` |

A row that names only `re` and `ed` has no stated range: any finite `re` above zero and any finite `ed` of zero or more is accepted.
`ed` is the relative roughness e/D (-).

## Errors

A function that fails shows an Excel error value and a message on hover.

| Excel shows | When | Message |
|---|---|---|
| `#NUM!` | an input is not valid or outside its range | `invalid input <argument>` |
| `#NUM!` | the result has no value (for example `v` = 0 in `DARCY_WEISBACH`) | `no value` |
| `#VALUE!` | the `method` name is not in the method list | `unknown_method` |

## How it works

The shared runtime page loads the wasm module once, then associates the functions with their ids.
`excel/generated/functions.json` is generated from the JSDoc of `excel/src/functions.ts` by `excel/tools/gen-functions-json.mjs`.
The official generator is an npm package that the offline gate cannot install.
The results are the Rust bits, as the replay test shows: it compares every function with the fixture results bit for bit.

## Build and sideload

These are owner steps. The gate does not run them.

1. Build the wasm module (see `docs/wasm.md`) and then the add-in:

   ```sh
   node excel/tools/build-addin.mjs target/excel/dist
   ```

2. Serve `target/excel/dist` over HTTPS on `localhost:3000` with a trusted development certificate.
3. In Excel, upload `manifest.xml`: Insert, Add-ins, Upload My Add-in.
   Or put it in a trusted catalog folder.
4. The URLs in the manifest are placeholders. Change them for a real host.
5. `office-addin-manifest validate` is an online check. The owner may run it.

## Lint and tests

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

## Example

`excel/examples/example.ts` loads the module from the path in its first argument and prints what an Excel user sees.
The test `excel/tests/docs.test.ts` runs it and keeps the output equal to the block below.
Run it with:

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
