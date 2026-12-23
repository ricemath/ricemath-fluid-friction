#!/usr/bin/env python3
"""Writes the measured (_u, _f32_u) C declarations and Rust export list from the propagate list.

Reads the propagate_exports! table of capi/src/uncertain.rs and rewrites the blocks between the
GENERATED markers in capi/include/ricemath_fluid_friction_uncertain.h and capi/src/measured.rs.
Run with --check to fail when a file is out of date.
"""
import re
import sys

ROOT = __file__.rsplit("/tools/", 1)[0]
SRC = ROOT + "/capi/src/uncertain.rs"
HDR = ROOT + "/capi/include/ricemath_fluid_friction_uncertain.h"
RS = ROOT + "/capi/src/measured.rs"
BEGIN, END = "GENERATED-MEASURED-BEGIN", "GENERATED-MEASURED-END"

ENTRY = re.compile(r"rm_friction_(\w+?)_propagate,\s*\w+,\s*\[([^\]]*)\],")


def entries():
    text = open(SRC).read()
    out = []
    for m in ENTRY.finditer(text):
        args = re.findall(r'"(\w+)"', m.group(2))
        out.append((m.group(1), args))
    out.append(("friction_factor_with", ["re", "ed"]))
    return out


def header_block(es):
    lines = []
    for name, args in es:
        for suffix, ty in (("", "rm_measured"), ("_f32", "rm_measured_f32")):
            outty = "rm_measured_out" + suffix
            fn = f"rm_friction_{name}{suffix}_u"
            params = ["int32_t method"] if name == "friction_factor_with" else []
            params += [f"{ty} {a}" for a in args]
            params += [f"{outty} *out", "const char **error_detail"]
            lines.append(f"int32_t {fn}({', '.join(params)});")
    return "\n".join(lines)


def rust_block(es):
    lines = []
    for name, args in es:
        if name == "friction_factor_with":
            continue
        a = ", ".join(args)
        lines.append(
            f"    rm_friction_{name}_u, rm_friction_{name}_f32_u, "
            f"rm_friction_{name}_propagate, rm_friction_{name}_propagate_f32, [{a}];"
        )
    return "\n".join(lines)


def splice(path, block, comment):
    text = open(path).read()
    b = comment[0] + BEGIN + comment[1]
    e = comment[0] + END + comment[1]
    pat = re.compile(re.escape(b) + r".*?" + re.escape(e), re.S)
    if not pat.search(text):
        sys.exit(f"markers missing in {path}")
    return pat.sub(lambda _m: b + "\n" + block + "\n" + e, text)


def main():
    es = entries()
    outs = {
        HDR: splice(HDR, header_block(es), ("/* ", " */")),
        RS: splice(RS, rust_block(es), ("// ", "")),
    }
    for path, text in outs.items():
        if "--check" in sys.argv:
            if open(path).read() != text:
                sys.exit(f"{path} is out of date; run tools/capi/gen_measured.py")
        else:
            open(path, "w").write(text)


main()
