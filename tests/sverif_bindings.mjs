import test from "node:test";
import assert from "node:assert/strict";
import { execFileSync } from "node:child_process";

// The Go port uses its standard-library math; it meets O/X bounds rather than promising Rust bits.
test("fresh Go scalar O/X and uncertainty derivatives", { timeout: 55000 }, () => {
  const output = execFileSync("nice", ["-n", "10", "go", "test", "-p", "2", "-run", "^TestSverifFresh$", "-count=1", "."], {
    cwd: new URL("../go/", import.meta.url), encoding: "utf8", timeout: 50000,
  });
  assert.match(output, /^ok\s/m);
});

function native(args) {
  return execFileSync("target/debug/examples/fixture_results", args, { encoding: "utf8", timeout: 10000, maxBuffer: 8 * 1024 * 1024 });
}

test("fresh wasm scalar, duct and uncertain calls retain native bits", { timeout: 20000 }, () => {
  const output = execFileSync("node", ["tools/wasm-replay/replay.mjs", "target/wasm32-unknown-unknown/release/ricemath_fluid_friction_wasm.wasm"], {
    input: native(["--ducts", "--uncertain"]), encoding: "utf8", timeout: 15000,
  });
  assert.match(output, /calls with equal bits/);
});

test("fresh Python scalar and duct calls retain native bits", { timeout: 20000 }, () => {
  const output = execFileSync("python3", ["-m", "pytest", "-q", "-s", "-p", "no:cacheprovider", "python/tests/test_replay.py"], {
    input: native(["--ducts"]), encoding: "utf8", timeout: 15000,
    env: { ...process.env, PYTHONPATH: "python", PYTHONDONTWRITEBYTECODE: "1",
      RICEMATH_FLUID_FRICTION_LIB: `${process.cwd()}/target/debug/libricemath_fluid_friction_capi.so`,
      RICEMATH_FLUID_FRICTION_RESULTS: "/dev/stdin" },
  });
  assert.match(output, /passed/);
});
