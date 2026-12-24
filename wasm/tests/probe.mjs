import { readFileSync } from "node:fs";
import { load } from "../js/fluid-friction.js";
const ff = await load(readFileSync("target/wasm/ricemath_fluid_friction_wasm.wasm"));
for (const sd of [0.001, 1, 50]) {
  try { console.log(sd, JSON.stringify(ff.f64.friction_factor({ value: 2040, stdDev: sd }, 1e-4))); } catch (e) { console.log(sd, e.message, e.code); }
}
