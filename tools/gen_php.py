"""Make the generated files of the PHP package from the C headers (standard library only).

It writes php/src/declarations.h (the C declarations for FFI::cdef), php/src/Method.php,
php/src/FluidFriction.php, and the two generated parts of php/README.md (the function table and
the reference sections). Use --check to compare the files on disk with the generated text.
"""
import re
import sys
from dataclasses import dataclass
from pathlib import Path

ROOT = Path(__file__).resolve().parent.parent
HEADERS = (
    "capi/include/ricemath_fluid_friction.h",
    "capi/include/ricemath_fluid_friction_uncertain.h",
)
PREFIX = "rm_friction_"
BANNER = "// DO NOT EDIT: made by tools/gen_php.py from the C headers.\n"
TABLE_MARK = ("<!-- BEGIN GENERATED: function table -->", "<!-- END GENERATED: function table -->")
REF_MARK = ("<!-- BEGIN GENERATED: reference -->", "<!-- END GENERATED: reference -->")
HELPERS = {
    "version": ("version", "string", ""),
    "method_count": ("methodCount", "int", ""),
    "laminar_transition_pipe": ("laminarTransitionPipe", "float", ""),
    "method_name": ("methodName", "string", "Method|int $method"),
    "status_kind": ("statusKind", "int", "int $status"),
    "status_input": ("statusInput", "int", "int $status"),
    "status_name": ("statusName", "string", "int $status"),
    "note_text": ("noteText", "string", "int $note"),
}
UNITS = {
    "re": "re (1)", "ed": "ed (1)", "fd": "fd (1)", "l": "l (m)", "d": "d (m)",
    "rho": "rho (kg/m^3)", "v": "v (m/s)", "m": "m (kg/s)", "mu": "mu (Pa s)",
    "roughness": "roughness (m)", "aspect_ratio": "aspect_ratio (1)",
    "radius_ratio": "radius_ratio (1)", "width": "width (m)", "height": "height (m)",
    "inner_radius": "inner_radius (m)", "outer_radius": "outer_radius (m)",
    "volume_flow": "volume_flow (m^3/s)", "density": "density (kg/m^3)",
    "viscosity": "viscosity (Pa s)", "diameter": "diameter (m)", "length": "length (m)",
    "gravity": "gravity (m/s^2)", "method": "method (Method or int)",
}
RESULT_UNITS = {
    "darcy_weisbach": "pressure drop (Pa)",
    "one_phase_dp": "pressure drop (Pa)",
    "rectangular_hydraulic_diameter": "hydraulic diameter (m)",
    "annular_hydraulic_diameter": "hydraulic diameter (m)",
    "rectangular_laminar_product": "friction factor times Reynolds number (1)",
    "annular_laminar_product": "friction factor times Reynolds number (1)",
    "pipe_pressure_drop": "PipePressureDrop record: m/s, 1, 1, 1, Pa, m, Pa/m, W, regime",
}
HELPER_RESULTS = {
    "version": "version text", "method_count": "number of methods (1)",
    "laminar_transition_pipe": "Reynolds number (1)", "method_name": "method name text",
    "status_kind": "error kind code (1)", "status_input": "input position (1)",
    "status_name": "status name text", "note_text": "note text",
}


@dataclass(frozen=True)
class Param:
    """One C parameter."""

    ctype: str
    name: str


@dataclass(frozen=True)
class Func:
    """One C function of the headers."""

    name: str
    ret: str
    params: tuple


def die(message: str) -> None:
    """Stop with a message."""
    raise SystemExit(message)


def strip_comments(text: str) -> str:
    """Return the text without C comments."""
    return re.sub(r"/\*.*?\*/", "", text, flags=re.DOTALL)


def read_headers(root: Path) -> str:
    """Return the text of both headers without comments."""
    return "\n".join(strip_comments((root / h).read_text()) for h in HEADERS)


def parse_params(text: str) -> tuple:
    """Return the parameters of a C parameter list."""
    text = text.strip()
    if text in ("", "void"):
        return ()
    out = []
    for part in text.split(","):
        m = re.fullmatch(r"\s*(.*?)\s*(\w+)\s*", part)
        if m is None:
            message = f"cannot read the C parameter: {part!r}"
            die(message)
            continue
        out.append(Param(m.group(1).replace(" *", "*").replace("* ", "*"), m.group(2)))
    return tuple(out)


def parse_functions(text: str) -> list:
    """Return the functions that the headers declare, in order."""
    pat = re.compile(
        r"^\s*((?:const char \*|int32_t |double ))(" + PREFIX + r"\w+)\(([^)]*)\);", re.MULTILINE
    )
    funcs = [
        Func(m.group(2)[len(PREFIX):], m.group(1).strip().replace(" *", "*"),
             parse_params(re.sub(r"\s+", " ", m.group(3))))
        for m in pat.finditer(text)
    ]
    if not funcs:
        die("no function found in the C headers")
    return funcs


def parse_structs(text: str) -> list:
    """Return the struct typedefs of the headers, each type one time."""
    seen = {}
    for m in re.finditer(r"typedef struct \{(.*?)\} (\w+);", text, flags=re.DOTALL):
        body = re.sub(r"\s+", " ", m.group(1)).strip()
        seen.setdefault(m.group(2), f"typedef struct {{ {body} }} {m.group(2)};")
    return list(seen.values())


def prototype(func: Func) -> str:
    """Return the C prototype of a function."""
    params = ", ".join(f"{p.ctype} {p.name}".replace("* ", "*") if "*" in p.ctype
                       else f"{p.ctype} {p.name}" for p in func.params) or "void"
    star = "" if func.ret.endswith("*") else " "
    return f"{func.ret}{star}{PREFIX}{func.name}({params});"


def declarations(structs: list, funcs: list) -> str:
    """Return the text of php/src/declarations.h."""
    lines = ["/* DO NOT EDIT: made by tools/gen_php.py from the C headers. */", *structs, ""]
    lines.extend(prototype(f) for f in funcs)
    return "\n".join(lines) + "\n"


def camel(name: str) -> str:
    """Return the lower camel case form of a C name."""
    out = ""
    prev = ""
    for i, tok in enumerate(name.split("_")):
        if i == 0:
            out = tok
        elif tok.isdigit():
            out += ("_" if prev[-1:].isdigit() else "") + tok
        else:
            out += tok[:1].upper() + tok[1:]
        prev = tok
    return out


def kind_of(func: Func) -> str:
    """Return how the PHP wrapper treats a function."""
    names = [p.ctype for p in func.params]
    body = names[1:] if names and names[0] == "int32_t" and func.name != "method_name" else names
    if func.name in HELPERS:
        return "helper"
    if body and body[0] in ("const double*", "const float*"):
        return "propagate"
    if len(body) >= 2 and body[-1] == "const char**" and body[-2].startswith("rm_measured_out"):
        return "measured"
    if body and body[-1] in ("double*", "float*"):
        return "value"
    if body and body[-1].startswith("rm_pipe_pressure_drop") and func.ret == "int32_t":
        return "pipe"
    message = f"no PHP form for the C function {func.name}: write one in tools/gen_php.py"
    die(message)
    return ""


def php_params(func: Func, kind: str) -> list:
    """Return the PHP parameter declarations of a function."""
    out = []
    for p in func.params:
        if p.ctype == "int32_t" and p.name == "method":
            out.append("Method|int $method")
        elif p.ctype in ("double", "float") and kind in ("value", "pipe"):
            out.append(f"float ${camel(p.name)}")
        elif p.ctype.startswith("rm_measured") and not p.ctype.startswith("rm_measured_out"):
            out.append(f"Measured ${camel(p.name)}")
    return out


def call_args(func: Func, kind: str) -> list:
    """Return the PHP expressions for the leading C arguments."""
    out = []
    for p in func.params:
        if p.ctype == "int32_t" and p.name == "method":
            out.append("Method::code($method)")
        elif p.ctype in ("double", "float") and kind in ("value", "pipe"):
            out.append(f"${camel(p.name)}")
        elif p.ctype.startswith("rm_measured") and not p.ctype.startswith("rm_measured_out"):
            out.append(f"Library::measured($ffi, '{p.ctype}', ${camel(p.name)})")
    return out


def scalar_type(func: Func) -> str:
    """Return the C scalar type of a function (double or float)."""
    return "float" if func.name.endswith("_f32") or "_f32_" in func.name else "double"


def plain_inputs(funcs: dict, name: str) -> list:
    """Return the real input names of the plain function that a propagate name extends."""
    base = group_of(name)
    plain = funcs.get(base)
    if plain is None:
        message = f"no plain function for {name}"
        die(message)
        return []
    return [p.name for p in plain.params if p.ctype in ("double", "float")]


def wrap(sig: str, head: str, tail: str) -> list:
    """Return a PHP method signature, split when it is long."""
    line = f"    public static function {head}({sig}): {tail}"
    if len(line) <= 98:
        return [line]
    parts = sig.split(", ")
    return [f"    public static function {head}(", *[f"        {p}," for p in parts],
            f"    ): {tail}"]


def emit(func: Func, funcs: dict) -> list:
    """Return the PHP lines of the wrapper method of one function."""
    kind = kind_of(func)
    php = camel(func.name)
    cname = PREFIX + func.name
    args = call_args(func, kind)
    ctype = scalar_type(func)
    pre = "    {"
    if kind == "helper":
        php, ret, sig = HELPERS[func.name]
        body = [f"        return {call_helper(func, cname)};"]
        return [*wrap(sig, php, ret), pre, *body, "    }", ""]
    sig = ", ".join(php_params(func, kind))
    if kind == "value":
        lines = [*wrap(sig, php, "float"), pre, "        $ffi = Library::ffi();",
                 f"        $out = $ffi->new('{ctype}[1]');",
                 f"        Library::check($ffi, $ffi->{cname}({', '.join([*args, '$out'])}));",
                 "        return $out[0];"]
    elif kind == "pipe":
        lines = [*wrap(sig, php, "PipePressureDrop"), pre, "        $ffi = Library::ffi();",
                 f"        $out = $ffi->new('{func.params[-1].ctype.rstrip('*')}[1]');",
                 f"        Library::check($ffi, $ffi->{cname}({', '.join([*args, '$out'])}));",
                 "        return PipePressureDrop::fromRecord($out[0]);"]
    elif kind == "measured":
        outtype = func.params[-2].ctype.rstrip("*")
        lines = [*wrap(sig, php, "UncertainResult"), pre, "        $ffi = Library::ffi();",
                 f"        $out = $ffi->new('{outtype}[1]');",
                 "        $detail = $ffi->new('char*[1]');",
                 f"        $status = $ffi->{cname}({', '.join([*args, '$out', '$detail'])});",
                 "        Library::check($ffi, $status, Library::detail($detail));",
                 "        return Library::measuredResult($out[0]);"]
    else:
        n = len(plain_inputs(funcs, func.name))
        lead = "Method|int $method, " if args else ""
        sig = lead + "array $x, array $stdDev, ?array $correlation = null"
        first = f"{args[0]}, " if args else ""
        lines = [*wrap(sig, php, "UncertainResult"), pre, "        $ffi = Library::ffi();",
                 f"        $b = Library::buffers($ffi, '{ctype}', {n}, $x, $stdDev, $correlation);",
                 f"        $status = $ffi->{cname}({first}$b['x'], $b['sd'], $b['corr'],",
                 "            $b['value'], $b['sdOut'], $b['note'], $b['grad'], $b['detail']);",
                 "        return Library::propagateResult($ffi, $b, $status);"]
    return [*lines, "    }", ""]


def call_helper(func: Func, cname: str) -> str:
    """Return the PHP expression of a helper call."""
    expr = f"Library::ffi()->{cname}("
    if func.name == "method_name":
        return f"Library::text({expr}Method::code($method)))"
    if func.name == "version":
        return f"Library::text({expr}))"
    if func.name in ("status_name", "note_text"):
        return f"Library::text({expr}${'status' if func.name == 'status_name' else 'note'}))"
    if func.name in ("status_kind", "status_input"):
        return f"{expr}$status)"
    return f"{expr})"


def fluid_friction(funcs: list) -> str:
    """Return the text of php/src/FluidFriction.php."""
    by_name = {f.name: f for f in funcs}
    lines = ["<?php", BANNER.rstrip(), "declare(strict_types=1);", "",
             "namespace RiceMath\\FluidFriction;", "",
             "/** Static methods that call the C library (C names in camel case). */",
             "final class FluidFriction", "{", "    private function __construct()",
             "    {", "    }", ""]
    for f in funcs:
        lines.extend(emit(f, by_name))
    lines[-1:] = ["}"]
    return "\n".join(lines) + "\n"


def method_enum(text: str) -> str:
    """Return the text of php/src/Method.php."""
    pairs = re.findall(r"#define RM_FRICTION_METHOD_(\w+) (\d+)", text)
    cases = [(n, v) for n, v in pairs if n != "COUNT"]
    if not cases:
        die("no RM_FRICTION_METHOD_ definition found")
    lines = ["<?php", BANNER.rstrip(), "declare(strict_types=1);", "",
             "namespace RiceMath\\FluidFriction;", "",
             "/** The correlation methods of the library. */", "enum Method: int", "{"]
    lines.extend(f"    case {n.title().replace('_', '')} = {v};" for n, v in cases)
    lines.extend(["", "    /** Return the C code of a method or of an integer. */",
                  "    public static function code(self|int $method): int", "    {",
                  "        return $method instanceof self ? $method->value : $method;",
                  "    }", "}"])
    return "\n".join(lines) + "\n"


def php_signature(func: Func) -> str:
    """Return the PHP signature text of a function for the page."""
    kind = kind_of(func)
    if kind == "helper":
        php, ret, sig = HELPERS[func.name]
        return f"FluidFriction::{php}({sig}): {ret}"
    if kind == "propagate":
        sig = "array $x, array $stdDev, ?array $correlation = null"
        ret = "UncertainResult"
    else:
        sig = ", ".join(php_params(func, kind))
        ret = {"value": "float", "pipe": "PipePressureDrop"}.get(kind, "UncertainResult")
    return f"FluidFriction::{camel(func.name)}({sig}): {ret}"


def group_of(name: str) -> str:
    """Return the base name of a function with its forms removed."""
    for suffix in ("_u", "_f32", "_propagate"):
        name = name.removesuffix(suffix)
    return name.removesuffix("_f32")


def table(funcs: list) -> str:
    """Return the function table of the page."""
    groups = {}
    for f in funcs:
        groups.setdefault(group_of(f.name), []).append(f)
    lines = ["| Function | Inputs (unit) | Result (unit) | All forms |", "|---|---|---|---|"]
    for base, members in groups.items():
        first = members[0]
        if base in HELPERS:
            php, _, sig = HELPERS[base]
            ins = sig.replace("$", "").replace("|", " or ") or "none"
            res = HELPER_RESULTS[base]
            forms = f"`{php}`"
        else:
            plain = next(m for m in members if m.name == base)
            ins = ", ".join(str(UNITS.get(p.name, p.name)) for p in plain.params
                            if p.ctype in ("double", "float", "int32_t"))
            res = RESULT_UNITS.get(base, "friction factor (1)")
            forms = ", ".join(f"`{camel(m.name)}`" for m in members)
        lines.append(f"| `{camel(first.name) if base in HELPERS else camel(base)}` | {ins} | "
                     f"{res} | {forms} |")
    return "\n".join(lines)


def plain_words(root: Path) -> dict:
    """Return the In plain words paragraph of each section of docs/pages/functions.md."""
    words = {}
    name = None
    for line in (root / "docs/pages/functions.md").read_text().split("\n"):
        m = re.match(r"#{3,4} (\w+)", line)
        if m:
            name = m.group(1)
        elif re.match(r"#{1,6} ", line):
            name = None
        elif name and line.startswith("**In plain words:**"):
            words.setdefault(name, line)
    return words


def reference(funcs: list, root: Path) -> str:
    """Return the reference sections of the page."""
    words = plain_words(root)
    out = []
    for f in funcs:
        if "_f32" in f.name or f.name not in words:
            continue
        sig = php_signature(f)
        out.append(f"### {f.name}\n\n{words[f.name]}\n\n**PHP:** `{sig}`. The `float` form "
                   f"is in the table.\n")
    return "\n".join(out)


def replace_region(text: str, marks: tuple, body: str) -> str:
    """Return the text with the lines between two marker comments replaced."""
    begin, end = marks
    i, j = text.find(begin), text.find(end)
    if i < 0 or j < i:
        message = f"php/README.md has no marker pair {begin}"
        die(message)
    return text[:i + len(begin)] + "\n\n" + body + "\n\n" + text[j:]


def generate(root: Path) -> dict:
    """Return the generated text of each file, by path relative to root."""
    text = read_headers(root)
    funcs = parse_functions(text)
    names = {f.name for f in funcs}
    omitted = [f for f in funcs if f.name.endswith(("_ratio", "_i64"))
               and f.name.rsplit("_", 1)[0] in names]
    funcs = [f for f in funcs if f not in omitted]
    for f in funcs:
        kind_of(f)
    readme = (root / "php/README.md").read_text()
    readme = replace_region(readme, TABLE_MARK, table(funcs))
    readme = replace_region(readme, REF_MARK, reference(funcs, root))
    return {
        "php/not-in-this-package.tsv": "".join(
            f"{f.name}\tthe forms of this language come with its own task\n" for f in omitted),
        "php/src/declarations.h": declarations(parse_structs(text), funcs),
        "php/src/Method.php": method_enum(read_raw(root)),
        "php/src/FluidFriction.php": fluid_friction(funcs),
        "php/README.md": readme,
    }


def read_raw(root: Path) -> str:
    """Return the text of both headers with comments."""
    return "\n".join((root / h).read_text() for h in HEADERS)


def main() -> int:
    """Write the generated files, or with --check compare them."""
    check = "--check" in sys.argv[1:]
    stale = []
    for rel, new in generate(ROOT).items():
        path = ROOT / rel
        if not path.exists() or path.read_text() != new:
            stale.append(rel)
            if not check:
                path.parent.mkdir(parents=True, exist_ok=True)
                path.write_text(new)
    if check and stale:
        print("gen_php.py: out of date: " + ", ".join(stale))
        return 1
    return 0


if __name__ == "__main__":
    sys.exit(main())
