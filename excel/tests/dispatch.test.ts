import assert from "node:assert/strict";
import { readFileSync } from "node:fs";
import { test } from "node:test";
import { FrictionError, load, METHODS } from "../../wasm/js/fluid-friction.js";
import { call, engine, ExcelFunctionError, setEngine, setErrorFactory } from "../src/engine.ts";
import {
  darcyWeisbach,
  frictionFactor,
  frictionFactorWith,
  methodCount,
  methodName,
  onePhaseDp,
} from "../src/functions.ts";

const source = process.env.RICEMATH_FF_WASM;
assert.ok(source, "RICEMATH_FF_WASM must name the built wasm module");
const ff = await load(readFileSync(source));

await test("Given no engine, when accessed, then a plain unloaded error is thrown", (): void => {
  assert.throws(engine, { constructor: Error, message: "engine not loaded" });
  setEngine(ff);
});

await test("Given wasm, when Excel functions run, then f64 results have equal bits", (): void => {
  assert.equal(frictionFactor(1e5, 1e-4), ff.f64.friction_factor(1e5, 1e-4));
  for (const method of METHODS) {
    assert.equal(
      frictionFactorWith(method.toUpperCase(), 1e5, 1e-4),
      ff.f64.friction_factor_with(method, 1e5, 1e-4),
    );
  }
  assert.equal(
    frictionFactorWith("Colebrook", 1e5, 1e-4),
    frictionFactorWith("colebrook", 1e5, 1e-4),
  );
  assert.equal(
    darcyWeisbach(0.02, 10, 0.1, 1000, 2),
    ff.f64.darcy_weisbach(0.02, 10, 0.1, 1000, 2),
  );
  assert.equal(
    onePhaseDp(1, 1000, 0.001, 0.1, 1e-5, 10),
    ff.f64.one_phase_dp(1, 1000, 0.001, 0.1, 1e-5, 10),
  );
});

await test("Given bad inputs, when dispatched, then Excel errors name the failure", (): void => {
  assert.throws(() => frictionFactor(-1, 0), { code: "#NUM!", message: "invalid input re" });
  assert.throws(() => frictionFactor(1e5, -1), { code: "#NUM!", message: "invalid input ed" });
  assert.throws(() => frictionFactorWith("nope", 1e5, 0), { code: "#VALUE!" });
  assert.throws(() => darcyWeisbach(0.02, 10, 0, 1000, 2), {
    code: "#NUM!",
    message: "invalid input d",
  });
  assert.throws(() => darcyWeisbach(0.02, 10, 0.1, 1000, 0), {
    code: "#NUM!",
    message: "no value",
  });
});

await test("Given wrapper errors, when mapped, then codes and other errors survive", (): void => {
  for (const [status, code, expected, message] of [
    [2, "no_value", "#NUM!", "no value"],
    [6, "unknown_method", "#VALUE!", "unknown_method"],
    [4, "panic", "#VALUE!", "panic"],
    [3, "null_pointer", "#VALUE!", "null_pointer"],
    [5, "unknown_error", "#VALUE!", "unknown_error"],
  ] as const) {
    assert.throws(
      () =>
        call(() => {
          throw new FrictionError(status, code, null);
        }),
      { constructor: ExcelFunctionError, code: expected, message },
    );
  }
  const original = new Error("unchanged");
  assert.throws(
    () =>
      call(() => {
        throw original;
      }),
    (error: unknown): boolean => error === original,
  );
  assert.equal(
    call(() => 42),
    42,
  );
  setErrorFactory((code, message): Error => new TypeError(`${code}: ${message}`));
  assert.throws(() => frictionFactor(-1, 0), {
    constructor: TypeError,
    message: "#NUM!: invalid input re",
  });
  setErrorFactory((code, message): Error => new ExcelFunctionError(code, message));
});

await test("Given method indexes, when metadata is queried, then names match wasm and invalid indexes fail", (): void => {
  assert.equal(methodCount(), METHODS.length);
  METHODS.forEach((name, index) => {
    assert.equal(methodName(index), name);
  });
  for (const index of [-1, METHODS.length, 0.5, NaN, Infinity]) {
    assert.throws(() => methodName(index), { code: "#VALUE!" });
  }
});
