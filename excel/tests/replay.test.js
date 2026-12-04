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
var node_fs_1 = require("node:fs");
var node_test_1 = require("node:test");
var fluid_friction_js_1 = require("../../wasm/js/fluid-friction.js");
var engine_ts_1 = require("../src/engine.ts");
var fns = require("../src/functions.ts");
var fixtures_ts_1 = require("./lib/fixtures.ts");
var wasm = process.env.RICEMATH_FF_WASM;
var results = process.env.RICEMATH_FF_RESULTS;
strict_1.default.ok(wasm, "RICEMATH_FF_WASM must name the built wasm module");
strict_1.default.ok(results, "RICEMATH_FF_RESULTS must name the fixture results file");
(0, engine_ts_1.setEngine)(await (0, fluid_friction_js_1.load)((0, node_fs_1.readFileSync)(wasm)));
var table = fns;
var camel = function (name) {
    return name.replace(/_(\w)/g, function (_m, c) { return c.toUpperCase(); });
};
var eps = Math.pow(2, -52);
var str = function (value) { return value.toString(); };
function run(name, args) {
    var _a, _b;
    var fn = table[camel(name)];
    strict_1.default.ok(fn, "no custom function for ".concat(name));
    // von_karman takes only ed; the other one-argument methods take only re.
    if (name === "von_karman")
        return fn((_a = args.at(-1)) !== null && _a !== void 0 ? _a : 0);
    return fn.length === 1 ? fn((_b = args[0]) !== null && _b !== void 0 ? _b : 0) : fn.apply(void 0, args);
}
function report(label, count, diffs) {
    console.log("".concat(label, ": ").concat(str(count), " lines, ").concat(str(diffs.length), " differences"));
    strict_1.default.deepEqual(diffs.slice(0, 10), [], "".concat(label, ": first differences"));
}
function inputNames(l) {
    if (l.kind === "P")
        return ["m", "rho", "mu", "d", "roughness", "l"];
    if (l.kind === "Q")
        return ["fd", "l", "d", "rho", "v"];
    return l.name === "von_karman" && l.kind === "F" ? ["ed"] : ["re", "ed"];
}
function check(l) {
    var _a;
    var label = "line ".concat(str(l.no), " ").concat(l.name);
    try {
        var _b = l.args, _c = _b[0], a = _c === void 0 ? 0 : _c, _d = _b[1], b = _d === void 0 ? 0 : _d;
        var y = l.kind === "W" ? fns.frictionFactorWith(l.name, a, b) : run(l.name, l.args);
        if (l.status !== 0)
            return "".concat(label, ": status ").concat(str(l.status), ", got ").concat(str(y));
        return (0, fixtures_ts_1.toBits)(y) === l.bits ? undefined : "".concat(label, ": bits ").concat((0, fixtures_ts_1.toBits)(y), " != ").concat(l.bits);
    }
    catch (error) {
        var kind = l.status & 255;
        var want = kind === 1 || kind === 2 ? "#NUM!" : "#VALUE!";
        var names = inputNames(l);
        var message = kind === 1
            ? "invalid input ".concat((_a = names[(l.status >> 8) - 1]) !== null && _a !== void 0 ? _a : "unknown")
            : kind === 2
                ? "no value"
                : "unknown_method";
        return l.status !== 0 &&
            error instanceof engine_ts_1.ExcelFunctionError &&
            error.code === want &&
            error.message === message
            ? undefined
            : "".concat(label, ": ").concat(String(error));
    }
}
await (0, node_test_1.test)("every method has a custom function", function () {
    var text = (0, node_fs_1.readFileSync)(new URL("../src/functions.ts", import.meta.url), "utf8");
    var ids = __spreadArray([], text.matchAll(/@customfunction (\w+)/g), true).map(function (m) { return m[1]; });
    var want = __spreadArray(__spreadArray([], fluid_friction_js_1.METHODS.map(function (m) { return m.toUpperCase(); }), true), [
        "FRICTION_FACTOR",
        "FRICTION_FACTOR_WITH",
        "DARCY_WEISBACH",
        "ONE_PHASE_DP",
    ], false);
    var missing = want.filter(function (id) { return !ids.includes(id); });
    strict_1.default.deepEqual(missing, [], "methods without a custom function: ".concat(missing.join(" ")));
    strict_1.default.deepEqual(__spreadArray([], ids, true).sort(), __spreadArray([], want, true).sort());
    strict_1.default.equal(Object.keys(fns).length, ids.length, "one tag per exported function");
});
await (0, node_test_1.test)("equal bits", function () {
    var _a;
    var lines = (0, fixtures_ts_1.readResults)(results);
    strict_1.default.ok(lines.length > 0, "no f64 lines");
    for (var _i = 0, _b = lines.filter(function (l) { return l.kind === "F"; }); _i < _b.length; _i++) {
        var l = _b[_i];
        strict_1.default.equal(l.args.length, (_a = table[camel(l.name)]) === null || _a === void 0 ? void 0 : _a.length, "line ".concat(str(l.no), " ").concat(l.name, ": arity"));
    }
    var found = lines.map(check);
    report("equal bits", lines.length, found.filter(function (d) { return d !== undefined; }));
});
await (0, node_test_1.test)("routes: friction.tsv through route O", function () {
    var diffs = [];
    var rows = (0, fixtures_ts_1.readFixture)(new URL("../../tests/fixtures/friction.tsv", import.meta.url));
    for (var _i = 0, rows_1 = rows; _i < rows_1.length; _i++) {
        var _a = rows_1[_i], no = _a.no, f = _a.f;
        var _b = f[0], name_1 = _b === void 0 ? "" : _b, _c = f[1], re = _c === void 0 ? "" : _c, _d = f[2], ed = _d === void 0 ? "" : _d;
        var _e = [f[4], f[7]], _f = _e[0], o = _f === void 0 ? "" : _f, _g = _e[1], k = _g === void 0 ? "" : _g;
        var label = "line ".concat(str(no), " ").concat(name_1);
        try {
            var y = run(name_1, [Number(re), Number(ed)]);
            var bound = Number(k) * eps * Math.abs(Number(o));
            if (o === "-")
                diffs.push("".concat(label, ": expected error, got ").concat(str(y)));
            else if (!(Math.abs(y - Number(o)) <= bound))
                diffs.push("".concat(label, ": ").concat(str(y), " vs ").concat(o));
        }
        catch (error) {
            if (o !== "-")
                diffs.push("".concat(label, ": ").concat(String(error)));
        }
    }
    strict_1.default.equal(rows.length, 4472);
    report("friction.tsv", rows.length, diffs);
});
await (0, node_test_1.test)("routes: pressure.tsv through route O", function () {
    var diffs = [];
    var rows = (0, fixtures_ts_1.readFixture)(new URL("../../tests/fixtures/pressure.tsv", import.meta.url));
    for (var _i = 0, rows_2 = rows; _i < rows_2.length; _i++) {
        var _a = rows_2[_i], no = _a.no, f = _a.f;
        var n = f.map(Number);
        var _b = n[0], m = _b === void 0 ? 0 : _b, _c = n[1], rho = _c === void 0 ? 0 : _c, _d = n[2], mu = _d === void 0 ? 0 : _d, _e = n[3], d = _e === void 0 ? 0 : _e, _f = n[4], rough = _f === void 0 ? 0 : _f, _g = n[5], l = _g === void 0 ? 0 : _g;
        var _h = [n[9], n[12]], _j = _h[0], dp = _j === void 0 ? 0 : _j, _k = _h[1], k = _k === void 0 ? 0 : _k;
        var y = fns.onePhaseDp(m, rho, mu, d, rough, l);
        if (!(Math.abs(y - dp) <= k * eps * Math.abs(dp)))
            diffs.push("line ".concat(str(no), " one_phase_dp: ").concat(str(y), " vs ").concat(str(dp)));
    }
    strict_1.default.equal(rows.length, 129);
    report("pressure.tsv", rows.length, diffs);
});
