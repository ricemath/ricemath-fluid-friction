import assert from "node:assert/strict";
import { spawnSync } from "node:child_process";
import { mkdtempSync, mkdirSync, readFileSync, writeFileSync } from "node:fs";
import { tmpdir } from "node:os";
import path from "node:path";
import { test } from "node:test";
const root = path.resolve(import.meta.dirname, "../..");
const read = (file: string): string => readFileSync(path.join(root, "excel", file), "utf8");
function run(tool: string, ...args: string[]): string {
  const result = spawnSync(process.execPath, [path.join(root, "excel/tools", tool), ...args], {
    encoding: "utf8",
  });
  assert.notEqual(result.status, 0, result.stdout);
  return result.stderr;
}
function copy(): string {
  const dir = mkdtempSync(path.join(tmpdir(), "ff-addin-"));
  for (const file of [
    "src/functions.ts",
    "generated/functions.json",
    "manifest.xml",
    "package.json",
  ]) {
    mkdirSync(path.dirname(path.join(dir, "excel", file)), { recursive: true });
    writeFileSync(path.join(dir, "excel", file), read(file));
  }
  return dir;
}
await test("Given changed param text, when metadata is checked, then the function is named", (): void => {
  const dir = copy();
  const file = path.join(dir, "excel/src/functions.ts");
  writeFileSync(
    file,
    read("src/functions.ts").replace("@param re Reynolds", "@param re Changed Reynolds"),
  );
  assert.match(run("gen-functions-json.mjs", "--check", dir), /FRICTION_FACTOR.*line/);
  assert.equal(
    readFileSync(path.join(dir, "excel/generated/functions.json"), "utf8"),
    read("generated/functions.json"),
  );
});
await test("Given missing JSDoc text, when generated, then the function is named", (): void => {
  for (const replacement of [
    ["Calculates the Darcy friction factor, using laminar flow below Re = 2040, else Clamond.", ""],
    ["@param re Reynolds number (dimensionless), finite and positive.", "@param re"],
  ] as const) {
    const dir = copy();
    writeFileSync(
      path.join(dir, "excel/src/functions.ts"),
      read("src/functions.ts").replace(replacement[0], replacement[1]),
    );
    assert.match(run("gen-functions-json.mjs", dir), /FRICTION_FACTOR/);
  }
});
await test("Given invalid manifest resources or namespace, when checked, then validation fails", (): void => {
  for (const [before, after, error] of [
    ["FLUIDFRICTION", "WRONG", /namespace/],
    ["functions.json", "missing.json", /missing/],
    ["</OfficeApp>", "</Wrong>", /tag/],
    ["0.1.2.0", "0.2.0.0", /version/],
  ] as const) {
    const dir = copy();
    const file = path.join(dir, "excel/manifest.xml");
    writeFileSync(file, read("manifest.xml").replace(before, after));
    assert.match(run("check-manifest.mjs", file), error);
  }
});
await test("Given metadata, when registration is read, then every one of 85 ids occurs once", (): void => {
  const metadata = JSON.parse(read("generated/functions.json")) as { functions: { id: string }[] };
  const ids = [...read("src/register.ts").matchAll(/^  ([A-Z][A-Z_0-9]+): f\./gm)].map((m) => m[1]);
  assert.equal(metadata.functions.length, 85);
  const typed = JSON.parse(read("generated/functions.json")) as {
    functions: { id: string; result: { type: string; dimensionality: string } }[];
  };
  assert.deepEqual(typed.functions.find((fn) => fn.id === "METHOD_NAME")?.result, {
    type: "string",
    dimensionality: "scalar",
  });
  assert.deepEqual(ids.sort(), metadata.functions.map((fn) => fn.id).sort());
});
await test("Given Office readiness, when wasm loads, then registration and error mapping work", (): void => {
  const result = spawnSync(
    process.execPath,
    [
      "--experimental-strip-types",
      "--input-type=module",
      "-e",
      `
    import assert from "node:assert/strict";
    import { readFileSync } from "node:fs";
    const associated = new Map(); let ready, release, finish;
    const done = new Promise(resolve => { finish = resolve; });
    globalThis.Office = { onReady(callback) { ready = callback; return Promise.resolve(); } };
    class OfficeError extends Error { constructor(code, message) { super(message); this.code = code; } }
    globalThis.CustomFunctions = {
      Error: OfficeError,
      ErrorCode: { invalidNumber: "NUM", notAvailable: "NA", invalidValue: "VALUE" },
      associate(id, fn) { associated.set(id, fn); if (associated.size === 85) finish(); },
    };
    globalThis.fetch = url => {
      assert.equal(url.pathname.split("/").at(-1), "ricemath_fluid_friction_wasm.wasm");
      return new Promise(resolve => { release = () => resolve({ ok: true, arrayBuffer: async () =>
        readFileSync(process.env.RICEMATH_FF_WASM ?? "target/wasm/ricemath_fluid_friction_wasm.wasm") }); });
    };
    await import("./excel/src/register.ts");
    assert.equal(associated.size, 0);
    ready(); assert.equal(associated.size, 0);
    release(); await done;
    assert.equal(associated.get("LAMINAR")(100), 0.64);
    assert.throws(() => associated.get("LAMINAR")(-1), { code: "NUM" });
    assert.throws(() => associated.get("FRICTION_FACTOR_WITH")("bad", 100, 0), { code: "VALUE" });
  `,
    ],
    { cwd: root, encoding: "utf8", timeout: 5000 },
  );
  assert.equal(result.status, 0, result.stderr);
});
await test("Given the runtime page, when built, then the page and module layout are preserved", (): void => {
  const out = mkdtempSync(path.join(tmpdir(), "ff-dist-"));
  const result = spawnSync(process.execPath, ["excel/tools/build-addin.mjs", out], {
    cwd: root,
    encoding: "utf8",
    timeout: 15000,
  });
  assert.equal(result.status, 0, result.stderr);
  assert.equal(
    readFileSync(path.join(out, "excel/src/functions.html"), "utf8"),
    read("src/functions.html"),
  );
  assert.match(readFileSync(path.join(out, "excel/src/register.js"), "utf8"), /\.\/functions\.js/);
  for (const file of [
    "excel/src/functions.json",
    "excel/src/engine.js",
    "excel/src/ricemath_fluid_friction_wasm.wasm",
    "wasm/js/fluid-friction.js",
    "wasm/js/number-forms.js",
    "manifest.xml",
  ]) {
    assert.ok(readFileSync(path.join(out, file)).length > 0, file);
  }
});
