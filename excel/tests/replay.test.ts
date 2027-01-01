import assert from "node:assert/strict";
import { readFileSync } from "node:fs";
import { test } from "node:test";
import { load, METHODS } from "../../wasm/js/fluid-friction.js";
import { ExcelFunctionError, setEngine } from "../src/engine.ts";
import * as fns from "../src/functions.ts";
import { readFixture, readResults, toBits } from "./lib/fixtures.ts";
import type { Line } from "./lib/fixtures.ts";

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
const str = (value: number): string => value.toString();

function run(name: string, args: number[]): number {
  const fn = table[camel(name)];
  assert.ok(fn, `no custom function for ${name}`);
  // von_karman takes only ed; the other one-argument methods take only re.
  if (name === "von_karman") return fn(args.at(-1) ?? 0);
  return fn.length === 1 ? fn(args[0] ?? 0) : fn(...args);
}
function report(label: string, count: number, diffs: string[]): void {
  console.log(`${label}: ${str(count)} lines, ${str(diffs.length)} differences`);
  assert.deepEqual(diffs.slice(0, 10), [], `${label}: first differences`);
}
function inputNames(l: Line): string[] {
  if (l.kind === "P") return ["m", "rho", "mu", "d", "roughness", "l"];
  if (l.kind === "Q") return ["fd", "l", "d", "rho", "v"];
  return l.name === "von_karman" && l.kind === "F" ? ["ed"] : ["re", "ed"];
}
function check(l: Line): string | undefined {
  const label = `line ${str(l.no)} ${l.name}`;
  try {
    const [a = 0, b = 0] = l.args;
    const y = l.kind === "W" ? fns.frictionFactorWith(l.name, a, b) : run(l.name, l.args);
    if (l.status !== 0) return `${label}: status ${str(l.status)}, got ${str(y)}`;
    return toBits(y) === l.bits ? undefined : `${label}: bits ${toBits(y)} != ${l.bits}`;
  } catch (error) {
    const kind = l.status & 255;
    const want = kind === 1 || kind === 2 ? "#NUM!" : "#VALUE!";
    const names = inputNames(l);
    const message =
      kind === 1
        ? `invalid input ${names[(l.status >> 8) - 1] ?? "unknown"}`
        : kind === 2
          ? "no value"
          : "unknown_method";
    return l.status !== 0 &&
      error instanceof ExcelFunctionError &&
      error.code === want &&
      error.message === message
      ? undefined
      : `${label}: ${String(error)}`;
  }
}

await test("every method has a custom function", (): void => {
  const text = readFileSync(new URL("../src/functions.ts", import.meta.url), "utf8");
  const ids = [...text.matchAll(/@customfunction (\w+)/g)].map((m) => m[1]);
  const want = [
    ...METHODS.map((m) => m.toUpperCase()),
    "FRICTION_FACTOR",
    "FRICTION_FACTOR_WITH",
    "DARCY_WEISBACH",
    "ONE_PHASE_DP",
    "RECTANGULAR_LAMINAR_PRODUCT",
    "ANNULAR_LAMINAR_PRODUCT",
    "RECTANGULAR_HYDRAULIC_DIAMETER",
    "ANNULAR_HYDRAULIC_DIAMETER",
    "LAMINAR_TRANSITION_PIPE",
  ];
  // Every function that has a measured form gets a _U twin (not the laminar products, not the transition).
  const plain = [...want];
  for (const id of plain) {
    if (!/LAMINAR_PRODUCT|TRANSITION/.test(id)) want.push(`${id}_U`);
  }
  want.push("METHOD_COUNT", "METHOD_NAME");
  const missing = want.filter((id) => !ids.includes(id));
  assert.deepEqual(missing, [], `methods without a custom function: ${missing.join(" ")}`);
  assert.deepEqual([...ids].sort(), [...want].sort());
  assert.equal(Object.keys(fns).length, ids.length, "one tag per exported function");
});

await test("equal bits", (): void => {
  const lines = readResults(results);
  assert.ok(lines.length > 0, "no f64 lines");
  for (const l of lines.filter((l) => l.kind === "F")) {
    assert.equal(l.args.length, table[camel(l.name)]?.length, `line ${str(l.no)} ${l.name}: arity`);
  }
  const found = lines.map(check);
  report(
    "equal bits",
    lines.length,
    found.filter((d) => d !== undefined),
  );
});

await test("routes: friction.tsv through route O", (): void => {
  const diffs: string[] = [];
  const rows = readFixture(new URL("../../tests/fixtures/friction.tsv", import.meta.url));
  for (const { no, f } of rows) {
    const [name = "", re = "", ed = ""] = f;
    const [o = "", k = ""] = [f[4], f[7]];
    const label = `line ${str(no)} ${name}`;
    try {
      const y = run(name, [Number(re), Number(ed)]);
      const bound = Number(k) * eps * Math.abs(Number(o));
      if (o === "-") diffs.push(`${label}: expected error, got ${str(y)}`);
      else if (!(Math.abs(y - Number(o)) <= bound)) diffs.push(`${label}: ${str(y)} vs ${o}`);
    } catch (error) {
      if (o !== "-") diffs.push(`${label}: ${String(error)}`);
    }
  }
  assert.equal(rows.length, 4472);
  report("friction.tsv", rows.length, diffs);
});

await test("routes: pressure.tsv through route O", (): void => {
  const diffs: string[] = [];
  const rows = readFixture(new URL("../../tests/fixtures/pressure.tsv", import.meta.url));
  for (const { no, f } of rows) {
    const n = f.map(Number);
    const [m = 0, rho = 0, mu = 0, d = 0, rough = 0, l = 0] = n;
    const [dp = 0, k = 0] = [n[9], n[12]];
    const y = fns.onePhaseDp(m, rho, mu, d, rough, l);
    if (!(Math.abs(y - dp) <= k * eps * Math.abs(dp)))
      diffs.push(`line ${str(no)} one_phase_dp: ${str(y)} vs ${str(dp)}`);
  }
  assert.equal(rows.length, 129);
  report("pressure.tsv", rows.length, diffs);
});

await test("laminar duct functions match tests/data/duct_laminar.tsv at the Rust tolerance", (): void => {
  const text = readFileSync(new URL("../../tests/data/duct_laminar.tsv", import.meta.url), "utf8");
  const rule = text.split("\n").find((l) => l.startsWith("# O: "));
  assert.ok(rule, "no tolerance rule");
  const tolerance = Number.parseFloat(rule.slice(5)) * Number.EPSILON;
  let count = 0;
  const diffs: string[] = [];
  for (const line of text.split("\n")) {
    if (line === "" || line.startsWith("#") || line.startsWith("function")) continue;
    const [name = "", a = "", b = "", o = ""] = line.split("\t");
    const args = name.endsWith("_product") ? [Number(a)] : [Number(a), Number(b)];
    const y = run(name, args);
    const want = Number(o);
    if (!(Math.abs(y - want) <= tolerance * want))
      diffs.push(`${name}(${a}, ${b}): ${str(y)} != ${o}`);
    count++;
  }
  assert.ok(count > 50, "reference table must hold all four functions");
  report("duct_laminar.tsv", count, diffs);
});

await test("laminar duct functions reject one invalid input with the Excel error", (): void => {
  assert.throws(() => fns.rectangularLaminarProduct(-1), {
    code: "#NUM!",
    message: "invalid input aspect_ratio",
  });
  assert.throws(() => fns.annularLaminarProduct(Number.NaN), {
    code: "#NUM!",
    message: "invalid input radius_ratio",
  });
  assert.throws(() => fns.rectangularHydraulicDiameter(1, -1), {
    code: "#NUM!",
    message: "invalid input height",
  });
  assert.throws(() => fns.annularHydraulicDiameter(0.5, Infinity), {
    code: "#NUM!",
    message: "invalid input outer_radius",
  });
  assert.equal(fns.laminarTransitionPipe(), 2040);
});
