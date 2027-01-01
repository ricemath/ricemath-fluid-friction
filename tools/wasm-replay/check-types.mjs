import assert from "node:assert/strict";
import { readFile } from "node:fs/promises";

const wrapperUrl = new URL("../../wasm/js/fluid-friction.js", import.meta.url);
const read = (path) => readFile(new URL(path, import.meta.url), "utf8");
const sorted = (names) => [...new Set(names)].sort();
function equalNames(actual, expected, label) {
  const missing = expected.filter((name) => !actual.includes(name));
  const extra = actual.filter((name) => !expected.includes(name));
  assert.deepEqual(sorted(actual), sorted(expected),
    `${label}: missing [${missing.join(", ")}]; extra [${extra.join(", ")}]`);
}
function block(source, pattern, label) {
  const match = source.match(pattern);
  assert.ok(match, `${label}: declaration not found`);
  return match[1];
}
function members(source, name) {
  const body = block(source, new RegExp(`^export interface ${name} \\{([\\s\\S]*?)^\\}`, "m"), name);
  return [...body.matchAll(/^\s*([A-Za-z_$][\w$]*)\s*(?:\(|:)/gm)].map((m) => m[1]);
}

try {
  assert.equal(process.argv.length, 3, "usage: node tools/wasm-replay/check-types.mjs <wasm file>");
  const js = await read("../../wasm/js/fluid-friction.js");
  const dts = await read("../../wasm/js/fluid-friction.d.ts");
  const formsDts = await read("../../wasm/js/number-forms.d.ts");
  assert.ok(!/^export\s+(?:\{|default\b)/m.test(js),
    "wrapper: export { and export default are unsupported");
  const values = [...js.matchAll(/^export\s+(?:async\s+)?(?:function|const|let|class)\s+([A-Za-z_$][\w$]*)/gm)]
    .map((m) => m[1]);
  const wrapper = await import(wrapperUrl);
  equalNames(values, Object.keys(wrapper), "wrapper value exports");
  const declarations = [...dts.matchAll(/^export\s+(?:declare\s+)?(function|const|let|class|interface|type)\s+([A-Za-z_$][\w$]*)/gm)];
  equalNames(declarations.filter((m) => ["function", "const", "let", "class"].includes(m[1]))
    .map((m) => m[2]), values, "value declarations");
  const ff = await wrapper.load(await readFile(process.argv[2]));
  const functions = members(dts, "Functions");
  const forms = members(formsDts, "NumberForms");
  assert.equal(new Set(forms).size, forms.length, "NumberForms must not repeat a member");
  assert.ok(forms.length > 0, "NumberForms must declare the generated forms");
  equalNames([...functions, ...forms], Object.keys(ff.f64), "Functions & NumberForms / f64");
  equalNames(functions, Object.keys(ff.f32), "Functions / f32");
  assert.equal(new Set(functions).size, 43, "Functions must declare 43 members");
  equalNames(members(dts, "FluidFriction"), Object.keys(ff), "FluidFriction");
  const methodBody = block(dts, /^export type MethodName\s*=([^;]+);/m, "MethodName");
  const methods = [...methodBody.matchAll(/"([^"]+)"/g)].map((m) => m[1]);
  equalNames(methods, wrapper.METHODS, "MethodName");
  assert.equal(methods.length, 34, "MethodName must declare 34 names");
  const pkg = JSON.parse(await read("../../wasm/js/package.json"));
  assert.ok(!Object.hasOwn(pkg, "private"), "package must have no private field (npm package)");
  assert.equal(pkg.publishConfig?.access, "public", "package.publishConfig.access must be public");
  assert.ok(pkg.files?.includes("ricemath_fluid_friction_wasm.wasm"), "package.files must list the .wasm file");
  assert.equal(pkg.name, "@ricemath/fluid-friction", "package.name mismatch");
  assert.equal(pkg.type, "module", "package.type must be module");
  assert.ok(!Object.hasOwn(pkg, "dependencies"), "package must have no dependencies field");
  console.log(`types check: ${values.length} exports, ${declarations.length} declarations, ${new Set(functions).size} plain members and ${forms.length} number forms match`);
} catch (error) {
  console.error(`types check: ${error.message}`);
  process.exitCode = 1;
}
