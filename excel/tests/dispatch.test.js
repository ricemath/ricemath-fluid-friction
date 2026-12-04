"use strict";
Object.defineProperty(exports, "__esModule", { value: true });
var strict_1 = require("node:assert/strict");
var node_fs_1 = require("node:fs");
var node_test_1 = require("node:test");
var fluid_friction_js_1 = require("../../wasm/js/fluid-friction.js");
var engine_ts_1 = require("../src/engine.ts");
var functions_ts_1 = require("../src/functions.ts");
var source = process.env.RICEMATH_FF_WASM;
strict_1.default.ok(source, "RICEMATH_FF_WASM must name the built wasm module");
var ff = await (0, fluid_friction_js_1.load)((0, node_fs_1.readFileSync)(source));
await (0, node_test_1.test)("Given no engine, when accessed, then a plain unloaded error is thrown", function () {
    strict_1.default.throws(engine_ts_1.engine, { constructor: Error, message: "engine not loaded" });
    (0, engine_ts_1.setEngine)(ff);
});
await (0, node_test_1.test)("Given wasm, when Excel functions run, then f64 results have equal bits", function () {
    strict_1.default.equal((0, functions_ts_1.frictionFactor)(1e5, 1e-4), ff.f64.friction_factor(1e5, 1e-4));
    for (var _i = 0, METHODS_1 = fluid_friction_js_1.METHODS; _i < METHODS_1.length; _i++) {
        var method = METHODS_1[_i];
        strict_1.default.equal((0, functions_ts_1.frictionFactorWith)(method.toUpperCase(), 1e5, 1e-4), ff.f64.friction_factor_with(method, 1e5, 1e-4));
    }
    strict_1.default.equal((0, functions_ts_1.frictionFactorWith)("Colebrook", 1e5, 1e-4), (0, functions_ts_1.frictionFactorWith)("colebrook", 1e5, 1e-4));
    strict_1.default.equal((0, functions_ts_1.darcyWeisbach)(0.02, 10, 0.1, 1000, 2), ff.f64.darcy_weisbach(0.02, 10, 0.1, 1000, 2));
    strict_1.default.equal((0, functions_ts_1.onePhaseDp)(1, 1000, 0.001, 0.1, 1e-5, 10), ff.f64.one_phase_dp(1, 1000, 0.001, 0.1, 1e-5, 10));
});
await (0, node_test_1.test)("Given bad inputs, when dispatched, then Excel errors name the failure", function () {
    strict_1.default.throws(function () { return (0, functions_ts_1.frictionFactor)(-1, 0); }, { code: "#NUM!", message: "invalid input re" });
    strict_1.default.throws(function () { return (0, functions_ts_1.frictionFactor)(1e5, -1); }, { code: "#NUM!", message: "invalid input ed" });
    strict_1.default.throws(function () { return (0, functions_ts_1.frictionFactorWith)("nope", 1e5, 0); }, { code: "#VALUE!" });
    strict_1.default.throws(function () { return (0, functions_ts_1.darcyWeisbach)(0.02, 10, 0, 1000, 2); }, {
        code: "#NUM!",
        message: "invalid input d",
    });
    strict_1.default.throws(function () { return (0, functions_ts_1.darcyWeisbach)(0.02, 10, 0.1, 1000, 0); }, {
        code: "#NUM!",
        message: "no value",
    });
});
await (0, node_test_1.test)("Given wrapper errors, when mapped, then codes and other errors survive", function () {
    var _loop_1 = function (status_1, code, expected, message) {
        strict_1.default.throws(function () {
            return (0, engine_ts_1.call)(function () {
                throw new fluid_friction_js_1.FrictionError(status_1, code, null);
            });
        }, { constructor: engine_ts_1.ExcelFunctionError, code: expected, message: message });
    };
    for (var _i = 0, _a = [
        [2, "no_value", "#NUM!", "no value"],
        [6, "unknown_method", "#VALUE!", "unknown_method"],
        [4, "panic", "#VALUE!", "panic"],
        [3, "null_pointer", "#VALUE!", "null_pointer"],
        [5, "unknown_error", "#VALUE!", "unknown_error"],
    ]; _i < _a.length; _i++) {
        var _b = _a[_i], status_1 = _b[0], code = _b[1], expected = _b[2], message = _b[3];
        _loop_1(status_1, code, expected, message);
    }
    var original = new Error("unchanged");
    strict_1.default.throws(function () {
        return (0, engine_ts_1.call)(function () {
            throw original;
        });
    }, function (error) { return error === original; });
    strict_1.default.equal((0, engine_ts_1.call)(function () { return 42; }), 42);
    (0, engine_ts_1.setErrorFactory)(function (code, message) { return new TypeError("".concat(code, ": ").concat(message)); });
    strict_1.default.throws(function () { return (0, functions_ts_1.frictionFactor)(-1, 0); }, {
        constructor: TypeError,
        message: "#NUM!: invalid input re",
    });
    (0, engine_ts_1.setErrorFactory)(function (code, message) { return new engine_ts_1.ExcelFunctionError(code, message); });
});
