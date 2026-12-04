"use strict";
var __spreadArray = (this && this.__spreadArray) || function (to, from, pack) {
    if (pack || arguments.length === 2) for (var i = 0, l = from.length, ar; i < l; i++) {
        if (ar || !(i in from)) {
            if (!ar) ar = Array.prototype.slice.call(from, 0, i);
            ar[i] = from[i];
        }
    }
    return to.concat(ar || Array.prototype.slice.call(from));
};
Object.defineProperty(exports, "__esModule", { value: true });
var strict_1 = require("node:assert/strict");
var node_child_process_1 = require("node:child_process");
var node_fs_1 = require("node:fs");
var node_os_1 = require("node:os");
var node_path_1 = require("node:path");
var node_test_1 = require("node:test");
var root = node_path_1.default.resolve(import.meta.dirname, "../..");
var read = function (file) { return (0, node_fs_1.readFileSync)(node_path_1.default.join(root, "excel", file), "utf8"); };
function run(tool) {
    var args = [];
    for (var _i = 1; _i < arguments.length; _i++) {
        args[_i - 1] = arguments[_i];
    }
    var result = (0, node_child_process_1.spawnSync)(process.execPath, __spreadArray([node_path_1.default.join(root, "excel/tools", tool)], args, true), {
        encoding: "utf8",
    });
    strict_1.default.notEqual(result.status, 0, result.stdout);
    return result.stderr;
}
function copy() {
    var dir = (0, node_fs_1.mkdtempSync)(node_path_1.default.join((0, node_os_1.tmpdir)(), "ff-addin-"));
    for (var _i = 0, _a = [
        "src/functions.ts",
        "generated/functions.json",
        "manifest.xml",
        "package.json",
    ]; _i < _a.length; _i++) {
        var file = _a[_i];
        (0, node_fs_1.mkdirSync)(node_path_1.default.dirname(node_path_1.default.join(dir, "excel", file)), { recursive: true });
        (0, node_fs_1.writeFileSync)(node_path_1.default.join(dir, "excel", file), read(file));
    }
    return dir;
}
await (0, node_test_1.test)("Given changed param text, when metadata is checked, then the function is named", function () {
    var dir = copy();
    var file = node_path_1.default.join(dir, "excel/src/functions.ts");
    (0, node_fs_1.writeFileSync)(file, read("src/functions.ts").replace("@param re Reynolds", "@param re Changed Reynolds"));
    strict_1.default.match(run("gen-functions-json.mjs", "--check", dir), /FRICTION_FACTOR.*line/);
    strict_1.default.equal((0, node_fs_1.readFileSync)(node_path_1.default.join(dir, "excel/generated/functions.json"), "utf8"), read("generated/functions.json"));
});
await (0, node_test_1.test)("Given missing JSDoc text, when generated, then the function is named", function () {
    for (var _i = 0, _a = [
        ["Calculates the Darcy friction factor, using laminar flow below Re = 2040, else Clamond.", ""],
        ["@param re Reynolds number (dimensionless), finite and positive.", "@param re"],
    ]; _i < _a.length; _i++) {
        var replacement = _a[_i];
        var dir = copy();
        (0, node_fs_1.writeFileSync)(node_path_1.default.join(dir, "excel/src/functions.ts"), read("src/functions.ts").replace(replacement[0], replacement[1]));
        strict_1.default.match(run("gen-functions-json.mjs", dir), /FRICTION_FACTOR/);
    }
});
await (0, node_test_1.test)("Given invalid manifest resources or namespace, when checked, then validation fails", function () {
    for (var _i = 0, _a = [
        ["FLUIDFRICTION", "WRONG", /namespace/],
        ["functions.json", "missing.json", /missing/],
        ["</OfficeApp>", "</Wrong>", /tag/],
        ["0.1.0.0", "0.2.0.0", /version/],
    ]; _i < _a.length; _i++) {
        var _b = _a[_i], before = _b[0], after = _b[1], error = _b[2];
        var dir = copy();
        var file = node_path_1.default.join(dir, "excel/manifest.xml");
        (0, node_fs_1.writeFileSync)(file, read("manifest.xml").replace(before, after));
        strict_1.default.match(run("check-manifest.mjs", file), error);
    }
});
await (0, node_test_1.test)("Given metadata, when registration is read, then every one of 38 ids occurs once", function () {
    var metadata = JSON.parse(read("generated/functions.json"));
    var ids = __spreadArray([], read("src/register.ts").matchAll(/^  ([A-Z][A-Z_0-9]+): f\./gm), true).map(function (m) { return m[1]; });
    strict_1.default.equal(metadata.functions.length, 38);
    strict_1.default.deepEqual(ids.sort(), metadata.functions.map(function (fn) { return fn.id; }).sort());
});
await (0, node_test_1.test)("Given Office readiness, when wasm loads, then registration and error mapping work", function () {
    var result = (0, node_child_process_1.spawnSync)(process.execPath, [
        "--experimental-strip-types",
        "--input-type=module",
        "-e",
        "\n    import assert from \"node:assert/strict\";\n    import { readFileSync } from \"node:fs\";\n    const associated = new Map(); let ready, release, finish;\n    const done = new Promise(resolve => { finish = resolve; });\n    globalThis.Office = { onReady(callback) { ready = callback; return Promise.resolve(); } };\n    class OfficeError extends Error { constructor(code, message) { super(message); this.code = code; } }\n    globalThis.CustomFunctions = {\n      Error: OfficeError,\n      ErrorCode: { invalidNumber: \"NUM\", notAvailable: \"NA\", invalidValue: \"VALUE\" },\n      associate(id, fn) { associated.set(id, fn); if (associated.size === 38) finish(); },\n    };\n    globalThis.fetch = url => {\n      assert.equal(url.pathname.split(\"/\").at(-1), \"ricemath_fluid_friction_wasm.wasm\");\n      return new Promise(resolve => { release = () => resolve({ ok: true, arrayBuffer: async () =>\n        readFileSync(process.env.RICEMATH_FF_WASM ?? \"target/wasm/ricemath_fluid_friction_wasm.wasm\") }); });\n    };\n    await import(\"./excel/src/register.ts\");\n    assert.equal(associated.size, 0);\n    ready(); assert.equal(associated.size, 0);\n    release(); await done;\n    assert.equal(associated.get(\"LAMINAR\")(100), 0.64);\n    assert.throws(() => associated.get(\"LAMINAR\")(-1), { code: \"NUM\" });\n    assert.throws(() => associated.get(\"FRICTION_FACTOR_WITH\")(\"bad\", 100, 0), { code: \"VALUE\" });\n  ",
    ], { cwd: root, encoding: "utf8", timeout: 5000 });
    strict_1.default.equal(result.status, 0, result.stderr);
});
await (0, node_test_1.test)("Given the runtime page, when built, then the page and module layout are preserved", function () {
    var out = (0, node_fs_1.mkdtempSync)(node_path_1.default.join((0, node_os_1.tmpdir)(), "ff-dist-"));
    var result = (0, node_child_process_1.spawnSync)(process.execPath, ["excel/tools/build-addin.mjs", out], {
        cwd: root,
        encoding: "utf8",
        timeout: 15000,
    });
    strict_1.default.equal(result.status, 0, result.stderr);
    strict_1.default.equal((0, node_fs_1.readFileSync)(node_path_1.default.join(out, "excel/src/functions.html"), "utf8"), read("src/functions.html"));
    strict_1.default.match((0, node_fs_1.readFileSync)(node_path_1.default.join(out, "excel/src/register.js"), "utf8"), /\.\/functions\.js/);
    for (var _i = 0, _a = [
        "excel/src/functions.json",
        "excel/src/engine.js",
        "excel/src/ricemath_fluid_friction_wasm.wasm",
        "wasm/js/fluid-friction.js",
        "manifest.xml",
    ]; _i < _a.length; _i++) {
        var file = _a[_i];
        strict_1.default.ok((0, node_fs_1.readFileSync)(node_path_1.default.join(out, file)).length > 0, file);
    }
});
