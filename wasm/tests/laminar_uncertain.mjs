// Uncertain forms of the two laminar products, and the coverage of the C uncertain header.
// Run: node --test wasm/tests/laminar_uncertain.mjs (RICEMATH_FF_WASM names the module).
import assert from "node:assert/strict";
import { readFileSync } from "node:fs";
import test from "node:test";
import { FrictionError, load } from "../js/fluid-friction.js";

const ff = await load(readFileSync(process.env.RICEMATH_FF_WASM ??
  new URL("../../target/wasm/ricemath_fluid_friction_wasm.wasm", import.meta.url)));
const header = (name) => readFileSync(new URL(`../../capi/include/${name}`, import.meta.url), "utf8");
const uncertainHeader = header("ricemath_fluid_friction_uncertain.h");
const rows = readFileSync(new URL("../../tests/data/uncertain_reference.tsv", import.meta.url), "utf8")
  .split("\n").filter((l) => l && !l.startsWith("#")).slice(1).map((l) => l.split("\t"));
const LAMINAR = ["rectangular_laminar_product", "annular_laminar_product"];

test("each laminar product has a measured form that matches the reference", () => {
  const warn = console.warn;
  console.warn = () => {};
  try {
    for (const name of LAMINAR) {
      const reference = rows.filter((r) => r[0] === name);
      assert.ok(reference.length > 0, `${name}: no reference rows`);
      for (const [, x1, , value, d1] of reference) {
        const x = Number(x1);
        const exact = ff.f64[name]({ value: x, stdDev: 0 });
        assert.equal(exact.value, ff.f64[name](x), name);
        assert.equal(exact.stdDev, 0, name);
        assert.ok(Math.abs(exact.value - Number(value)) <= 1e-9 * Math.abs(Number(value)), name);
        assert.ok(Math.abs(exact.gradient[0] - Number(d1)) <= 1e-6 * Math.abs(Number(d1)), name);
        const mixed = ff.f64[name]({ value: x, stdDev: x * 0.001 });
        assert.ok(Math.abs(mixed.stdDev - Math.abs(mixed.gradient[0]) * x * 0.001) <= 1e-9 * mixed.stdDev + 1e-300);
      }
      const f32 = ff.f32[name]({ value: 0.5, stdDev: 0.0005 });
      assert.ok(Number.isFinite(f32.stdDev), name);
    }
  } finally {
    console.warn = warn;
  }
});

test("an invalid input gives the same FrictionError in the plain and the measured form", () => {
  for (const name of LAMINAR) {
    let plain, measured;
    try { ff.f64[name](-1); } catch (e) { plain = e; }
    try { ff.f64[name]({ value: -1, stdDev: 0 }); } catch (e) { measured = e; }
    assert.ok(plain instanceof FrictionError, name);
    assert.ok(measured instanceof FrictionError, name);
    assert.equal(measured.code, plain.code, name);
  }
});

test("coverage: every _u function of the C header has a measured JS function", () => {
  // Each `_u` declaration takes one rm_measured per input; count them from the header line.
  const decls = [...uncertainHeader.matchAll(/int32_t rm_friction_(\w+?)_(f32_)?u\(([^)]*)\)/g)];
  assert.ok(decls.length > 0, "no _u declarations found in the header");
  for (const [, base, f32, params] of decls) {
    const table = f32 ? ff.f32 : ff.f64;
    const count = (params.match(/rm_measured(?:_f32)? \w+/g) ?? []).length;
    assert.equal(typeof table[base], "function", `missing JS function: ${base}${f32 ? " (f32)" : ""}`);
    const args = Array.from({ length: count }, () => ({ value: 0.5, stdDev: 0.001 }));
    // A value outside the domain of some functions gives a FrictionError: the measured path ran.
    try {
      assert.ok("stdDev" in table[base](...args), `no measured form: ${base}`);
    } catch (error) {
      assert.ok(error instanceof FrictionError, `no measured form: ${base}: ${error}`);
    }
  }
});
