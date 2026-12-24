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
    for (const [name, re, ed, value, dre, ded] of rows) {
      if (!(name in ff.f64) || ded === undefined) continue;
      const r = ff.f64[name]({ value: Number(re), stdDev: 0 }, Number(ed));
      assert.equal(r.value, ff.f64[name](Number(re), Number(ed)));
      assert.equal(r.stdDev, 0);
      assert.ok(Math.abs(r.value - Number(value)) <= 1e-9 * Math.abs(Number(value)));
      assert.ok(Math.abs(r.gradient[0] - Number(dre)) <= 1e-6 * Math.abs(Number(dre)) + 1e-18);
      assert.ok(Math.abs(r.gradient[1] - Number(ded)) <= 1e-6 * Math.abs(Number(ded)) + 1e-18);
      const m = ff.f64[name]({ value: Number(re), stdDev: Number(re) * 0.001 }, { value: Number(ed), stdDev: 0 });
      assert.ok(Math.abs(m.stdDev - Math.abs(m.gradient[0]) * Number(re) * 0.001) <= 1e-9 * m.stdDev + 1e-300);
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
