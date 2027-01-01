// Regression checks for declaration and fixture coverage after adding generated number forms.
import assert from "node:assert/strict";
import { spawnSync } from "node:child_process";
import { copyFileSync, mkdirSync, mkdtempSync, readFileSync, rmSync, writeFileSync } from "node:fs";
import { tmpdir } from "node:os";
import { join, resolve } from "node:path";
import test from "node:test";

const root = resolve(import.meta.dirname, "../..");
const wasm = process.env.RICEMATH_FF_WASM ?? join(root, "target/wasm/ricemath_fluid_friction_wasm.wasm");
const script = "tools/wasm-replay/check-types.mjs";

function checkDeclaration(change) {
  const dir = mkdtempSync(join(tmpdir(), "ff-form-coverage-"));
  try {
    for (const folder of ["tools/wasm-replay", "wasm/js"]) mkdirSync(join(dir, folder), { recursive: true });
    for (const file of [script, "wasm/js/fluid-friction.js", "wasm/js/fluid-friction.d.ts",
      "wasm/js/number-forms.js", "wasm/js/number-forms.d.ts", "wasm/js/package.json"]) {
      copyFileSync(join(root, file), join(dir, file));
    }
    const types = join(dir, "wasm/js/number-forms.d.ts");
    writeFileSync(types, change(readFileSync(types, "utf8")));
    return spawnSync(process.execPath, [join(dir, script), wasm], { encoding: "utf8" });
  } finally {
    rmSync(dir, { recursive: true, force: true });
  }
}

test("Given number forms, when declarations are checked, then both interfaces match the runtime", () => {
  const result = checkDeclaration((text) => text);
  assert.equal(result.status, 0, result.stderr);
  assert.match(result.stdout, /43 plain members and 129 number forms match/);
});

test("Given a missing form declaration, when checked, then its name is reported", () => {
  // The record signature has nested braces; declarations after it must also be checked.
  for (const name of ["colebrook_ratio", "pipe_pressure_drop_i64"]) {
    const result = checkDeclaration((text) => text.split("\n").filter((line) => !line.startsWith(`  ${name}(`)).join("\n"));
    assert.equal(result.status, 1, result.stdout);
    assert.ok(result.stderr.includes(name), result.stderr);
  }
});

test("Given an empty replay, when checked, then plain calls are required and forms use their own tests", () => {
  const result = spawnSync(process.execPath, [join(root, "tools/wasm-replay/replay.mjs"), wasm], {
    encoding: "utf8", input: "END\t0\n",
  });
  assert.equal(result.status, 1, result.stdout);
  assert.match(result.stderr, /f64\.colebrook: no call/);
  assert.doesNotMatch(result.stderr, /expected 43 members|_ratio: no call|_i64: no call|_f32: no call/);
});
