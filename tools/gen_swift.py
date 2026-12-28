"""Write the Swift wrappers, the test table, the absent-function list and the page table.

The tool reads the two C headers of capi/include/ and the plain words of docs/pages/functions.md.
It writes:

* swift/Sources/RiceMathFluidFriction/Functions.swift
* swift/Sources/RiceMathFluidFriction/Types.swift
* swift/tests/RiceMathFluidFrictionTests/Table.swift
* swift/not-in-this-package.tsv
* the text between the two marker comments of swift/README.md

Use `--check` to compare the files on disk with the output; a difference is an error.
Standard library only.
"""
import argparse
import re
import sys
from pathlib import Path
from typing import NamedTuple

ROOT = Path(__file__).resolve().parent.parent
SRC = ROOT / "swift/Sources/RiceMathFluidFriction"
HEADERS = [
    ROOT / "capi/include/ricemath_fluid_friction.h",
    ROOT / "capi/include/ricemath_fluid_friction_uncertain.h",
]
FUNCTIONS_MD = ROOT / "docs/pages/functions.md"
PAGE = ROOT / "swift/README.md"
TSV = ROOT / "swift/not-in-this-package.tsv"
TABLE = ROOT / "swift/tests/RiceMathFluidFrictionTests/Table.swift"
BEGIN = "<!-- functions:begin -->"
END = "<!-- functions:end -->"
BANNER = "// DO NOT EDIT: written by tools/gen_swift.py from the C headers.\n"
F32_U_REASON = (
    "The Measured type holds Double; use the Measured form in Double, "
    "or the Propagate call with Float arrays."
)
SWIFT_TYPES = {"double": "Double", "float": "Float"}


class Proto(NamedTuple):
    """One C function of a header."""

    name: str
    params: list
    kind: str
    f32: bool


def camel(name: str) -> str:
    """Return the Swift name of a C name, for example swamee_jain_1976 gives swameeJain1976."""
    head, *rest = name.split("_")
    return head + "".join(part.capitalize() for part in rest)


def classify(name: str, params: list) -> tuple:
    """Return the kind and the f32 flag of a C function."""
    f32 = "_f32" in name
    if name.endswith("_u"):
        return ("measured_f32" if f32 else "measured"), f32
    if "_propagate" in name:
        return "propagate", f32
    if name in ("pipe_pressure_drop", "pipe_pressure_drop_f32"):
        return "pipe", f32
    if params and params[-1][0].endswith("*") and params[-1][1] == "out":
        return "plain", f32
    return "other", f32


def parse_headers(headers: list) -> list:
    """Return the Proto of each function of the headers, sorted by name."""
    pat = re.compile(r"^[A-Za-z_][\w \*]*?\brm_friction_(\w+)\(([^)]*)\);", re.MULTILINE)
    found = {}
    for header in headers:
        for m in pat.finditer(header.read_text()):
            params = []
            for part in filter(None, (p.strip() for p in m.group(2).split(","))):
                if part == "void":
                    continue
                ctype, _, pname = part.replace("*", "* ").rpartition(" ")
                params.append((ctype.strip().replace("const ", ""), pname))
            kind, f32 = classify(m.group(1), params)
            found[m.group(1)] = Proto(m.group(1), params, kind, f32)
    return [found[k] for k in sorted(found)]


def real_args(proto: Proto) -> list:
    """Return the input parameters of a function, without the output pointers."""
    out = []
    for ctype, pname in proto.params:
        if pname in ("out", "error_detail"):
            break
        out.append((ctype, pname))
    return out


def swift_name(proto: Proto) -> str:
    """Return the Swift name of a function."""
    base = proto.name.removesuffix("_u").removesuffix("_f32")
    base = base.replace("_f32_propagate", "_propagate").replace("_propagate_f32", "_propagate")
    return camel(base)


def key_of(proto: Proto) -> str:
    """Return the name of the page section: the C name without the f32 mark."""
    return proto.name.replace("_f32", "")


def doc_lines(proto: Proto, sections: dict) -> list:
    """Return the doc comment lines of a wrapper."""
    words = sections.get(key_of(proto), ("", [], ""))[0]
    text = words.removeprefix("**In plain words:** ").replace("`", "")
    if not text:
        text = f"Calls the C function rm_friction_{proto.name}."
    return [f"    /// {text}", f"    /// The C function is rm_friction_{proto.name}."]


def labelled(args: list, swift_type: str) -> str:
    """Return the Swift parameter list of a function."""
    parts = []
    for ctype, pname in args:
        parts.append(f"{pname}: Method" if ctype == "int32_t" else f"{pname}: {swift_type}")
    return ", ".join(parts)


def call_args(args: list) -> str:
    """Return the argument list of the C call."""
    return ", ".join(f"{p}.rawValue" if t == "int32_t" else p for t, p in args)


def render_plain(proto: Proto, sections: dict) -> str:
    """Return the Swift text of a plain function."""
    ty = SWIFT_TYPES[real_args(proto)[-1][0] if real_args(proto) else "double"]
    if proto.f32:
        ty = "Float"
    args = real_args(proto)
    lead = ", ".join([*(call_args(args).split(", ") if args else []), "&out"])
    lines = doc_lines(proto, sections)
    lines += [
        f"    public static func {swift_name(proto)}({labelled(args, ty)}) throws -> {ty} {{",
        f"        var out: {ty} = 0",
        f"        try check(rm_friction_{proto.name}({lead}))",
        "        return out",
        "    }",
    ]
    return "\n".join(lines)


def render_measured(proto: Proto, sections: dict) -> str:
    """Return the Swift text of a Measured function."""
    args = real_args(proto)
    conv = ", ".join(f"{p}.c" if t != "int32_t" else f"{p}.rawValue" for t, p in args)
    params = ", ".join(f"{p}: Method" if t == "int32_t" else f"{p}: Measured" for t, p in args)
    lines = doc_lines(proto, sections)
    lines += [
        f"    public static func {swift_name(proto)}({params}) throws -> Uncertain<Double> {{",
        "        var out = rm_measured_out()",
        "        var detail: UnsafePointer<CChar>?",
        f"        let status = rm_friction_{proto.name}({conv}, &out, &detail)",
        "        return try measuredResult(status, out, detail)",
        "    }",
    ]
    return "\n".join(lines)


def render_propagate(proto: Proto, sections: dict) -> str:
    """Return the Swift text of a Propagate function."""
    ty = "Float" if proto.f32 else "Double"
    method = bool(proto.params) and proto.params[0][0] == "int32_t"
    lead = "method: Method, " if method else ""
    pre = "method.rawValue, " if method else ""
    lines = doc_lines(proto, sections)
    lines += [
        (f"    public static func {swift_name(proto)}({lead}x: [{ty}], stdDev: [{ty}], "
         f"correlation: [{ty}]? = nil) throws -> Uncertain<{ty}> {{"),
        "        try propagate(x, stdDev, correlation) { a, b, c, d, e, f, g, h in",
        f"            rm_friction_{proto.name}({pre}a, b, c, d, e, f, g, h)",
        "        }",
        "    }",
    ]
    return "\n".join(lines)


def render_functions(protos: list, sections: dict) -> str:
    """Return the text of Functions.swift."""
    makers = {"plain": render_plain, "measured": render_measured, "propagate": render_propagate}
    body = [makers[p.kind](p, sections) for p in protos if p.kind in makers]
    head = (
        f"{BANNER}import CRiceMathFluidFriction\n\n"
        "/// The functions of the library. Each function calls the C library and does no\n"
        "/// calculation. Each function has a `Double` form and a `Float` form, and most\n"
        "/// also have a `Measured` form and a `Propagate` form.\n"
        "extension FluidFriction {\n"
    )
    return head + "\n\n".join(body) + "\n}\n"


def method_cases(headers: list) -> list:
    """Return the name and the number of each method of the plain header."""
    text = headers[0].read_text()
    pat = r"^#define RM_FRICTION_METHOD_(\w+) (\d+)$"
    return [(n, v) for n, v in re.findall(pat, text, re.MULTILINE) if n != "COUNT"]


def render_types(headers: list) -> str:
    """Return the text of Types.swift."""
    cases = "\n".join(
        f"    case {camel(n.lower())} = {v}" for n, v in method_cases(headers)
    )
    return (BANNER + TYPES_SWIFT).replace("@@METHODS@@", cases)


TYPES_SWIFT = """import CRiceMathFluidFriction

/// The name space of the functions of the library.
public enum FluidFriction {
    /// The version text of the C library.
    public static func version() -> String {
        String(cString: rm_friction_version())
    }

    /// The number of methods that the C library has.
    public static func methodCount() -> Int {
        Int(rm_friction_method_count())
    }

    /// The short text name of a method, for example `moody`.
    public static func methodName(method: Method) -> String {
        String(cString: rm_friction_method_name(method.rawValue))
    }

    /// The Reynolds number below which the flow in a round pipe counts as laminar.
    public static func laminarTransitionPipe() -> Double {
        rm_friction_laminar_transition_pipe()
    }

    /// The whole pipe in one call, in `Double`. The flow is in m^3/s.
    public static func pipePressureDrop(
        volumeFlow: Double, density: Double, viscosity: Double, diameter: Double,
        roughness: Double, length: Double, gravity: Double
    ) throws -> PipePressureDrop<Double> {
        var out = rm_pipe_pressure_drop()
        try check(rm_friction_pipe_pressure_drop(
            volumeFlow, density, viscosity, diameter, roughness, length, gravity, &out))
        return PipePressureDrop(
            velocity: out.velocity, reynolds: out.reynolds,
            relativeRoughness: out.relative_roughness, frictionFactor: out.friction_factor,
            pressureDrop: out.pressure_drop, headLoss: out.head_loss,
            pressureGradient: out.pressure_gradient, pumpingPower: out.pumping_power,
            regime: Regime(rawValue: out.regime) ?? .turbulent)
    }

    /// The whole pipe in one call, in `Float`. The flow is in m^3/s.
    public static func pipePressureDrop(
        volumeFlow: Float, density: Float, viscosity: Float, diameter: Float,
        roughness: Float, length: Float, gravity: Float
    ) throws -> PipePressureDrop<Float> {
        var out = rm_pipe_pressure_drop_f32()
        try check(rm_friction_pipe_pressure_drop_f32(
            volumeFlow, density, viscosity, diameter, roughness, length, gravity, &out))
        return PipePressureDrop(
            velocity: out.velocity, reynolds: out.reynolds,
            relativeRoughness: out.relative_roughness, frictionFactor: out.friction_factor,
            pressureDrop: out.pressure_drop, headLoss: out.head_loss,
            pressureGradient: out.pressure_gradient, pumpingPower: out.pumping_power,
            regime: Regime(rawValue: out.regime) ?? .turbulent)
    }
}

/// One of the correlations for the friction factor.
public enum Method: Int32, Sendable, CaseIterable {
@@METHODS@@
}

/// The flow regime that the whole pipe call reports.
public enum Regime: Int32, Sendable {
    case laminar = 0
    case turbulent = 1
}

/// The result of the whole pipe call.
public struct PipePressureDrop<T: BinaryFloatingPoint & Sendable>: Sendable {
    public let velocity: T
    public let reynolds: T
    public let relativeRoughness: T
    public let frictionFactor: T
    public let pressureDrop: T
    public let headLoss: T
    public let pressureGradient: T
    public let pumpingPower: T
    public let regime: Regime
}

/// The reason of an error.
public enum ErrorKind: Int32, Sendable, CaseIterable {
    case invalidInput = 1
    case noValue = 2
    case nullPointer = 3
    case panic = 4
    case unknownError = 5
    case unknownMethod = 6
    case badStdDev = 7
    case badCorrelation = 8
    case unavailable = 9
}

/// The error that a call throws when the C library rejects the input or has no value.
public struct FluidFrictionError: Error, Sendable, CustomStringConvertible {
    /// The reason.
    public let kind: ErrorKind
    /// The position of the bad input, counted from 0, or nil when no input is named.
    public let inputIndex: Int?
    /// The text name that the C library gives to the status.
    public let kindName: String
    /// The text that names `stdDev`, `correlation` or the bad input, or nil.
    public let detail: String?

    /// A short text for a report.
    public var description: String {
        let at = inputIndex.map { " at input \\($0)" } ?? ""
        return "\\(kindName)\\(at)"
    }
}

/// A number with a standard deviation. Use 0 for an exact number.
public struct Measured: Sendable {
    public var value: Double
    public var stdDev: Double

    public init(_ value: Double, stdDev: Double = 0) {
        self.value = value
        self.stdDev = stdDev
    }

    var c: rm_measured { rm_measured(value: value, std_dev: stdDev) }
}

/// The kind of the note of a result.
public enum NoteKind: Int32, Sendable {
    case nearLimit = 1
    case unavailable = 2
}

/// The result of a call with a standard deviation.
public struct Uncertain<T: BinaryFloatingPoint & Sendable>: Sendable {
    /// The nominal value, NaN when the output is not available.
    public let value: T
    /// The standard deviation, NaN when the output is not available.
    public let stdDev: T
    /// The partial derivative of the result for each input. The Measured calls leave it empty.
    public let gradient: [T]
    /// The note code of the C library, 0 when there is nothing to report.
    public let noteCode: Int32

    /// The kind of the note, or nil when there is no note.
    public var noteKind: NoteKind? { NoteKind(rawValue: noteCode & 255) }

    /// The position of the input that the note is about, or nil.
    public var noteInput: Int? { noteCode >= 256 ? Int(noteCode >> 8) - 1 : nil }

    /// The note as a text, or an empty text when there is no note.
    public var note: String {
        guard noteCode != 0 else { return "" }
        let text = String(cString: rm_friction_note_text(noteCode & 255))
        return noteInput.map { "\\(text) (input \\($0))" } ?? text
    }

    /// True when the output has a value.
    public var available: Bool { noteKind != .unavailable }
}

private func fail(_ status: Int32, _ detail: String?) -> FluidFrictionError {
    let index = rm_friction_status_input(status)
    return FluidFrictionError(
        kind: ErrorKind(rawValue: rm_friction_status_kind(status)) ?? .unknownError,
        inputIndex: index >= 0 ? Int(index) : nil,
        kindName: String(cString: rm_friction_status_name(status)),
        detail: detail)
}

func check(_ status: Int32) throws {
    if status != 0 { throw fail(status, nil) }
}

func measuredResult(
    _ status: Int32, _ out: rm_measured_out, _ detail: UnsafePointer<CChar>?
) throws -> Uncertain<Double> {
    if status != 0 { throw fail(status, detail.map { String(cString: $0) }) }
    return Uncertain(value: out.value, stdDev: out.std_dev, gradient: [], noteCode: out.note)
}

typealias PropagateCall<T> = (
    UnsafePointer<T>, UnsafePointer<T>, UnsafePointer<T>?, UnsafeMutablePointer<T>,
    UnsafeMutablePointer<T>, UnsafeMutablePointer<Int32>, UnsafeMutablePointer<T>?,
    UnsafeMutablePointer<UnsafePointer<CChar>?>
) -> Int32

func propagate<T: BinaryFloatingPoint & Sendable>(
    _ x: [T], _ stdDev: [T], _ correlation: [T]?, _ call: PropagateCall<T>
) throws -> Uncertain<T> {
    let n = x.count
    guard n > 0, stdDev.count == n else {
        throw FluidFrictionError(
            kind: .badStdDev, inputIndex: nil, kindName: "bad_std_dev",
            detail: "x and stdDev must have the same count, 1 or more")
    }
    if let c = correlation, c.count != n * n {
        throw FluidFrictionError(
            kind: .badCorrelation, inputIndex: nil, kindName: "bad_correlation",
            detail: "correlation must have count * count numbers")
    }
    var value: T = 0
    var deviation: T = 0
    var note: Int32 = 0
    var grad = [T](repeating: 0, count: n)
    var detail: UnsafePointer<CChar>?
    let status: Int32 = x.withUnsafeBufferPointer { xp in
        stdDev.withUnsafeBufferPointer { sp in
            grad.withUnsafeMutableBufferPointer { gp in
                if let c = correlation {
                    return c.withUnsafeBufferPointer { cp in
                        call(xp.baseAddress!, sp.baseAddress!, cp.baseAddress, &value,
                             &deviation, &note, gp.baseAddress, &detail)
                    }
                }
                return call(xp.baseAddress!, sp.baseAddress!, nil, &value, &deviation,
                            &note, gp.baseAddress, &detail)
            }
        }
    }
    if status != 0 { throw fail(status, detail.map { String(cString: $0) }) }
    return Uncertain(value: value, stdDev: deviation, gradient: grad, noteCode: note)
}
"""


def render_table(protos: list) -> str:
    """Return the text of Table.swift: closures by C name for the replay tests."""
    rows = {"plain64": [], "plain32": [], "measured": [], "propagate64": []}
    for p in protos:
        args = real_args(p)
        if p.kind == "propagate":
            args = []
        elif p.kind not in ("plain", "measured") or not 0 < len(args) < 3:
            continue
        no_method = p.kind != "propagate" or p.params[0][0] != "int32_t"
        if any(t == "int32_t" for t, _n in args) or not no_method or (p.f32 and p.kind != "plain"):
            continue
        idx = ", ".join(f"{n}: $0[{i}]" for i, (_t, n) in enumerate(args))
        cast = ", ".join(f"{n}: Float($0[{i}])" for i, (_t, n) in enumerate(args))
        mea = ", ".join(f"{n}: Measured($0[{i}])" for i, (_t, n) in enumerate(args))
        call = f"FluidFriction.{swift_name(p)}"
        if p.kind == "plain" and not p.f32:
            rows["plain64"].append(f'            "{p.name}": {{ try {call}({idx}) }},')
        elif p.kind == "plain":
            rows["plain32"].append(
                f'            "{p.name.removesuffix("_f32")}": {{ Double(try {call}({cast})) }},')
        elif p.kind == "measured":
            rows["measured"].append(
                f'            "{p.name.removesuffix("_u")}": {{ try {call}({mea}).value }},')
        else:
            rows["propagate64"].append(
                f'            "{p.name.removesuffix("_propagate")}": {{ x, s in '
                f"try {call}(x: x, stdDev: s) }},")
    head = (
        f"{BANNER}@testable import RiceMathFluidFriction\n\n"
        "typealias Plain = @Sendable ([Double]) throws -> Double\n"
        "typealias Propagated = @Sendable ([Double], [Double]) throws -> Uncertain<Double>\n\n"
        "enum Table {\n"
    )
    out = [head]
    types = {"plain64": "Plain", "plain32": "Plain", "measured": "Plain",
             "propagate64": "Propagated"}
    for name, lines in rows.items():
        out.append(f"    static func {name}() -> [String: {types[name]}] {{\n        [\n")
        out.append("\n".join(lines) + "\n        ]\n    }\n\n")
    out[-1] = out[-1].rstrip("\n") + "\n"
    return "".join(out) + "}\n"


def header_names(protos: list) -> list:
    """Return the sorted C names of the functions."""
    return sorted(p.name for p in protos)


def absent(protos: list) -> list:
    """Return the C names that the package has no call for, with the reason."""
    return [(p.name, F32_U_REASON) for p in protos if p.kind == "measured_f32"]


def render_tsv(protos: list) -> str:
    """Return the text of not-in-this-package.tsv."""
    return "".join(f"{n}\t{r}\n" for n, r in absent(protos))


def md_sections(text: str) -> dict:
    """Map each ### name of functions.md to its plain words, inputs and result."""
    found = {}
    for block in re.split(r"^### ", text, flags=re.MULTILINE)[1:]:
        name = block.split("\n", 1)[0].strip().strip("`")
        words = re.search(r"^\*\*In plain words:\*\*.*$", block, re.MULTILINE)
        result = re.search(r"^\*\*Result:\*\* (.*)$", block, re.MULTILINE)
        bullets = re.finditer(r"^- `(\w+)`: (.*)$", block.split("**Result:**")[0], re.MULTILINE)
        ins = [(m.group(1), re.split(r" (?:It must|It is|Use |Must )", m.group(2))[0])
               for m in bullets]
        found[name] = (words.group(0) if words else "", ins, result.group(1) if result else "")
    return found


HELPER_ROWS = [
    ("`version`", "none", "none", "the version text of the C library, no unit"),
    ("`methodCount`", "none", "none", "the number of methods, no unit"),
    ("`methodName`", "none", "`method`: one `Method`", "the short text name, no unit"),
    ("`laminarTransitionPipe`", "none", "none", "the Reynolds number 2040, no unit"),
]


def table_rows(protos: list, sections: dict) -> list:
    """Return the lines of the function table, one for each function."""
    groups: dict = {}
    for p in protos:
        if p.kind in ("plain", "measured", "propagate", "pipe", "measured_f32"):
            base = key_of(p).removesuffix("_u").removesuffix("_propagate")
            groups.setdefault(base, []).append(p)
    rows = [f"| {a} | {b} | {c} | {d} |" for a, b, c, d in HELPER_ROWS]
    for base, group in groups.items():
        sec = sections.get(base, ("", [], ""))
        forms = ["Double", "Float"]
        if any(p.kind == "measured" for p in group):
            forms.append("Measured")
        if any(p.kind == "propagate" for p in group):
            forms.append("Propagate")
        ins = "; ".join(f"`{n}`: {t.rstrip('.')}" for n, t in sec[1]) or ", ".join(
            f"`{n}`" for _t, n in real_args(group[0]))
        res = sec[2].rstrip(".") or "the result, no unit"
        rows.append(f"| `{camel(base)}` | {', '.join(forms)} | {ins} | {res} |")
    return rows


def render_block(protos: list, sections: dict) -> str:
    """Return the text between the marker comments of the page."""
    out = [BEGIN, "", "| Function | Forms | Inputs, with units | Result, with unit |",
           "|---|---|---|---|", *table_rows(protos, sections)]
    out += ["", "### Functions of the C library that this package does not have", "",
            "| C function | Reason |", "|---|---|"]
    out.extend(f"| `rm_friction_{n}` | {r} |" for n, r in absent(protos))
    out += ["", "### Each function, with its Swift calls", ""]
    wrapped = {key_of(p) for p in protos if p.kind in ("plain", "measured", "propagate", "pipe")}
    for key, sec in sections.items():
        if key in wrapped and sec[0]:
            calls = sorted({f"FluidFriction.{swift_name(p)}" for p in protos
                            if key_of(p) == key and p.kind != "measured_f32"})
            out += [f"### {key}", "", sec[0], "", "**Swift:** " + ", ".join(
                f"`{c}`" for c in calls) + ".", ""]
    left = [k for k in sections if k not in wrapped and k != "name"]
    if left:
        out += ["Not in this language: " + ", ".join(left) + ".", ""]
    out.append(END)
    return "\n".join(out)


def splice(page: str, block: str) -> str:
    """Return the page with the text between the markers replaced."""
    head, _, rest = page.partition(BEGIN)
    _, _, tail = rest.partition(END)
    if not rest:
        message = "swift/README.md has no marker comment " + BEGIN
        raise SystemExit(message)
    return head + block + tail


def build() -> dict:
    """Return the text of each generated file, by path."""
    protos = parse_headers(HEADERS)
    sections = md_sections(FUNCTIONS_MD.read_text())
    return {
        SRC / "Functions.swift": render_functions(protos, sections),
        SRC / "Types.swift": render_types(HEADERS),
        TABLE: render_table(protos),
        TSV: render_tsv(protos),
        PAGE: splice(PAGE.read_text(), render_block(protos, sections)),
    }


def main() -> int:
    """Write the files, or with --check compare them with the disk."""
    parser = argparse.ArgumentParser(description=__doc__)
    parser.add_argument("--check", action="store_true", help="fail when a file differs")
    args = parser.parse_args()
    bad = 0
    for path, text in build().items():
        if args.check:
            if not (path.exists() and path.read_text() == text):
                print(f"gen_swift: {path.relative_to(ROOT)} differs from the generator output")
                bad += 1
        else:
            path.parent.mkdir(parents=True, exist_ok=True)
            path.write_text(text)
    return 1 if bad else 0


if __name__ == "__main__":
    sys.exit(main())
