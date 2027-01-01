import assert from "node:assert/strict";
import { readFile } from "node:fs/promises";
import { createInterface } from "node:readline";
import { load, FrictionError } from "../../wasm/js/fluid-friction.js";

const view = new DataView(new ArrayBuffer(8));
function fromBits(hex, precision) {
  assert.match(hex, precision === "f64" ? /^[0-9a-f]{16}$/ : /^[0-9a-f]{8}$/);
  if (precision === "f64") {
    view.setBigUint64(0, BigInt(`0x${hex}`));
    return view.getFloat64(0);
  }
  view.setUint32(0, Number.parseInt(hex, 16));
  return view.getFloat32(0);
}
function bits(value, precision) {
  if (precision === "f64") {
    view.setFloat64(0, value);
    return view.getBigUint64(0).toString(16).padStart(16, "0");
  }
  view.setFloat32(0, value);
  return view.getUint32(0).toString(16).padStart(8, "0");
}

try {
  assert.equal(process.argv.length, 3, "usage: node tools/wasm-replay/replay.mjs <wasm file>");
  const ff = await load(await readFile(process.argv[2]));
  // Generated forms have their own table-example replay in wasm/tests/number_forms.mjs.
  // Only these declared names are excluded from the scalar fixture replay.
  const formsDts = await readFile(new URL("../../wasm/js/number-forms.d.ts", import.meta.url), "utf8");
  const forms = new Set([...formsDts.matchAll(/^  (\w+)\(/gm)].map((m) => m[1]));
  for (const name of forms) assert.equal(typeof ff.f64[name], "function", `${name}: missing number form`);
  const seen = { f64: new Set(), f32: new Set() };
  const differences = [];
  let calls = 0, laminar = 0, lineNumber = 0, end = null;
  for await (const line of createInterface({ input: process.stdin, crlfDelay: Infinity })) {
    lineNumber++;
    const f = line.split("\t");
    const label = f[0] === "P" ? "one_phase_dp" : f[0] === "Q" ? "darcy_weisbach" : f[2] ?? f[0];
    const context = `line ${lineNumber}: ${label} ${f[1] ?? ""}`;
    try {
      assert.equal(end, null, "data after END");
      if (f[0] === "END") {
        assert.equal(f.length, 2, "END fields");
        assert.match(f[1], /^\d+$/);
        end = Number(f[1]);
        continue;
      }
      const [kind, precision] = f;
      assert.ok(precision === "f64" || precision === "f32", "unknown precision");
      if (kind === "U") {
        assert.equal(f.length, 8, "uncertain field count");
        const [family, method] = f[2].split("@");
        const name = family.replace(/_u$/, "");
        const xs = f[3].split(",").map((v) => fromBits(v, precision));
        const sd = f[4].split(",").map((v) => fromBits(v, precision));
        const args = xs.map((value, i) => ({ value, stdDev: sd[i] }));
        if (method) args.unshift(method);
        const result = ff[precision][name](...args);
        assert.equal(bits(result.value, precision), f[5], "uncertain value bits");
        assert.equal(bits(result.stdDev, precision), f[6], "standard deviation bits");
        assert.deepEqual(result.gradient.map((g) => bits(g, precision)), f[7].split(","), "gradient bits");
        seen[precision].add(name);
        calls++;
        continue;
      }
      const lengths = { F: 7, W: 7, P: 10, Q: 9 };
      assert.ok(Object.hasOwn(lengths, kind), "unknown line kind");
      assert.equal(f.length, lengths[kind], "field count");
      const name = kind === "P" ? "one_phase_dp" : kind === "Q" ? "darcy_weisbach"
        : kind === "W" ? "friction_factor_with" : f[2];
      assert.ok(Object.hasOwn(ff[precision], name), "unknown member");
      const inputs = f.slice(kind === "P" || kind === "Q" ? 2 : 3, -2);
      if (kind !== "F") assert.ok(!inputs.includes("-"), "missing input");
      const args = inputs.filter((s) => s !== "-").map((s) => fromBits(s, precision));
      if (kind === "W") args.unshift(f[2]);
      const status = Number(f.at(-2));
      assert.match(f.at(-2), /^\d+$/, "status");
      if (status === 0) fromBits(f.at(-1), precision);
      else assert.equal(f.at(-1), "-", "error value");
      let actualStatus = 0, value;
      try {
        value = ff[precision][name](...args);
        assert.equal(typeof value, "number", "returned value");
      } catch (error) {
        if (!(error instanceof FrictionError)) throw error;
        actualStatus = error.status;
      }
      calls++;
      seen[precision].add(name);
      assert.equal(actualStatus, status, "status differs");
      if (status === 0) {
        assert.equal(bits(value, precision), f.at(-1), "result bits differ");
        if (kind === "F" && name === "laminar" && precision === "f64") {
          assert.ok(Object.is(value, 64 / args[0]), "laminar differs from JavaScript 64 / re");
          laminar++;
        }
      }
    } catch (error) {
      differences.push(`${context}: ${error.message}`);
    }
  }
  if (end === null || end !== calls) differences.push(`END count ${end}, calls ${calls}`);
  for (const precision of ["f64", "f32"]) {
    const names = Object.keys(ff[precision]).filter((name) => precision !== "f64" || !forms.has(name));
    if (names.length !== 43) differences.push(`${precision}: expected 43 members`);
    for (const name of names) {
      // A record result has no single-value replay line; the smoke test and Rust tests compare its bits.
      if (name !== "pipe_pressure_drop" && !seen[precision].has(name)) differences.push(`${precision}.${name}: no call`);
    }
  }
  if (differences.length) {
    console.error(differences.slice(0, 20).join("\n"));
    process.exitCode = 1;
  } else {
    console.log(`wasm replay: ${calls} calls with equal bits (f64 and f32), ${laminar} laminar values equal to 64 / re in JavaScript`);
  }
} catch (error) {
  console.error(`wasm replay: ${error.message}`);
  process.exitCode = 1;
}
