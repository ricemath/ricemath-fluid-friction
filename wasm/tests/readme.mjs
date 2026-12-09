// Checks wasm/js/README.md (the npm page): section order, links, and the first Node example.
// Run: node --test wasm/tests/readme.mjs
// The example runs on a copy of the wrapper with the built .wasm file next to it.
// RICEMATH_FF_WASM overrides the .wasm path (default target/wasm/ricemath_fluid_friction_wasm.wasm).
import assert from "node:assert/strict";
import { execFileSync } from "node:child_process";
import { copyFileSync, existsSync, mkdtempSync, readFileSync, rmSync, writeFileSync } from "node:fs";
import { tmpdir } from "node:os";
import { join } from "node:path";
import { test } from "node:test";
import { fileURLToPath } from "node:url";

const root = fileURLToPath(new URL("../../", import.meta.url));
const pkgDir = join(root, "wasm", "js");
const WASM = "ricemath_fluid_friction_wasm.wasm";
const lines = readFileSync(join(pkgDir, "README.md"), "utf8").split("\n");

const SECTIONS = ["# @ricemath/fluid-friction", "## Install", "## Example (Node)", "## Example (browser)",
  "## Functions", "## Errors", "## Numbers and accuracy", "## Documentation", "## Licence"];

test("sections are in the order of the row", () => {
  let inFence = false;
  const found = [];
  for (const line of lines) {
    if (line.startsWith("```")) inFence = !inFence;
    else if (!inFence && line.startsWith("#")) found.push(line);
  }
  assert.deepEqual(found, SECTIONS);
});

test("every link is absolute https and no line names the old repository", () => {
  const bad = [];
  lines.forEach((line, i) => {
    if (line.includes("ricemath-fluid-friction-rust")) bad.push(`line ${i + 1} names ricemath-fluid-friction-rust: ${line}`);
    for (const m of line.matchAll(/\]\(([^)]*)\)/g)) {
      if (!m[1].startsWith("https://")) bad.push(`line ${i + 1} link not https: ${m[1]}`);
    }
    for (const m of line.matchAll(/(?:^|[\s<(])((?:[a-z]+:\/\/|www\.)[^\s>)]*)/g)) {
      if (!m[1].startsWith("https://")) bad.push(`line ${i + 1} link not https: ${m[1]}`);
    }
  });
  assert.deepEqual(bad, []);
});

test("first Node example prints the output of its comments", () => {
  const start = lines.indexOf("## Example (Node)");
  const open = lines.findIndex((l, i) => i > start && l.startsWith("```js"));
  const close = lines.findIndex((l, i) => i > open && l.startsWith("```"));
  assert.ok(open > start && close > open, "no js block in the Node example");
  const code = lines.slice(open + 1, close);
  const expected = code.filter((l) => l.includes("// => ")).map((l) => l.split("// => ")[1].trim());
  assert.ok(expected.length >= 2, "the example needs expected output in comments");
  const wasm = process.env.RICEMATH_FF_WASM || join(root, "target", "wasm", WASM);
  const src = existsSync(wasm) ? wasm : join(pkgDir, WASM);
  assert.ok(existsSync(src), `no built .wasm file: ${src}`);
  const dir = mkdtempSync(join(tmpdir(), "ff-readme-"));
  try {
    for (const f of ["fluid-friction.js", "package.json"]) copyFileSync(join(pkgDir, f), join(dir, f));
    copyFileSync(src, join(dir, WASM));
    const program = code.join("\n").replace("'@ricemath/fluid-friction'", "'./fluid-friction.js'");
    assert.ok(program.includes("./fluid-friction.js"), "the example must import the package by name");
    writeFileSync(join(dir, "example.mjs"), program);
    const out = execFileSync("node", [join(dir, "example.mjs")], { encoding: "utf8" });
    assert.deepEqual(out.trim().split("\n"), expected);
  } finally {
    rmSync(dir, { recursive: true, force: true });
  }
});
