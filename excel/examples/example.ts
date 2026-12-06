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
