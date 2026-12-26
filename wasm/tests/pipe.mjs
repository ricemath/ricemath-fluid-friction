// Tests of pipe_pressure_drop: node --test wasm/tests/pipe.mjs (RICEMATH_FF_WASM names the module).
import assert from "node:assert/strict";
import { readFileSync } from "node:fs";
import test from "node:test";
import { FrictionError, load } from "../js/fluid-friction.js";

const ff = await load(readFileSync(process.env.RICEMATH_FF_WASM ??
  new URL("../../target/wasm/ricemath_fluid_friction_wasm.wasm", import.meta.url)));
const turbulent = { volume_flow: 0.005, density: 998.2, viscosity: 1.002e-3, diameter: 0.08,
  roughness: 4.5e-5, length: 100, gravity: 9.80665 };
const laminar = { volume_flow: 2e-5, density: 870, viscosity: 0.05, diameter: 0.02,
  roughness: 0, length: 10, gravity: 9.80665 };
const near = (a, b, tol) => assert.ok(Math.abs(a - b) <= tol * Math.abs(b), `${a} vs ${b}`);

test("turbulent worked example", () => {
  const r = ff.f64.pipe_pressure_drop(turbulent);
  assert.equal(r.regime, "turbulent");
  near(r.velocity, 0.9947183943, 1e-9);
  near(r.reynolds, 79275.6807357, 1e-9);
  near(r.friction_factor, 0.0212184596, 1e-8);
  near(r.pressure_drop, 13098.2034843, 1e-9);
  near(r.pumping_power, 65.4910174217, 1e-9);
});

test("laminar worked example", () => {
  const r = ff.f64.pipe_pressure_drop(laminar);
  assert.equal(r.regime, "laminar");
  near(r.friction_factor, 2.8888208309, 1e-8);
  near(r.pressure_drop, 2546.47908947, 1e-8);
  near(r.head_loss, 0.2984696567, 1e-8);
});

test("the pressure drop has the bits of the single functions it joins", () => {
  const r = ff.f64.pipe_pressure_drop(turbulent);
  const f = ff.f64.friction_factor(r.reynolds, r.relative_roughness);
  assert.equal(r.friction_factor, f);
  assert.equal(r.pressure_drop, ff.f64.darcy_weisbach(f, 100, 0.08, 998.2, r.velocity));
});

test("f32 gives a record too", () => {
  const r = ff.f32.pipe_pressure_drop(turbulent);
  near(r.pressure_drop, 13098.2034843, 1e-4);
});

test("an invalid input names the argument", () => {
  assert.throws(() => ff.f64.pipe_pressure_drop({ ...turbulent, diameter: NaN }),
    (e) => e instanceof FrictionError && e.input === "diameter");
  assert.throws(() => ff.f64.pipe_pressure_drop({ ...turbulent, roughness: 0.08 }),
    (e) => e instanceof FrictionError && e.input === "roughness");
});
