"""Write the Kotlin wrappers, the list of absent functions and the function table of the page.

The tool reads the Java sources in java/src/main/java/com/ricemath/fluidfriction/, the two C
headers of capi/include/ and the plain words of docs/pages/functions.md. It writes:

* kotlin/src/main/kotlin/com/ricemath/fluidfriction/kotlin/FluidFriction.kt
* kotlin/src/main/kotlin/com/ricemath/fluidfriction/kotlin/Types.kt
* kotlin/not-in-this-package.tsv
* the text between the two marker comments of kotlin/README.md

Use `--check` to compare the files on disk with the output; a difference is an error.
Standard library only.
"""
import argparse
import re
import sys
from pathlib import Path
from typing import NamedTuple

ROOT = Path(__file__).resolve().parent.parent
JAVA_DIR = ROOT / "java/src/main/java/com/ricemath/fluidfriction"
KT_DIR = ROOT / "kotlin/src/main/kotlin/com/ricemath/fluidfriction/kotlin"
HEADERS = [
    ROOT / "capi/include/ricemath_fluid_friction.h",
    ROOT / "capi/include/ricemath_fluid_friction_uncertain.h",
]
FUNCTIONS_MD = ROOT / "docs/pages/functions.md"
PAGE = ROOT / "kotlin/README.md"
TSV = ROOT / "kotlin/not-in-this-package.tsv"
BEGIN = "<!-- functions:begin -->"
END = "<!-- functions:end -->"
BANNER = "// DO NOT EDIT: written by tools/gen_kotlin.py from the Java sources.\n"
PACKAGE = "package com.ricemath.fluidfriction.kotlin\n"

KT_TYPES = {
    "double": "Double", "float": "Float", "double[]": "DoubleArray", "float[]": "FloatArray",
    "double[][]": "Array<DoubleArray>?", "float[][]": "Array<FloatArray>?",
    "Measured": "Measured", "UncertainResult": "Uncertain", "Method": "Method",
    "String": "String", "int": "Int",
}
DEFAULTS = {"correlation": "null", "roughness": "0.0"}
SPECIAL = {
    "version": "version", "methodCount": "method_count", "methodName": "method_name",
    "laminarTransitionPipe": "laminar_transition_pipe",
}
SUFFIX = {
    "double": "", "float": "_f32", "Measured": "_u",
    "double[]": "_propagate", "float[]": "_propagate_f32",
}
EXTRA = {
    "version": ("none", "The version text of the C library."),
    "method_count": ("none", "The number of methods, as a whole number."),
    "method_name": ("`method`: a `Method`", "The short text name of the method."),
    "laminar_transition_pipe": (
        "none", "The Reynolds number below which flow in a pipe is laminar, no unit."),
}
REASONS = {
    "status_": "The package turns a status code into an exception; no status code reaches "
               "your code.",
    "pipe_pressure_drop": "It gives a record of several results; use onePhaseDp, "
                          "frictionFactor and darcyWeisbach.",
    "note_text": "The package turns the note of a result into the warnings of the result; "
                 "no note code reaches your code.",
    "_f32_u": "The Java package has no Measured type for float; use the Measured form in "
              "Double, or the Propagate call with float arrays.",
}


class Fn(NamedTuple):
    """One public static method of the Java class."""

    name: str
    ret: str
    params: list
    doc: list
    pdocs: dict
    rdoc: str


def camel_to_snake(name: str) -> str:
    """Return the C name of a Java name, for example swameeJain1976 gives swamee_jain_1976."""
    out = re.sub(r"(?<=[a-z])(?=[A-Z0-9])", "_", name)
    return re.sub(r"(?<=[A-Z])(?=[A-Z][a-z])", "_", out).lower()


def snake_to_camel(name: str) -> str:
    """Return the Java name of a C name, for example swamee_jain_1976 gives swameeJain1976."""
    parts = name.split("_")
    out = parts[0]
    for prev, part in zip(parts, parts[1:], strict=False):
        if part[0].isdigit() and prev[0].isdigit():
            out += "_" + part
        else:
            out += part[0].upper() + part[1:]
    return out


def clean_doc(text: str) -> str:
    """Return Java doc text with the Java tags turned into KDoc text."""
    text = re.sub(r"\{@code ([^}]*)\}", r"`\1`", text)
    return re.sub(r"\{@link ([^}]*)\}", r"[\1]", text)


def parse_doc(raw: str) -> tuple:
    """Return the text lines, the @param texts and the @return text of a Java doc comment."""
    lines = [re.sub(r"^\s*\* ?", "", ln).rstrip() for ln in raw.strip().splitlines()]
    text, pdocs, rdoc = [], {}, ""
    for ln in lines:
        if m := re.match(r"@param (\w+) (.*)", ln):
            pdocs[m.group(1)] = clean_doc(m.group(2))
        elif m := re.match(r"@return (.*)", ln):
            rdoc = clean_doc(m.group(1))
        elif not ln.startswith("@") and not pdocs and not rdoc:
            text.append(clean_doc(ln))
    while text and not text[-1]:
        text.pop()
    return text, pdocs, rdoc


def parse_java(source: str) -> list:
    """Return the public static methods of FluidFriction.java, with their docs."""
    pat = re.compile(r"/\*\*(.*?)\*/\s*public static (\S+) (\w+)\(([^)]*)\) \{", re.DOTALL)
    found = []
    for m in pat.finditer(source):
        params = []
        for part in filter(None, (p.strip() for p in m.group(4).split(","))):
            ptype, pname = part.rsplit(" ", 1)
            params.append((pname, ptype))
        text, pdocs, rdoc = parse_doc(m.group(1))
        found.append(Fn(m.group(3), m.group(2), params, text, pdocs, rdoc))
    return found


def kind_of(fn: Fn) -> str:
    """Return the key of SUFFIX for a method, from its first number input."""
    for _pname, ptype in fn.params:
        if ptype in SUFFIX:
            return ptype
    return ""


def c_name(fn: Fn) -> str:
    """Return the C function that a Java method calls, without the rm_friction_ prefix."""
    if fn.name in SPECIAL:
        return SPECIAL[fn.name]
    base = fn.name.removesuffix("Propagate")
    return camel_to_snake(base) + SUFFIX[kind_of(fn)]


def kt_param(pname: str, ptype: str) -> str:
    """Return one Kotlin parameter with its default value."""
    text = f"{pname}: {KT_TYPES[ptype]}"
    default = DEFAULTS.get(pname)
    if default is None or (pname == "roughness" and ptype not in ("double", "float", "Measured")):
        return text
    if pname == "roughness":
        default = {"double": "0.0", "float": "0.0f", "Measured": "Measured(0.0)"}[ptype]
    return f"{text} = {default}"


def kt_signature(fn: Fn) -> str:
    """Return the Kotlin signature of a method without defaults, for the page."""
    args = ", ".join(f"{n}: {KT_TYPES[t].rstrip('?')}" for n, t in fn.params)
    return f"FluidFriction.{fn.name}({args}): {KT_TYPES[fn.ret]}"


def render_fn(fn: Fn) -> str:
    """Return the Kotlin text of one wrapper function."""
    lines = ["    /**"]
    lines.extend(f"     * {ln}".rstrip() for ln in fn.doc)
    lines.append("     *")
    lines.extend(f"     * @param {n} {fn.pdocs.get(n, 'the input')}" for n, _t in fn.params)
    if fn.rdoc:
        lines.append(f"     * @return {fn.rdoc}")
    lines.append("     * @throws FluidFrictionException when the C library rejects the input "
                 "or has no value")
    lines.append("     */")
    params = ", ".join(kt_param(n, t) for n, t in fn.params)
    args = ", ".join(f"{n}.toJava()" if t == "Measured" else n for n, t in fn.params)
    call = f"JavaFluidFriction.{fn.name}({args})"
    if fn.ret == "UncertainResult":
        call += ".toKotlin()"
    lines.append(f'    @Wraps("rm_friction_{c_name(fn)}")')
    lines.append("    @JvmStatic")
    lines.append(f"    fun {fn.name}({params}): {KT_TYPES[fn.ret]} = {call}")
    return "\n".join(lines)


def render_wrapper(fns: list) -> str:
    """Return the text of FluidFriction.kt."""
    head = (
        f"{BANNER}{PACKAGE}\n"
        "import com.ricemath.fluidfriction.FluidFriction as JavaFluidFriction\n\n"
        "/**\n"
        " * The functions of the library. Each function calls the Java class of the same name\n"
        " * and does no calculation. The `Double`, `Float`, `Measured` and array forms of a\n"
        " * function have the same name.\n"
        " */\n"
        "object FluidFriction {\n"
    )
    return head + "\n\n".join(render_fn(f) for f in fns) + "\n}\n"


TYPES_KT = (
    BANNER + PACKAGE + """
import com.ricemath.fluidfriction.Measured as JavaMeasured
import com.ricemath.fluidfriction.UncertainResult as JavaUncertainResult

/** The reason of an error: see [FluidFrictionException.kind]. */
typealias ErrorKind = com.ricemath.fluidfriction.ErrorKind

/** The exception of a call that the C library rejects. */
typealias FluidFrictionException = com.ricemath.fluidfriction.FluidFrictionException

/** One of the correlations for the friction factor. */
typealias Method = com.ricemath.fluidfriction.Method

/** Names the C function that a wrapper function calls. The coverage test reads it. */
@Target(AnnotationTarget.FUNCTION)
@Retention(AnnotationRetention.RUNTIME)
annotation class Wraps(val cName: String)

/**
 * A measured number.
 *
 * @property value the value
 * @property stdDev the standard deviation, 0 or more, 0 for an exact number
 */
data class Measured(val value: Double, val stdDev: Double = 0.0) {
    internal fun toJava(): JavaMeasured = JavaMeasured(value, stdDev)
}

/**
 * A warning of a call.
 *
 * @property kind the name of the warning, for example near_limit
 * @property input the name of the input that the warning is about, or an empty text
 */
data class Warning(val kind: String, val input: String)

/**
 * The result of a call with measured numbers.
 *
 * @property value the nominal value, NaN when the output is not available
 * @property stdDev the standard deviation, NaN when the output is not available
 * @property gradient the partial derivative of the result for each input
 * @property warnings the warnings of the call
 * @property output the name of the output
 * @property reason why the output is not available, or null
 */
data class Uncertain(
    val value: Double,
    val stdDev: Double,
    val gradient: List<Double>,
    val warnings: List<Warning>,
    val output: String,
    val reason: String?,
) {
    /** True when the output has a value. */
    val available: Boolean get() = reason == null

    /** The warnings as one text, or an empty text when there is none. */
    val note: String
        get() = warnings.joinToString("; ") {
            if (it.input.isEmpty()) it.kind else it.kind + " (" + it.input + ")"
        }
}

internal fun JavaUncertainResult.toKotlin(): Uncertain = Uncertain(
    nominal(),
    deviation(),
    grad().toList(),
    warnings().map { Warning(it.kind(), it.input()) },
    output(),
    reason(),
)
"""
)


def header_names(headers: list) -> list:
    """Return the sorted names of the C functions, without the rm_friction_ prefix."""
    pat = re.compile(r"^[A-Za-z_][\w \*]*?\brm_friction_(\w+)\(", re.MULTILINE)
    names = set()
    for h in headers:
        names.update(pat.findall(h.read_text()))
    return sorted(names)


def reason_for(name: str) -> str:
    """Return the reason that the package has no call for a C function."""
    for key, text in REASONS.items():
        if (key.endswith("_") and name.startswith(key)) or key in name:
            return text
    return "The Java package has no call for it."


def render_tsv(c_names: list, wrapped: set) -> str:
    """Return the text of not-in-this-package.tsv."""
    rows = [f"{n}\t{reason_for(n)}" for n in c_names if n not in wrapped]
    return "".join(r + "\n" for r in rows)


def md_sections(text: str) -> dict:
    """Map each ### name of functions.md to its plain words, inputs and result."""
    found = {}
    for block in re.split(r"^### ", text, flags=re.MULTILINE)[1:]:
        name = block.split("\n", 1)[0].strip().strip("`")
        words = re.search(r"^\*\*In plain words:\*\*.*$", block, re.MULTILINE)
        result = re.search(r"^\*\*Result:\*\* (.*)$", block, re.MULTILINE)
        ins = []
        for m in re.finditer(r"^- `(\w+)`: (.*)$", block.split("**Result:**")[0], re.MULTILINE):
            ins.append((m.group(1), re.split(r" (?:It must|It is|Use |Must )", m.group(2))[0]))
        found[name] = (words.group(0) if words else "", ins, result.group(1) if result else "")
    return found


def table_row(base: str, group: list, sec: tuple) -> str:
    """Return one line of the function table."""
    calls = sorted({f"`{f.name}`" for f in group})
    forms = []
    for f in group:
        k = kind_of(f) or "none"
        forms.append({"double": "Double", "float": "Float", "Measured": "Measured",
                      "double[]": "arrays", "float[]": "float arrays"}.get(k, "none"))
    ins = sec[1]
    inputs = "; ".join(f"`{n}` {t}" for n, t in ins) if ins else EXTRA[base][0]
    result = sec[2] or EXTRA[base][1]
    forms_text = ", ".join(dict.fromkeys(forms))
    return f"| {' '.join(calls)} | {forms_text} | {inputs} | {result} |"


def render_block(fns: list, c_names: list, sections: dict) -> str:
    """Return the text between the marker comments of the page."""
    groups: dict = {}
    for f in fns:
        groups.setdefault(camel_to_snake(f.name.removesuffix("Propagate")), []).append(f)
    out = [BEGIN, "", "| Function | Forms | Inputs, with units | Result, with unit |",
           "|---|---|---|---|"]
    for base, group in groups.items():
        out.append(table_row(base, group, sections.get(base, ("", [], ""))))
    wrapped = {c_name(f) for f in fns}
    absent = [n for n in c_names if n not in wrapped]
    out += ["", "### Functions of the C library that this package does not have", "",
            "| C function | Reason |", "|---|---|"]
    out.extend(f"| `rm_friction_{n}` | {reason_for(n)} |" for n in absent)
    out += ["", "### Each function, with its Kotlin calls", ""]
    done: dict = {}
    for f in fns:
        key = c_name(f)
        key = key.removesuffix("_f32") if kind_of(f) == "float" else key
        key = key.removesuffix("_propagate_f32") + "_propagate" if kind_of(f) == "float[]" else key
        done.setdefault(key, []).append(f)
    for key, group in done.items():
        sec = sections.get(key)
        if sec is None:
            continue
        out += [f"### {key}", "", sec[0], "",
                "**Kotlin:** " + "; ".join(f"`{kt_signature(f)}`" for f in group) + ".", ""]
    out.append(END)
    return "\n".join(out)


def splice(page: str, block: str) -> str:
    """Return the page with the text between the markers replaced."""
    head, _, rest = page.partition(BEGIN)
    _, _, tail = rest.partition(END)
    if not rest:
        message = "kotlin/README.md has no marker comment " + BEGIN
        raise SystemExit(message)
    return head + block + tail


def build() -> dict:
    """Return the text of each generated file, by path."""
    fns = parse_java((JAVA_DIR / "FluidFriction.java").read_text())
    c_names = header_names(HEADERS)
    sections = {k: v for k, v in md_sections(FUNCTIONS_MD.read_text()).items()}
    block = render_block(fns, c_names, sections)
    wrapped = {c_name(f) for f in fns}
    return {
        KT_DIR / "FluidFriction.kt": render_wrapper(fns),
        KT_DIR / "Types.kt": TYPES_KT,
        TSV: render_tsv(c_names, wrapped),
        PAGE: splice(PAGE.read_text(), block),
    }


def main() -> int:
    """Write the files, or with --check compare them with the disk."""
    parser = argparse.ArgumentParser(description=__doc__)
    parser.add_argument("--check", action="store_true", help="fail when a file differs")
    args = parser.parse_args()
    bad = 0
    for path, text in build().items():
        if args.check:
            same = path.exists() and path.read_text() == text
            if not same:
                print(f"gen_kotlin: {path.relative_to(ROOT)} differs from the generator output")
                bad += 1
        else:
            path.parent.mkdir(parents=True, exist_ok=True)
            path.write_text(text)
    return 1 if bad else 0


if __name__ == "__main__":
    sys.exit(main())
