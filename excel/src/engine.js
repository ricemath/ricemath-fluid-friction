"use strict";
var __extends = (this && this.__extends) || (function () {
    var extendStatics = function (d, b) {
        extendStatics = Object.setPrototypeOf ||
            ({ __proto__: [] } instanceof Array && function (d, b) { d.__proto__ = b; }) ||
            function (d, b) { for (var p in b) if (Object.prototype.hasOwnProperty.call(b, p)) d[p] = b[p]; };
        return extendStatics(d, b);
    };
    return function (d, b) {
        if (typeof b !== "function" && b !== null)
            throw new TypeError("Class extends value " + String(b) + " is not a constructor or null");
        extendStatics(d, b);
        function __() { this.constructor = d; }
        d.prototype = b === null ? Object.create(b) : (__.prototype = b.prototype, new __());
    };
})();
Object.defineProperty(exports, "__esModule", { value: true });
exports.ExcelFunctionError = void 0;
exports.setEngine = setEngine;
exports.engine = engine;
exports.setErrorFactory = setErrorFactory;
exports.call = call;
var fluid_friction_js_1 = require("../../wasm/js/fluid-friction.js");
var ExcelFunctionError = /** @class */ (function (_super) {
    __extends(ExcelFunctionError, _super);
    function ExcelFunctionError(code, message) {
        var _this = _super.call(this, message) || this;
        _this.name = "ExcelFunctionError";
        _this.code = code;
        return _this;
    }
    return ExcelFunctionError;
}(Error));
exports.ExcelFunctionError = ExcelFunctionError;
var loaded;
var errorFactory = function (code, message) {
    return new ExcelFunctionError(code, message);
};
function setEngine(ff) {
    loaded = ff;
}
function engine() {
    if (!loaded)
        throw new Error("engine not loaded");
    return loaded;
}
function setErrorFactory(factory) {
    errorFactory = factory;
}
function call(fn) {
    var _a;
    try {
        return fn();
    }
    catch (error) {
        if (!(error instanceof fluid_friction_js_1.FrictionError))
            throw error;
        var kind = error.status & 255;
        var code = kind === 1 || kind === 2 ? "#NUM!" : "#VALUE!";
        var message = kind === 1
            ? "invalid input ".concat((_a = error.input) !== null && _a !== void 0 ? _a : "unknown")
            : kind === 2
                ? "no value"
                : error.code;
        throw errorFactory(code, message);
    }
}
