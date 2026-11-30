import assert from "node:assert/strict";
import { readFile } from "node:fs/promises";
import { load, METHODS, LAMINAR_TRANSITION_PIPE, FrictionError } from "../../wasm/js/fluid-friction.js";

let checks = 0;
function check(condition, message) {
  assert.ok(condition, message);
  checks++;
}
function same(actual, expected, message) {
  check(Object.is(actual, expected), `${message}: expected ${expected}, got ${actual}`);
}
function near(actual, expected, tolerance, message) {
  check(Math.abs(actual - expected) <= tolerance, `${message}: expected ${expected}, got ${actual}`);
}

try {
  assert.equal(process.argv.length, 3, "usage: node tools/wasm-replay/smoke.mjs <wasm file>");
  const module = await WebAssembly.compile(await readFile(process.argv[2]));
  assert.deepEqual(WebAssembly.Module.imports(module), [], "module must have no imports");
  checks++;
  const ff = await load(module);
  for (const precision of ["f64", "f32"]) {
    const api = ff[precision];
    for (const [index, name] of METHODS.entries()) {
      const args = name === "von_karman" ? [1e-4]
        : ["laminar", "blasius", "prandtl_von_karman_nikuradse"].includes(name) ? [1e5]
        : [1e5, 1e-4];
      const y = api[name](...args);
      const label = `${precision}.${name}`;
      check(typeof y === "number" && y > 0 && y < 1, `${label}: friction factor in (0, 1)`);
      same(api.friction_factor_with(name, 1e5, 1e-4), y, `${label}: dispatch by name`);
      same(api.friction_factor_with(index, 1e5, 1e-4), y, `${label}: dispatch by index`);
      same(api.friction_factor_with(name, 1000, 1e-4),
        precision === "f64" ? 0.064 : Math.fround(0.064), `${label}: laminar dispatch`);
    }
  }
  const api = ff.f64;
  const reference = api.colebrook(1e5, 1e-4);
  near(reference, 0.018513866077471648, 1e-15, "f64.colebrook");
  same(api.laminar(128), 0.5, "f64.laminar");
  same(api.friction_factor(1e5, 1e-4), api.clamond(1e5, 1e-4), "default dispatch");
  near(api.one_phase_dp(10, 1000, 1e-5, 0.1, 0, 1), 63.43447321097363, 1e-9, "f64.one_phase_dp");
  near(ff.f32.one_phase_dp(10, 1000, 1e-5, 0.1, 0, 1), 63.43447321097363, 1e-3, "f32.one_phase_dp");
  near(api.darcy_weisbach(0.02, 10, 0.1, 1000, 2), 4000, 1e-9, "f64.darcy_weisbach");
  const errors = [
    ["colebrook", [0, 1e-4], { status: 257, code: "invalid_input", input: "re" }],
    ["colebrook", [1e5, -1], { status: 513, input: "ed" }],
    ["von_karman", [-1], { status: 257, input: "ed" }],
    ["colebrook", [1e5, 4], { status: 2, code: "no_value", input: null }],
    ["one_phase_dp", [10, 0, 1e-5, 0.1, 0, 1], { input: "rho" }],
    ["darcy_weisbach", [0.02, 10, 0.1, 1000, -1], { input: "v" }],
    ["friction_factor_with", ["colebrook", 0, 1e-4], { status: 513, input: "re" }],
    ...["nope", 34, 1.5].map((method) =>
      ["friction_factor_with", [method, 1e5, 1e-4], { status: 6, code: "unknown_method" }]),
    ["colebrook", [undefined, 1e-4], { input: "re" }],
  ];
  for (const [name, args, expected] of errors) {
    assert.throws(() => api[name](...args), (error) => {
      check(error instanceof FrictionError, `${name}: expected FrictionError`);
      for (const [key, value] of Object.entries(expected)) {
        same(error[key], value, `${name}: error.${key}`);
      }
      return true;
    }, `${name}: expected failure`);
    checks++;
    same(api.colebrook(1e5, 1e-4), reference, `${name}: recovery after error`);
  }
  const first = api.haaland(1e5, 1e-4);
  for (let n = 0; n < 100000; n++) {
    same(api.haaland(1e5, 1e-4), first, `haaland repeat ${n}`);
  }
  const cargo = await readFile(new URL("../../Cargo.toml", import.meta.url), "utf8");
  const version = cargo.match(/^version\s*=\s*"([^"]+)"/m);
  check(version !== null, "Cargo.toml version line exists");
  same(ff.version, version[1], "module version");
  same(METHODS.length, 34, "method count");
  same(LAMINAR_TRANSITION_PIPE, 2040, "laminar transition");
  console.log(`wasm smoke: ${checks} checks passed`);
} catch (error) {
  console.error(`wasm smoke: ${error.message}`);
  process.exitCode = 1;
}
