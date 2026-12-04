"use strict";
Object.defineProperty(exports, "__esModule", { value: true });
var strict_1 = require("node:assert/strict");
var node_child_process_1 = require("node:child_process");
var node_fs_1 = require("node:fs");
var node_test_1 = require("node:test");
var wasm = process.env.RICEMATH_FF_WASM;
strict_1.default.ok(wasm, "RICEMATH_FF_WASM must name the built wasm module");
var doc = (0, node_fs_1.readFileSync)("docs/excel.md", "utf8");
var marker = "<!-- expected output of excel/examples/example.ts -->";
/** Returns the body of the first fenced block with the given language after `from`. */
function block(lang, from) {
    var open = "```" + lang + "\n";
    var start = doc.indexOf(open, from);
    strict_1.default.ok(start >= 0, "docs/excel.md has no ".concat(lang, " block"));
    var end = doc.indexOf("\n```", start + open.length);
    strict_1.default.ok(end >= 0, "docs/excel.md: unterminated ".concat(lang, " block"));
    return doc.slice(start + open.length, end + 1);
}
function sameLines(label, got, want) {
    var a = got.split("\n");
    var b = want.split("\n");
    for (var i = 0; i < Math.max(a.length, b.length); i++) {
        strict_1.default.equal(a[i], b[i], "".concat(label, ": line ").concat(String(i + 1), " differs"));
    }
}
await (0, node_test_1.test)("the output of the example equals the text block of the document", function () {
    var at = doc.indexOf(marker);
    strict_1.default.ok(at >= 0, "docs/excel.md has no expected-output marker");
    var out = (0, node_child_process_1.execFileSync)(process.execPath, ["--experimental-strip-types", "excel/examples/example.ts", wasm], { encoding: "utf8" });
    sameLines("example output", out, block("text", at + marker.length));
});
await (0, node_test_1.test)("the ts block of the document equals the example source", function () {
    var source = (0, node_fs_1.readFileSync)("excel/examples/example.ts", "utf8");
    sameLines("example source", block("ts", 0), source);
});
await (0, node_test_1.test)("the document names every function id and the namespace", function () {
    var _a;
    var json = JSON.parse((0, node_fs_1.readFileSync)("excel/generated/functions.json", "utf8"));
    strict_1.default.equal(json.functions.length, 38);
    for (var _i = 0, _b = json.functions; _i < _b.length; _i++) {
        var f = _b[_i];
        strict_1.default.ok(doc.includes("`".concat(f.id, "`")), "docs/excel.md does not name ".concat(f.id));
    }
    var manifest = (0, node_fs_1.readFileSync)("excel/manifest.xml", "utf8");
    var ns = (_a = /id="Functions\.Namespace" DefaultValue="([^"]+)"/.exec(manifest)) === null || _a === void 0 ? void 0 : _a[1];
    strict_1.default.ok(ns, "manifest.xml has no namespace");
    strict_1.default.ok(doc.includes(ns), "docs/excel.md does not name the namespace ".concat(ns));
    strict_1.default.ok(!doc.includes("TODO"), "docs/excel.md has a TODO");
});
