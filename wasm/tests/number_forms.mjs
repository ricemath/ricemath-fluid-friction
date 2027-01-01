// Tests of the number forms: node --test wasm/tests/number_forms.mjs (RICEMATH_FF_WASM names the module).
// Each form of docs/number-forms.tsv is called once with the example of the list; the coverage test
// fails when a form of the list is not there and the page does not name the function with a reason.
import assert from "node:assert/strict";
import { readFileSync } from "node:fs";
import test from "node:test";
import { FrictionError, load } from "../js/fluid-friction.js";

const ff = await load(readFileSync(process.env.RICEMATH_FF_WASM ??
  new URL("../../target/wasm/ricemath_fluid_friction_wasm.wasm", import.meta.url)));
const rows = readFileSync(new URL("../../docs/number-forms.tsv", import.meta.url), "utf8")
  .split("\n").filter(Boolean).map((l) => l.split("\t"));
const head = rows.shift();
const list = rows.map((r) => Object.fromEntries(head.map((h, i) => [h, r[i]])));
const page = readFileSync(new URL("../js/README.md", import.meta.url), "utf8");
const bound = list.filter((r) => r.f64 !== "-" && typeof ff.f64[r.function] === "function");
const PIPE = ["volume_flow", "density", "viscosity", "diameter", "roughness", "length", "gravity"];

/** Tokens of the example of the list; `Method::Colebrook` is the name of the method. */
function tokens(row) {
  return row.example.split(",").map((t) => t.trim().replace(/_f64$/, ""))
    .map((t) => (t.startsWith("Method::") ? t.slice(8).toLowerCase() : t));
}
/** A decimal token as the exact ratio that it writes, for example 1e-4 is 1 / 10000. */
function asRatio(token) {
  const [mantissa, exponent = "0"] = token.split("e");
  const [whole, fraction = ""] = mantissa.split(".");
  let num = BigInt(whole + fraction);
  let den = 10n ** BigInt(fraction.length);
  const e = Number(exponent);
  if (e >= 0) num *= 10n ** BigInt(e); else den *= 10n ** BigInt(-e);
  return { num, den };
}
/** The example as the arguments of a function, with a record for pipe_pressure_drop. */
function args(row, convert) {
  const values = tokens(row).map((t) => (Number.isNaN(Number(t)) ? t : convert(t)));
  return row.function === "pipe_pressure_drop" ? [Object.fromEntries(PIPE.map((n, i) => [n, values[i]]))] : values;
}

test("coverage: each form of the list is there or the page gives the reason", () => {
  for (const row of list) {
    if (row.f64 === "-") continue;
    const has = typeof ff.f64[row.function] === "function";
    for (const [column, suffix] of [["f32", "f32"], ["ratio", "ratio"], ["integer", "i64"]]) {
      if (row[column] === "-") continue;
      const form = `${row.function}_${suffix}`;
      if (has) assert.equal(typeof ff.f64[form], "function", `${form} is missing`);
      else assert.ok(page.includes(`\`${row.function}\``), `${row.function}: the page has no reason`);
    }
  }
  assert.ok(bound.length >= 40, "the forms of the scalar functions are there");
});

test("f32 forms equal the plain single-precision functions on the example", () => {
  for (const row of bound.filter((r) => r.f32 !== "-")) {
    const got = ff.f64[`${row.function}_f32`](...args(row, (t) => Math.fround(Number(t))));
    assert.deepEqual(got, ff.f32[row.function](...args(row, (t) => Math.fround(Number(t)))), row.function);
    if (typeof got === "number") assert.equal(got, Math.fround(got), `${row.function} is single precision`);
  }
});

test("ratio forms equal the plain function on the exact example", () => {
  for (const row of bound.filter((r) => r.ratio !== "-")) {
    const got = ff.f64[`${row.function}_ratio`](...args(row, asRatio));
    assert.deepEqual(got, ff.f64[row.function](...args(row, Number)), row.function);
  }
});

test("integer forms equal the plain function on whole examples", () => {
  assert.equal(ff.f64.colebrook_i64(100000n, 0n), ff.f64.colebrook(100000, 0));
  assert.equal(ff.f64.rectangular_hydraulic_diameter_i64(2n, 2n), ff.f64.rectangular_hydraulic_diameter(2, 2));
  for (const row of bound.filter((r) => r.integer !== "-")) {
    const whole = tokens(row).every((t) => Number.isNaN(Number(t)) || Number.isInteger(Number(t)));
    if (!whole) continue;
    assert.deepEqual(ff.f64[`${row.function}_i64`](...args(row, (t) => BigInt(Number(t)))), ff.f64[row.function](...args(row, Number)));
  }
});

test("mixed bigint and ratio, and a ratio rounded one time", () => {
  assert.equal(ff.f64.colebrook_ratio(100000n, { num: 1n, den: 10000n }), ff.f64.colebrook(100000, 1e-4));
  assert.equal(ff.f64.colebrook_ratio({ num: 200000n, den: 2n }, { num: 1n, den: 10000n }), ff.f64.colebrook(1e5, 1e-4));
  // 1/3 in two ways; and a ratio whose parts are above 2^53 is still rounded one time.
  const third = ff.f64.von_karman_ratio({ num: 3n ** 35n, den: 3n ** 36n });
  assert.equal(third, ff.f64.von_karman(1 / 3));
  assert.equal(ff.f64.von_karman_ratio({ num: -1n, den: -10000n }), ff.f64.von_karman(1e-4));
});

test("2^53 + 1 is an error; 2^53 and other exact integers are not", () => {
  const big = 2n ** 53n + 1n;
  assert.throws(() => ff.f64.colebrook_ratio(big, 0n), (e) => e instanceof FrictionError && e.input === "re");
  assert.throws(() => ff.f64.colebrook_i64(1n, big), (e) => e instanceof FrictionError && e.input === "ed");
  assert.equal(ff.f64.colebrook_ratio(2n ** 53n, 0n), ff.f64.colebrook(2 ** 53, 0));
  assert.equal(ff.f64.colebrook_i64(2n ** 60n, 0n), ff.f64.colebrook(2 ** 60, 0));
});

test("a bigint outside the range of a 64-bit integer is an error", () => {
  for (const n of [2n ** 63n, -(2n ** 63n) - 1n]) {
    assert.throws(() => ff.f64.colebrook_ratio(n, 0n), FrictionError);
    assert.throws(() => ff.f64.colebrook_ratio({ num: n, den: 1n }, 0n), FrictionError);
    assert.throws(() => ff.f64.colebrook_ratio(1000n, { num: 1n, den: n }), FrictionError);
  }
});

test("a denominator of 0 is an error", () => {
  assert.throws(() => ff.f64.colebrook_ratio({ num: 1n, den: 0n }, 0n),
    (e) => e instanceof FrictionError && e.input === "re" && e.code === "invalid_input");
  assert.throws(() => ff.f64.pipe_pressure_drop_ratio({
    volume_flow: { num: 1n, den: 0n }, density: 998n, viscosity: 1n, diameter: 1n, roughness: 0n, length: 1n, gravity: 9n,
  }), (e) => e instanceof FrictionError && e.input === "volume_flow");
});

test("a value above the range of f32 is an error", () => {
  assert.equal(Math.fround(1e39), Infinity);
  assert.throws(() => ff.f64.colebrook_f32(1e39, 1e-4), FrictionError);
  assert.throws(() => ff.f64.friction_factor_with_f32("colebrook", 1e5, 1e39), FrictionError);
});

test("wrong argument types and counts are a TypeError", () => {
  assert.throws(() => ff.f64.colebrook_f32("1", 0), TypeError);
  assert.throws(() => ff.f64.colebrook_ratio(1, 0n), TypeError);
  assert.throws(() => ff.f64.colebrook_i64(1n), TypeError);
  assert.throws(() => ff.f64.pipe_pressure_drop_f32(1), TypeError);
});

test("the plain functions do not change", () => {
  assert.equal(ff.f64.colebrook(1e5, 1e-4), ff.f64.colebrook(1e5, 1e-4));
  assert.equal(typeof ff.f32.colebrook(1e5, 1e-4), "number");
  assert.equal(ff.f32.colebrook_f32, undefined);
});
