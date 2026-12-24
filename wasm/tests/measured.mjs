// Tests of the measured-input path: node --test wasm/tests/measured.mjs (RICEMATH_FF_WASM names the module).
import assert from "node:assert/strict";
import { readFileSync } from "node:fs";
import test from "node:test";
import { FrictionError, load } from "../js/fluid-friction.js";

const ff = await load(readFileSync(process.env.RICEMATH_FF_WASM ??
  new URL("../../target/wasm/ricemath_fluid_friction_wasm.wasm", import.meta.url)));
const rows = readFileSync(new URL("../../tests/data/uncertain_reference.tsv", import.meta.url), "utf8")
  .split("\n").filter((l) => l && !l.startsWith("#")).slice(1).map((l) => l.split("\t"));

test("plain calls keep their result bits", () => {
  assert.equal(typeof ff.f64.colebrook(1e5, 1e-4), "number");
  assert.equal(ff.f64.colebrook(1e5, 1e-4), ff.f64.colebrook(1e5, 1e-4));
});

test("reference propagation, mixed inputs", () => {
  const warn = console.warn;
  console.warn = () => {};
  try {
    let checked = 0;
    for (const [name, x1, x2, value, d1, d2] of rows) {
      if (!(name in ff.f64) || name.endsWith("laminar_product")) continue;
      const args = [x1, x2].filter((v) => v !== "-").map(Number);
      const grads = [d1, d2].filter((v) => v !== "-").map(Number);
      const exact = ff.f64[name](...args.map((v) => ({ value: v, stdDev: 0 })));
      assert.equal(exact.value, ff.f64[name](...args));
      assert.equal(exact.stdDev, 0);
      assert.ok(Math.abs(exact.value - Number(value)) <= 1e-9 * Math.abs(Number(value)), name);
      grads.forEach((g, i) => assert.ok(Math.abs(exact.gradient[i] - g) <= 1e-6 * Math.abs(g) + 1e-18, name));
      const mixed = ff.f64[name]({ value: args[0], stdDev: args[0] * 0.001 }, ...args.slice(1));
      assert.ok(Math.abs(mixed.stdDev - Math.abs(mixed.gradient[0]) * args[0] * 0.001) <= 1e-9 * mixed.stdDev + 1e-300);
      checked++;
    }
    assert.ok(checked > 0);
  } finally {
    console.warn = warn;
  }
});

test("input errors", () => {
  assert.throws(() => ff.f64.colebrook({ value: 1e5, stdDev: -1 }, 1e-4),
    (e) => e instanceof FrictionError && e.code === "bad_std_dev" && e.input === "re" && e.detail === "std_dev");
  assert.throws(() => ff.f64.colebrook({ value: 1e5, stdDev: NaN }, 1e-4), FrictionError);
  assert.throws(() => ff.f64.colebrook({ value: -1, stdDev: 1 }, 1e-4), FrictionError);
  class Uncertain {
    constructor() {
      this.value = 1e5;
      this.stdDev = 1;
      this.correlation = 1;
    }
  }
  assert.throws(() => ff.f64.colebrook(new Uncertain(), 1e-4), /correlation/);
});

test("near_limit warns through both channels", () => {
  const seen = [];
  const warn = console.warn;
  console.warn = (t) => seen.push(t);
  try {
    const r = ff.f64.colebrook({ value: 1e5, stdDev: 1e-4 }, { value: 1e-4, stdDev: 1e-4 });
    assert.ok(r.warnings.some((w) => w.kind === "near_limit" && w.input === "ed"));
    assert.ok(seen.some((t) => String(t).startsWith("near_limit")));
  } finally {
    console.warn = warn;
  }
});

test("f32 and with-method paths", () => {
  const r = ff.f32.haaland({ value: 1e5, stdDev: 10 }, 1e-4);
  assert.ok(r.stdDev > 0 && r.gradient.length === 2);
  const w = ff.f64.friction_factor_with("haaland", { value: 1e5, stdDev: 10 }, 1e-4);
  assert.equal(w.value, ff.f64.friction_factor_with("haaland", 1e5, 1e-4));
});

test("a seam with a jump leaves no available output", () => {
  assert.throws(() => ff.f64.friction_factor({ value: 2040, stdDev: 1 }, 1e-4),
    (e) => e instanceof FrictionError && e.code === "unavailable");
});
