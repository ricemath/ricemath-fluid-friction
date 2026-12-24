import assert from "node:assert/strict";
import { readFileSync } from "node:fs";
import { test } from "node:test";
import { load } from "../../wasm/js/fluid-friction.js";
import { setEngine } from "../src/engine.ts";
import * as fns from "../src/functions.ts";

const wasm =
  process.env.RICEMATH_FF_WASM ??
  new URL("../../target/wasm/ricemath_fluid_friction_wasm.wasm", import.meta.url);
setEngine(await load(readFileSync(wasm)));

type Plain = (...args: number[]) => number;
type Row = [[number, number, string]];
type Uncertain = (...args: (number | null)[]) => Row;
const table = fns as unknown as Record<string, Plain | Uncertain>;
const camel = (name: string): string =>
  name.replace(/_(\w)/g, (_m, c: string): string => c.toUpperCase());
const close = (a: number, b: number): boolean => Math.abs(a - b) <= 1e-9 * Math.abs(b) + 1e-30;
const sdOf = (x: number): number => (x === 0 ? 0 : x * 1e-6);

interface Reference {
  name: string;
  x: number[];
  value: number;
  grad: number[];
}
const reference: Reference[] = [];
for (const line of readFileSync(
  new URL("../../tests/data/uncertain_reference.tsv", import.meta.url),
  "utf8",
).split("\n")) {
  if (line.startsWith("#") || line.startsWith("function") || line === "") continue;
  const f = line.split("\t");
  const num = (s: string | undefined): number => Number(s);
  const [name = ""] = f;
  // The laminar products have no measured form; von Karman takes only ed.
  if (name.endsWith("_laminar_product") || !(`${camel(name)}U` in table)) continue;
  const one = f[2] === "-" || f[1] === "-";
  const x = one ? [num(f[1] === "-" ? f[2] : f[1])] : [num(f[1]), num(f[2])];
  const grad = one ? [num(f[1] === "-" ? f[5] : f[4])] : [num(f[4]), num(f[5])];
  reference.push({ name, x, value: num(f[3]), grad });
}

await test("Given the reference table, when the _U functions run, then value and std_dev agree", (): void => {
  assert.ok(reference.length >= 40, `only ${String(reference.length)} rows`);
  for (const r of reference) {
    const plain = table[camel(r.name)] as Plain;
    const fn = table[`${camel(r.name)}U`] as Uncertain;
    const sds = r.x.map(sdOf);
    const [[value, stdDev, note]] = fn(...r.x, ...sds);
    const label = `${r.name} ${r.x.join(" ")}`;
    assert.ok(close(value, r.value), `${label}: value ${String(value)} vs ${String(r.value)}`);
    assert.equal(value, plain(...r.x), `${label}: bits of the plain result`);
    const want = Math.sqrt(r.grad.reduce((sum, g, i) => sum + (g * (sds[i] ?? 0)) ** 2, 0));
    assert.ok(close(stdDev, want), `${label}: std_dev ${String(stdDev)} vs ${String(want)}`);
    assert.match(note, /^(|near_limit.*)$/, label);
  }
});

await test("Given empty or zero deviations, when run, then std_dev is 0 and the value is plain", (): void => {
  const [[v1, s1, n1] = []] = fns.colebrookU(1e5, 1e-4, null, null);
  const [[v2, s2] = []] = fns.colebrookU(1e5, 1e-4, 0, 0);
  assert.equal(v1, fns.colebrook(1e5, 1e-4));
  assert.equal(v2, v1);
  assert.equal(s1, 0);
  assert.equal(s2, 0);
  assert.equal(n1, "");
});

await test("Given a bad deviation, when run, then the error names std_dev", (): void => {
  for (const bad of [-1, Number.NaN, Number.POSITIVE_INFINITY]) {
    assert.throws(() => fns.colebrookU(1e5, 1e-4, bad, 0), {
      code: "#VALUE!",
      message: /std_dev/,
    });
  }
});

await test("Given a bad nominal value, when run, then the error is the plain one", (): void => {
  assert.throws(() => fns.colebrookU(-1, 1e-4, 0, 0), {
    code: "#NUM!",
    message: "invalid input re",
  });
});

await test("Given a range limit within two deviations, when run, then the note names the input", (): void => {
  const [[value, , note] = []] = fns.laminarU(1, 1);
  assert.equal(value, fns.laminar(1));
  assert.match(String(note), /^near_limit re$/);
});

await test("Given a method name, when run, then the row matches the plain function", (): void => {
  const [[value, stdDev] = []] = fns.frictionFactorWithU("Haaland", 1e5, 1e-4, 1, 0);
  assert.equal(value, fns.frictionFactorWith("haaland", 1e5, 1e-4));
  assert.ok(Number(stdDev) > 0);
  assert.throws(() => fns.frictionFactorWithU("bad", 1e5, 1e-4, 0, 0), { code: "#VALUE!" });
});
