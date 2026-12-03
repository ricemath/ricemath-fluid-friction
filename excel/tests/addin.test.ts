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
});
await test("Given missing JSDoc text, when generated, then the function is named", (): void => {
  for (const replacement of [
    ["Calculates the Darcy friction factor, using laminar flow below Re = 2040, else Clamond.", ""],
    ["@param re Reynolds number (dimensionless), finite and positive.", "@param re"],
  ]) {
    const dir = copy();
    writeFileSync(
      path.join(dir, "excel/src/functions.ts"),
      read("src/functions.ts").replace(replacement[0]!, replacement[1]!),
    );
    assert.match(run("gen-functions-json.mjs", dir), /FRICTION_FACTOR/);
  }
});
await test("Given invalid manifest resources or namespace, when checked, then validation fails", (): void => {
  for (const [before, after, error] of [
    ["FLUIDFRICTION", "WRONG", /namespace/],
    ["functions.json", "missing.json", /missing/],
    ["</OfficeApp>", "</Wrong>", /tag/],
    ["0.1.0.0", "0.2.0.0", /version/],
  ] as const) {
    const dir = copy();
    const file = path.join(dir, "excel/manifest.xml");
    writeFileSync(file, read("manifest.xml").replace(before, after));
    assert.match(run("check-manifest.mjs", file), error);
  }
});
await test("Given metadata, when registration is read, then every one of 38 ids occurs once", (): void => {
  const metadata = JSON.parse(read("generated/functions.json")) as { functions: { id: string }[] };
  const ids = [...read("src/register.ts").matchAll(/^  ([A-Z][A-Z_0-9]+): f\./gm)].map((m) => m[1]);
  assert.equal(metadata.functions.length, 38);
  assert.deepEqual(ids.sort(), metadata.functions.map((fn) => fn.id).sort());
});
