import assert from "node:assert/strict";
import { execFileSync } from "node:child_process";
import { readFileSync } from "node:fs";
import { test } from "node:test";

const wasm = process.env.RICEMATH_FF_WASM;
assert.ok(wasm, "RICEMATH_FF_WASM must name the built wasm module");

const doc = readFileSync("docs/excel.md", "utf8");
const marker = "<!-- expected output of excel/examples/example.ts -->";

/** Returns the body of the first fenced block with the given language after `from`. */
function block(lang: string, from: number): string {
  const open = "```" + lang + "\n";
  const start = doc.indexOf(open, from);
  assert.ok(start >= 0, `docs/excel.md has no ${lang} block`);
  const end = doc.indexOf("\n```", start + open.length);
  assert.ok(end >= 0, `docs/excel.md: unterminated ${lang} block`);
  return doc.slice(start + open.length, end + 1);
}
function sameLines(label: string, got: string, want: string): void {
  const a = got.split("\n");
  const b = want.split("\n");
  for (let i = 0; i < Math.max(a.length, b.length); i++) {
    assert.equal(a[i], b[i], `${label}: line ${String(i + 1)} differs`);
  }
}

test("the output of the example equals the text block of the document", () => {
  const at = doc.indexOf(marker);
  assert.ok(at >= 0, "docs/excel.md has no expected-output marker");
  const out = execFileSync(
    process.execPath,
    ["--experimental-strip-types", "excel/examples/example.ts", wasm],
    { encoding: "utf8" },
  );
  console.log("DUMP\n" + out + "ENDDUMP");
  sameLines("example output", out, block("text", at + marker.length));
});

test("the ts block of the document equals the example source", () => {
  const source = readFileSync("excel/examples/example.ts", "utf8");
  sameLines("example source", block("ts", 0), source);
});

test("the document names every function id and the namespace", () => {
  const json = JSON.parse(readFileSync("excel/generated/functions.json", "utf8")) as {
    functions: { id: string }[];
  };
  assert.equal(json.functions.length, 38);
  for (const f of json.functions) {
    assert.ok(doc.includes(`\`${f.id}\``), `docs/excel.md does not name ${f.id}`);
  }
  const manifest = readFileSync("excel/manifest.xml", "utf8");
  const ns = /id="Functions\.Namespace" DefaultValue="([^"]+)"/.exec(manifest)?.[1];
  assert.ok(ns, "manifest.xml has no namespace");
  assert.ok(doc.includes(ns), `docs/excel.md does not name the namespace ${ns}`);
  assert.ok(!doc.includes("TODO"), "docs/excel.md has a TODO");
});
