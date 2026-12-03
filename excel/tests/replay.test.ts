import assert from "node:assert/strict";
import { readFileSync } from "node:fs";
import { test } from "node:test";
import { load, METHODS } from "../../wasm/js/fluid-friction.js";
import { setEngine } from "../src/engine.ts";
import * as fns from "../src/functions.ts";
import { readFixture, readResults, toBits } from "./lib/fixtures.ts";

const wasm = process.env.RICEMATH_FF_WASM;
const results = process.env.RICEMATH_FF_RESULTS;
assert.ok(wasm, "RICEMATH_FF_WASM must name the built wasm module");
assert.ok(results, "RICEMATH_FF_RESULTS must name the fixture results file");
setEngine(await load(readFileSync(wasm)));

type Fn = (...args: number[]) => number;
const table = fns as unknown as Record<string, Fn>;
const camel = (name: string): string =>
  name.replace(/_(\w)/g, (_m, c: string): string => c.toUpperCase());
const eps = 2 ** -52;

function run(name: string, args: number[]): number {
  const fn = table[camel(name)];
  assert.ok(fn, `no custom function for ${name}`);
  // von_karman takes only ed; the other one-argument methods take only re.
  if (name === "von_karman") return fn(args[1] ?? 0);
  return fn.length === 1 ? fn(args[0] ?? 0) : fn(...args);
}
function report(label: string, count: number, diffs: string[]): void {
  console.log(`${label}: ${count} lines, ${diffs.length} differences`);
  assert.deepEqual(diffs.slice(0, 10), [], `${label}: first differences`);
}

await test("every method has a custom function", (): void => {
  const text = readFileSync(new URL("../src/functions.ts", import.meta.url), "utf8");
  const ids = [...text.matchAll(/@customfunction (\w+)/g)].map((m) => m[1] as string);
  const want = [
    ...METHODS.map((m) => m.toUpperCase()),
    "FRICTION_FACTOR",
    "FRICTION_FACTOR_WITH",
    "DARCY_WEISBACH",
    "ONE_PHASE_DP",
  ];
  const missing = want.filter((id) => !ids.includes(id));
  assert.deepEqual(missing, [], `methods without a custom function: ${missing.join(" ")}`);
  assert.deepEqual([...ids].sort(), [...want].sort());
  assert.equal(Object.keys(fns).length, ids.length, "one tag per exported function");
});

await test("equal bits", (): void => {
  const lines = readResults(results);
  const diffs: string[] = [];
  for (const l of lines) {
    const label = `line ${l.no} ${l.name}`;
    try {
      const [a = 0, b = 0] = l.args;
      const y = l.kind === "W" ? fns.frictionFactorWith(l.name, a, b) : run(l.name, l.args);
      if (l.status !== 0) diffs.push(`${label}: status ${l.status}, got ${y}`);
      else if (toBits(y) !== l.bits) diffs.push(`${label}: bits ${toBits(y)} != ${l.bits}`);
    } catch (error) {
      const code = (error as { code?: string }).code;
      const kind = l.status & 255;
      const want = kind === 1 || kind === 2 ? "#NUM!" : "#VALUE!";
      if (l.status === 0 || code !== want) diffs.push(`${label}: ${String(error)}`);
    }
  }
  assert.ok(lines.length > 0, "no f64 lines");
  report("equal bits", lines.length, diffs);
});

await test("routes", (): void => {
  const diffs: string[] = [];
  const friction = readFixture(new URL("../../tests/fixtures/friction.tsv", import.meta.url));
  for (const { no, f } of friction) {
    const [name = "", re = "", ed = "", , o = "", , , k = ""] = f;
    const label = `line ${no} ${name}`;
    try {
      const y = run(name === "friction_factor" ? "friction_factor" : name, [Number(re), Number(ed)]);
      if (o === "-") diffs.push(`${label}: expected error, got ${y}`);
      else if (!(Math.abs(y - Number(o)) <= Number(k) * eps * Math.abs(Number(o))))
        diffs.push(`${label}: ${y} vs ${o}`);
    } catch (error) {
      if (o !== "-") diffs.push(`${label}: ${String(error)}`);
    }
  }
  assert.equal(friction.length, 4472);
  report("friction.tsv", friction.length, diffs);
  const pressure = readFixture(new URL("../../tests/fixtures/pressure.tsv", import.meta.url));
  const pdiffs: string[] = [];
  for (const { no, f } of pressure) {
    const n = f.map(Number);
    const y = fns.onePhaseDp(n[0] ?? 0, n[1] ?? 0, n[2] ?? 0, n[3] ?? 0, n[4] ?? 0, n[5] ?? 0);
    const dp = n[9] ?? 0;
    if (!(Math.abs(y - dp) <= (n[12] ?? 0) * eps * Math.abs(dp)))
      pdiffs.push(`line ${no} one_phase_dp: ${y} vs ${dp}`);
  }
  assert.equal(pressure.length, 129);
  report("pressure.tsv", pressure.length, pdiffs);
});
