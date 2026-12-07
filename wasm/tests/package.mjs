// Checks the npm package @ricemath/fluid-friction as a user gets it: run wasm/build-npm.sh,
// `npm pack` in wasm/js, install the tarball offline into a temporary folder, import the package
// by name, and compare load() with no argument and load(bytes) against the recorded results of
// the fixture_results example (the results that tools/wasm-replay/replay.mjs replays).
// Run: node --test wasm/tests/package.mjs
// Optional: RICEMATH_FF_RESULTS=<fixture_results.tsv> skips the cargo run of the example.
import assert from "node:assert/strict";
import { execFileSync } from "node:child_process";
import { mkdtempSync, readFileSync, rmSync, writeFileSync } from "node:fs";
import { tmpdir } from "node:os";
import { join } from "node:path";
import { after, before, test } from "node:test";
import { fileURLToPath, pathToFileURL } from "node:url";

const root = fileURLToPath(new URL("../../", import.meta.url));
const pkgDir = join(root, "wasm", "js");
const WASM = "ricemath_fluid_friction_wasm.wasm";
const run = (cmd, args, cwd) =>
  execFileSync(cmd, args, { cwd, encoding: "utf8", maxBuffer: 1 << 30, stdio: ["ignore", "pipe", "inherit"] });

let work, packed, installed, record;

before(() => {
  run("bash", [join(root, "wasm", "build-npm.sh"), "--offline", "--locked"], root);
  work = mkdtempSync(join(tmpdir(), "ff-npm-"));
  [packed] = JSON.parse(run("npm", ["pack", "--json", "--pack-destination", work], pkgDir));
  writeFileSync(join(work, "package.json"), '{"name":"ff-npm-check","private":true}\n');
  run("npm", ["install", "--offline", "--no-audit", "--no-fund", "--no-package-lock",
    join(work, packed.filename)], work);
  installed = join(work, "node_modules", "@ricemath", "fluid-friction");
  const tsv = process.env.RICEMATH_FF_RESULTS
    ? readFileSync(process.env.RICEMATH_FF_RESULTS, "utf8")
    : run("cargo", ["run", "--offline", "--locked", "--quiet", "-p", "ricemath-fluid-friction-wasm",
      "--example", "fixture_results"], root);
  // First recorded f64 colebrook result with status 0: F f64 name re ed status bits.
  record = tsv.split("\n").map((l) => l.split("\t"))
    .find((f) => f[0] === "F" && f[1] === "f64" && f[2] === "colebrook" && f[5] === "0");
  assert.ok(record, "no recorded colebrook result");
});

after(() => { if (work) rmSync(work, { recursive: true, force: true }); });

const view = new DataView(new ArrayBuffer(8));
const fromBits = (hex) => { view.setBigUint64(0, BigInt(`0x${hex}`)); return view.getFloat64(0); };
const toBits = (x) => { view.setFloat64(0, x); return view.getBigUint64(0).toString(16).padStart(16, "0"); };

test("tarball holds the .wasm file and only the files list", () => {
  const files = packed.files.map((f) => f.path).sort();
  const listed = JSON.parse(readFileSync(join(pkgDir, "package.json"), "utf8")).files;
  assert.ok(files.includes(WASM), "the tarball has no .wasm file");
  const allowed = new Set([...listed, "package.json"]);
  assert.deepEqual(files.filter((f) => !allowed.has(f)), [], "file outside the files list");
  assert.deepEqual([...listed].sort(), files.filter((f) => f !== "package.json"));
  console.log(`npm pack files: ${files.join(" ")}`);
});

test("load() with no argument loads the packaged module", async () => {
  const main = join(installed, "fluid-friction.js");
  const ff = await (await import(pathToFileURL(main).href)).load();
  const [re, ed] = [fromBits(record[3]), fromBits(record[4])];
  assert.equal(toBits(ff.f64.colebrook(re, ed)), record[6]);
});

test("the package imports by name and load(bytes) still works", async () => {
  const resolved = run("node", ["--input-type=module", "-e",
    "import('@ricemath/fluid-friction').then(async (m) => { const ff = await m.load();" +
    " process.stdout.write(ff.version); })"], work);
  assert.match(resolved, /^\d+\.\d+\.\d+/);
  const { load } = await import(pathToFileURL(join(installed, "fluid-friction.js")).href);
  const ff = await load(readFileSync(join(installed, WASM)));
  const [re, ed] = [fromBits(record[3]), fromBits(record[4])];
  assert.equal(toBits(ff.f64.colebrook(re, ed)), record[6]);
});
