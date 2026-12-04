"use strict";
Object.defineProperty(exports, "__esModule", { value: true });
exports.fromBits = fromBits;
exports.toBits = toBits;
exports.readResults = readResults;
exports.readFixture = readFixture;
var node_fs_1 = require("node:fs");
var view = new DataView(new ArrayBuffer(8));
function fromBits(hex) {
    view.setBigUint64(0, BigInt("0x".concat(hex)));
    return view.getFloat64(0);
}
function toBits(value) {
    view.setFloat64(0, value);
    return view.getBigUint64(0).toString(16).padStart(16, "0");
}
/** Reads the f64 F, W, P and Q lines of the native results file. */
function readResults(path) {
    var lines = [];
    (0, node_fs_1.readFileSync)(path, "utf8")
        .split("\n")
        .forEach(function (text, index) {
        var _a, _b, _c;
        var f = text.split("\t");
        var kind = (_a = f[0]) !== null && _a !== void 0 ? _a : "";
        if (f[1] !== "f64" || !["F", "W", "P", "Q"].includes(kind))
            return;
        var first = kind === "F" || kind === "W" ? 3 : 2;
        var name = kind === "P" ? "one_phase_dp" : kind === "Q" ? "darcy_weisbach" : ((_b = f[2]) !== null && _b !== void 0 ? _b : "");
        lines.push({
            no: index + 1,
            kind: kind,
            name: name,
            args: f
                .slice(first, -2)
                .filter(function (s) { return s !== "-"; })
                .map(fromBits),
            status: Number(f.at(-2)),
            bits: (_c = f.at(-1)) !== null && _c !== void 0 ? _c : "",
        });
    });
    return lines;
}
/** Reads a fixture file: `#` lines skipped, the header dropped, tab fields; `-` stays text. */
function readFixture(path) {
    return (0, node_fs_1.readFileSync)(path, "utf8")
        .split("\n")
        .map(function (text, index) { return ({ no: index + 1, f: text.split("\t") }); })
        .filter(function (_a) {
        var _b;
        var f = _a.f;
        return f.length > 1 && !((_b = f[0]) !== null && _b !== void 0 ? _b : "").startsWith("#");
    })
        .slice(1);
}
