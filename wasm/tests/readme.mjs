// Checks wasm/js/README.md (the npm page): section order, links, and every example.
// Run: node --test wasm/tests/readme.mjs
// Each example is a js block, then the line "Prints:", then a text block. The test runs the js block
// and compares its output with the text block. It runs on a copy of the wrapper with the built .wasm file.
// RICEMATH_FF_WASM overrides the .wasm path (default target/wasm/ricemath_fluid_friction_wasm.wasm).
import assert from "node:assert/strict";
import { execFileSync } from "node:child_process";
import { copyFileSync, existsSync, mkdtempSync, readFileSync, rmSync, writeFileSync } from "node:fs";
import { tmpdir } from "node:os";
import { join } from "node:path";
import { test } from "node:test";
import { fileURLToPath, pathToFileURL } from "node:url";

const root = fileURLToPath(new URL("../../", import.meta.url));
const pkgDir = join(root, "wasm", "js");
const WASM = "ricemath_fluid_friction_wasm.wasm";
const lines = readFileSync(join(pkgDir, "README.md"), "utf8").split("\n");

const SECTIONS = ["# @ricemath/fluid-friction, for JavaScript and TypeScript", "## Install", "## Quick start",
  "## Functions", "## Errors", "## Measured inputs", "## Number types", "## Accuracy", "## Release notes", "## Help",
  "## Technical notes"];

test("sections are in the order of the row", () => {
  let inFence = false;
  const found = [];
  for (const line of lines) {
    if (line.startsWith("```")) inFence = !inFence;
    else if (!inFence && /^#{1,2} /.test(line)) found.push(line);
  }
  assert.deepEqual(found, SECTIONS);
});

test("every link is absolute https or a # link, and no line names the old repository", () => {
  const bad = [];
  lines.forEach((line, i) => {
    if (line.includes("ricemath-fluid-friction-rust")) bad.push(`line ${i + 1} names ricemath-fluid-friction-rust: ${line}`);
    for (const m of line.matchAll(/\]\(([^)]*)\)/g)) {
      if (!m[1].startsWith("https://") && !m[1].startsWith("#")) bad.push(`line ${i + 1} link not https: ${m[1]}`);
    }
    for (const m of line.matchAll(/(?:^|[\s<(])((?:[a-z]+:\/\/|www\.)[^\s>)]*)/g)) {
      if (!m[1].startsWith("https://")) bad.push(`line ${i + 1} link not https: ${m[1]}`);
    }
  });
  assert.deepEqual(bad, []);
});

const examples = [...lines.join("\n").matchAll(/```js\n((?:(?!```)[\s\S])*?)\n```\n\nPrints:\n\n```text\n([\s\S]*?)\n```/g)]
  .map((m) => ({ code: m[1], expected: m[2] }));
const whole = examples.filter((e) => e.code.includes("import "));
const snippets = examples.filter((e) => !e.code.includes("import "));

test("the page has two whole programs and one example for each of the 39 functions and one for the number forms", () => {
  assert.equal(whole.length, 2);
  assert.equal(snippets.length, 39 + 1);
});

function setup() {
  const wasm = process.env.RICEMATH_FF_WASM || join(root, "target", "wasm", WASM);
  const src = existsSync(wasm) ? wasm : join(pkgDir, WASM);
  assert.ok(existsSync(src), `no built .wasm file: ${src}`);
  const dir = mkdtempSync(join(tmpdir(), "ff-readme-"));
  for (const f of ["fluid-friction.js", "number-forms.js", "package.json"]) copyFileSync(join(pkgDir, f), join(dir, f));
  copyFileSync(src, join(dir, WASM));
  return dir;
}

test("each whole program prints the block after it", () => {
  const dir = setup();
  try {
    whole.forEach((e, i) => {
      const program = e.code.replace("'@ricemath/fluid-friction'", "'./fluid-friction.js'");
      assert.ok(program.includes("./fluid-friction.js"), "the example must import the package by name");
      writeFileSync(join(dir, `example${i}.mjs`), program);
      const out = execFileSync("node", [join(dir, `example${i}.mjs`)], { encoding: "utf8" });
      assert.equal(out.trim(), e.expected.trim());
    });
  } finally {
    rmSync(dir, { recursive: true, force: true });
  }
});

test("each function example prints the block after it", async () => {
  const dir = setup();
  try {
    const { load } = await import(pathToFileURL(join(dir, "fluid-friction.js")).href);
    const ff = await load(readFileSync(join(dir, WASM)));
    const AsyncFunction = Object.getPrototypeOf(async () => {}).constructor;
    for (const e of snippets) {
      const printed = [];
      const fake = { log: (...a) => printed.push(a.join(" ")) };
      await new AsyncFunction("ff", "console", e.code)(ff, fake);
      assert.equal(printed.join("\n"), e.expected.trim(), e.code);
    }
  } finally {
    rmSync(dir, { recursive: true, force: true });
  }
});
