import assert from "node:assert/strict";
import { spawnSync } from "node:child_process";
import { copyFileSync, mkdirSync, mkdtempSync, readFileSync, writeFileSync } from "node:fs";
import path from "node:path";
import test from "node:test";
import { fileURLToPath } from "node:url";

const root = path.resolve(path.dirname(fileURLToPath(import.meta.url)), "..");

test("Go fresh samples are generated locally and stale copies fail the check", () => {
  mkdirSync(path.join(root, "target"), { recursive: true });
  const isolated = mkdtempSync(path.join(root, "target", "sverif-go-samples-"));
  const script = path.join(isolated, "tools", "sverif", "fresh_points.py");
  const source = path.join(isolated, "tests", "sverif", "generated", "fresh_points.tsv");
  const destination = path.join(isolated, "go", "testdata", "sverif", "fresh_points.tsv");
  mkdirSync(path.dirname(script), { recursive: true });
  mkdirSync(path.dirname(source), { recursive: true });
  copyFileSync(path.join(root, "tools", "sverif", "fresh_points.py"), script);
  copyFileSync(path.join(root, "tests", "sverif", "generated", "fresh_points.tsv"), source);
  const run = (mode) => spawnSync("python3", ["-I", script, mode], { encoding: "utf8" });

  const missing = run("--check-go");
  assert.equal(missing.status, 1, missing.stderr);
  assert.match(missing.stderr, /Go fresh samples differ/);
  const sync = run("--sync-go");
  assert.equal(sync.status, 0, sync.stderr);
  assert.deepEqual(readFileSync(destination), readFileSync(source));
  const matching = run("--check-go");
  assert.equal(matching.status, 0, matching.stderr);

  writeFileSync(destination, "stale copy\n");
  const stale = run("--check-go");
  assert.equal(stale.status, 1, stale.stderr);
  assert.match(stale.stderr, /Go fresh samples differ/);
  const repaired = run("--sync-go");
  assert.equal(repaired.status, 0, repaired.stderr);
  assert.deepEqual(readFileSync(destination), readFileSync(source));
});
