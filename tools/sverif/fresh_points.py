"""Generate independent SVERIF samples; run from the repository root."""

import argparse
import datetime as dt
import importlib
import math
import struct
import subprocess
import sys
from collections.abc import Callable
from functools import partial
from pathlib import Path
from types import ModuleType
from typing import Any


def fluids_value(
    ff: ModuleType | None, name: str, signature: str, re: float | None, ed: float | None
) -> str:
    """Return a float64 upstream reference, or an explicit missing marker."""
    if ff is None:
        return "-"
    try:
        call = getattr(ff, name)
        value = call(ed) if signature == "ed" else call(re) if signature == "re" else call(re, ed)
        return format(value, ".17g") if math.isfinite(value) and value > 0 else "-"
    except (ValueError, ZeroDivisionError, OverflowError, TypeError):
        # TypeError: upstream math.log received a complex value outside its domain.
        return "-"


def oracle_value(
    fn: Callable[..., Any], backend: object, mp: ModuleType, re: float | None, ed: float | None
) -> str:
    """Evaluate the oracle after rounding inputs, with explicit domain failures."""
    try:
        value = fn(backend, mp.mpf(re or 1), mp.mpf(0 if ed is None else ed))
        return ( format(float(value), ".17g")
            if value is not None and mp.isfinite(value) and value > 0 else "-" )
    except (ValueError, ZeroDivisionError, TypeError):
        return "-"


def pressure_points(
    lines: list[str], formulas: ModuleType, mp: ModuleType, ff: ModuleType | None
) -> None:
    """Append fresh pressure values from independently composed SI formulas."""
    generator = importlib.import_module("gen_fixtures")
    for kind in ("f64", "f32"):
        convert = float if kind == "f64" else lambda x: struct.unpack("f", struct.pack("f", x))[0]
        for flow in (0.000137, 0.0173, 1.731, 13.73, 37.13):
            p = tuple(convert(x) for x in (flow, 997.25, 0.00113, 0.137, 0.000031, 7.25))
            v, _, fd, dp = generator.dp_formula(formulas.MP, tuple(mp.mpf(x) for x in p))
            dw = tuple(convert(float(x)) for x in (fd, p[5], p[3], p[1], v))
            expected = mp.mpf(dw[0]) * dw[1] / dw[2] * dw[3] * dw[4] * dw[4] / 2
            for name, inputs, value in (("one_phase_dp", p, dp), ("darcy_weisbach", dw, expected)):
                x = "-"
                if ff is not None:
                    # Darcy-Weisbach has no standalone fluids entry: compose in float64.
                    xv = (ff.one_phase_dP(*p[:5], L=p[5]) if name == "one_phase_dp"
                          else dw[0] * dw[1] / dw[2] * dw[3] * dw[4] * dw[4] / 2)
                    x = format(xv, ".17g")
                lines.append( "\t".join( [ name, kind, ",".join(map(repr, inputs)), "-",
                            format(float(value), ".17g"), x ] ) )


def sample_points(name: str, signature: str, bounds: tuple | None) -> list[tuple[float, float]]:
    """Choose interior, range-neighbor and regime samples deterministically."""
    lo, hi, elo, ehi = bounds or (4e3, 1e8, 0.0, 0.05)
    points = [ (73123.25, 0.000237), ((lo or 7312.5) * 1.00031, 0.000237),
        ((hi or 7.31e8) * 0.99969, 0.000237), (82731.5, max(elo or 0, 1e-9) * 1.0031),
        (82731.5, (ehi or 0.031) * 0.99969),
        (2039.75 if name == "friction_factor" else 2040.25, 0.000237) ]
    if name == "tsal_1989":
        threshold = 68 / ((0.018 / 0.11) ** 4 - 0.000237)
        points[-2:] = [ (threshold * 0.9999, 0.000237), (threshold * 1.0001, 0.000237) ]
    if signature == "ed":
        points = [(1.0, e) for e in (0.000237, 1e-9, 0.0499845, 0.00371, 0.0000371, 0.01731)]
    if signature == "re":
        points[3] = (93731.75, 0.0)
    return points


def adjacent(value: float, kind: str, direction: int) -> float:
    """Return the exact adjacent value of a nonnegative input in its own type."""
    if kind == "f64":
        return math.nextafter(value, math.inf if direction > 0 else -math.inf)
    bits = struct.unpack("I", struct.pack("f", value))[0]
    if bits == 0 and direction < 0:
        return -struct.unpack("f", struct.pack("I", 1))[0]
    return struct.unpack("f", struct.pack("I", bits + direction))[0]


def boundary_rows(formulas: ModuleType, mp: ModuleType, ff: ModuleType | None) -> list[str]:
    """Evaluate exact range neighbors; negative roughness is an input error."""
    rows = ["function\tkind\tre\ted\to\tx\taxis\tbound\tside\tfloat_underflow"]
    for kind in ("f64", "f32"):
        cast = float if kind == "f64" else lambda x: struct.unpack("f", struct.pack("f", x))[0]
        for name, fn, upstream, signature, bounds, _, _ in formulas.FUNCTIONS:
            for index, bound in enumerate(bounds or ()):
                if bound is None:
                    continue
                at = cast(bound)
                for side in (-1, 0, 1):
                    value = adjacent(at, kind, side) if side else at
                    re, ed = cast(82731.5), cast(0.000237)
                    if index < 2:
                        re = value
                    else:
                        ed = value
                    o = "invalid" if ed < 0 else oracle_value(fn, formulas.MP, mp, re, ed)
                    x = fluids_value(ff, upstream, signature, re, ed)
                    underflow = name == "von_karman" and ed > 0 and cast(ed / cast(3.7)) == 0
                    rows.append("\t".join(map(str, (name, kind, re, ed, o, x,
                                                   index, at, side, int(underflow)))))
    return rows


def derivations(formulas: ModuleType, mp: ModuleType) -> list[str]:
    """Independently verify Lambert W, tolerance rounding, and fresh P bands."""
    rows = ["function\tkind\tre\ted\to\tc\tk\tband"]
    generator = importlib.import_module("gen_fixtures")
    for kind in ("f64", "f32"):
        backend = formulas.F64 if kind == "f64" else formulas.F32
        eps = 2 ** (-52 if kind == "f64" else -23)
        for name, fn, _, signature, _, _, evaluable in formulas.FUNCTIONS:
            if signature != "re_ed" or not evaluable:
                continue
            samples = []
            for re0 in (17321.5, 87321.5, 873215.0):
                re, ed = float(backend.v(re0)), float(backend.v(0.000237))
                o = fn(formulas.MP, mp.mpf(re), mp.mpf(ed))
                fv = float(fn(backend, backend.v(re), backend.v(ed)))
                c = formulas.colebrook_mp(re, ed, 60)
                samples.append((re, ed, o, fv, c))
            error = max(float(abs(mp.mpf(fv) - o) / (eps * o)) for _, _, o, fv, _ in samples)
            k = max(16, 2 ** math.ceil(math.log2(max(1, 4 * error))))
            assert k == max(16, generator.pow2ceil(4 * error))
            gap = max(float(abs(o - c) / c) for _, _, o, _, c in samples) * 1.1
            exponent = math.floor(math.log10(gap)) - 1
            band = math.ceil(gap / 10 ** exponent) * 10 ** exponent
            assert band == generator.round_up_2(gap)
            for re, ed, o, _, c in samples:
                rows.append("\t".join(map(str, (name, kind, re, ed, float(o), float(c), k, band))))
    for kind in ("f64", "f32"):
        cast = float if kind == "f64" else lambda x: struct.unpack("f", struct.pack("f", x))[0]
        for re0, ed0 in ((87321.5, 0.0), (1.731e20, 0.000237)):
            re, ed = mp.mpf(cast(re0)), mp.mpf(cast(ed0))
            # Extra precision protects subtraction of nearly equal large arguments.
            with mp.workdps(100):
                c = mp.log(10) / 2
                a = c * ed * re / mp.mpf("9.287")
                w = mp.lambertw(c * re / mp.mpf("2.51") * mp.exp(a))
                closed = (c / (w - a)) ** 2
                implicit = formulas.colebrook_mp(re, ed, 60)
                assert abs(closed - implicit) < mp.mpf("1e-50") * implicit
                x2 = mp.log(re) - mp.log(mp.mpf("5.02") / mp.log(10))
                root = mp.findroot(lambda f, a=a, x2=x2: f + mp.log(a + f) - x2, (1, 100))
                assert abs((c / root) ** 2 - implicit) < mp.mpf("1e-50") * implicit
                wrong_x2 = mp.log(re) + mp.log(mp.mpf("5.02") / mp.log(10))
                wrong_root = mp.findroot(
                    lambda f, a=a, x2=wrong_x2: f + mp.log(a + f) - x2, (1, 100))
                assert abs((c / wrong_root) ** 2 - implicit) > mp.mpf("1e-4") * implicit
                if ed == 0:
                    y = 1 / mp.sqrt(implicit)
                    wrong = y - 2 * mp.log10(re / y) + mp.mpf("0.8")
                    assert abs(wrong) > mp.mpf("1e-4")
            rows.append("\t".join(map(str, ("colebrook", kind, float(re), float(ed),
                                            float(closed), float(implicit), 64, 0))))
    return rows


def extreme_rows(formulas: ModuleType, mp: ModuleType) -> list[str]:
    """Compute maximum/largest-subnormal O independently, after input rounding."""
    rows = []
    for kind, maximum, subnormal in (
        ("f64", sys.float_info.max, math.nextafter(sys.float_info.min, 0.0)),
        ("f32", struct.unpack("f", bytes.fromhex("ffff7f7f"))[0],
         struct.unpack("f", bytes.fromhex("ffff7f00"))[0]),
    ):
        cast = float if kind == "f64" else lambda x: struct.unpack("f", struct.pack("f", x))[0]
        for name, fn, _, signature, _, _, _ in formulas.FUNCTIONS:
            axes = ("ed",) if signature == "ed" else ("re",) if signature == "re" else ("re", "ed")
            for axis in axes:
                for label, value in (("maximum", maximum), ("subnormal", subnormal)):
                    re, ed = cast(82731.5), cast(0.000237)
                    if axis == "re":
                        re = value
                    else:
                        ed = value
                    # The general oracle bisects above 1e-300; tiny Re needs a scaled variable.
                    if name in ("colebrook", "prandtl_von_karman_nikuradse") and re < 1e-10:
                        rough = mp.mpf(0 if signature == "re" else ed)
                        z = mp.findroot(
                            lambda z, re=re, rough=rough: re*z + 2*mp.log10(
                                rough/mp.mpf("3.7") + mp.mpf("2.51")*z),
                            (mp.mpf("0.1"), mp.mpf("0.5")))
                        o = format(float(1/(mp.mpf(re)*z)**2), ".17g")
                    else:
                        o = oracle_value(fn, formulas.MP, mp, re, ed)
                    generator = importlib.import_module("gen_fixtures")
                    backend = formulas.F64 if kind == "f64" else formulas.F32
                    fv = generator.ev(fn, backend, re, ed) if name not in (
                        "colebrook", "prandtl_von_karman_nikuradse") else None
                    error = 0.0
                    if fv is not None and o != "-" and math.isfinite(float(o)):
                        eps = 2 ** (-52 if kind == "f64" else -23)
                        exact = fn(formulas.MP, mp.mpf(re), mp.mpf(ed))
                        error = float(abs(mp.mpf(float(fv)) - exact) / exact / eps)
                    k = max(16, generator.pow2ceil(4 * error))
                    row = ("# extreme", name, kind, re, ed, o, axis, label,
                           "-" if fv is None else format(float(fv), ".17g"), k)
                    rows.append("\t".join(map(str, row)))
    grouped: dict[str, list[str]] = {}
    for row in rows:
        grouped.setdefault(row.split("\t")[1], []).append(row)
    return [";".join(group) for group in grouped.values()]


def load_fluids(source: Path | None) -> tuple[ModuleType | None, str]:
    """Require the clean pinned file and reject imports from another installation."""
    if source is None:
        return None, "none"
    commit = subprocess.check_output(
        ["/usr/bin/git", "rev-parse", "HEAD"], cwd=source, text=True ).strip()
    if commit != "7737f7051109d4de62cfccfc38af37a9214c3103":
        raise RuntimeError
    sys.path.insert(0, str(source))
    ff = importlib.import_module("fluids.friction")
    if Path(ff.__file__).resolve() != (source / "fluids/friction.py").resolve():
        message = "fluids was imported from a different source"
        raise RuntimeError(message)
    subprocess.run(["/usr/bin/git", "diff", "--exit-code", "HEAD", "--",
                    "fluids/friction.py"], cwd=source, check=True,
                   stdout=subprocess.DEVNULL)
    return ff, commit


def sync_go_points(root: Path, *, check: bool = False) -> None:
    """Copy independent samples into the standalone Go module without reevaluation."""
    source = root / "tests/sverif/generated/fresh_points.tsv"
    target = root / "go/testdata/sverif/fresh_points.tsv"
    if check:
        if not target.is_file() or target.read_bytes() != source.read_bytes():
            message = "Go fresh samples differ; run tools/sverif/fresh_points.py --sync-go"
            raise SystemExit(message)
        return
    target.parent.mkdir(parents=True, exist_ok=True)
    target.write_bytes(source.read_bytes())


def main() -> None:
    """Round inputs before evaluating the independent 60-digit oracle."""
    parser = argparse.ArgumentParser(description=__doc__)
    parser.add_argument("--fluids-src", type=Path)
    parser.add_argument("--scope-added", action="store_true",
                        help="only replace the rows of the functions added since 2026-12-07")
    parser.add_argument("--proofs", action="store_true",
                        help="generate independent limit/property points only")
    parser.add_argument("--auxiliary", action="store_true",
                        help="also regenerate boundary and derivation artifacts")
    go_mode = parser.add_mutually_exclusive_group()
    go_mode.add_argument("--sync-go", action="store_true",
                         help="copy existing fresh samples into Go testdata")
    go_mode.add_argument("--check-go", action="store_true",
                         help="check that Go testdata matches the independent fresh samples")
    args = parser.parse_args()
    root = Path(__file__).resolve().parents[2]
    if any((args.sync_go, args.check_go)):
        sync_go_points(root, check=args.check_go)
        return
    generate_points(root, args)


def generate_points(root: Path, args: argparse.Namespace) -> None:
    """Evaluate independent points, then refresh the standalone sample copy."""
    sys.path.insert(0, str(root / "tools/oracle"))
    mp = importlib.import_module("mpmath")
    if tuple(int(x) for x in mp.__version__.split(".")[:2]) < (1, 3):
        raise RuntimeError
    formulas = importlib.import_module("formulas")
    mp.mp.dps = 60
    assert mp.mp.dps == 60
    if args.proofs:
        property_rows(root, mp, formulas)
        return
    if args.scope_added:
        append_scope_added(root, mp, formulas)
        sync_go_points(root)
        return
    ff, commit = load_fluids(args.fluids_src)
    lines = [ ( f"# generator: tools/sverif/fresh_points.py {dt.datetime.now(dt.UTC).date()} "
            f"v3 python {sys.version.split()[0]} mpmath {mp.__version__} "
            f"numpy {importlib.import_module('numpy').__version__} dps 60 fluids {commit}" ),
              "function\tkind\tre\ted\to\tx" ]
    for kind in ("f64", "f32"):
        rounded = float if kind == "f64" else lambda x: struct.unpack("f", struct.pack("f", x))[0]
        old = set()
        source = root / f"tests/fixtures/friction{'_f32' if kind == 'f32' else ''}.tsv"
        for line in filter(
            lambda row: not row.startswith(("#", "function")), source.read_text().splitlines() ):
            f = line.split("\t")
            old.add((f[0], *(None if x == "-" else rounded(float(x)) for x in f[1:3])))
        for name, fn, upstream, signature, bounds, _, _ in formulas.FUNCTIONS:
            points = sample_points(name, signature, bounds)
            for re0, ed0 in points:
                re = None if signature == "ed" else rounded(re0)
                ed = None if signature == "re" else rounded(ed0)
                if (name, re, ed) in old:
                    raise RuntimeError
                oracle = oracle_value(fn, formulas.MP, mp, re, ed)
                x = fluids_value(ff, upstream, signature, re, ed)
                fields = [name, kind, "-" if re is None else repr(re),
                          "-" if ed is None else repr(ed), oracle, x]
                lines.append("\t".join(fields))
    lines.extend( line.replace("friction_factor\t", "friction_factor_with\t", 1)
        for line in tuple(lines) if line.startswith("friction_factor\t") )
    pressure_points(lines, formulas, mp, ff)
    target = root / "tests/sverif/generated/fresh_points.tsv"
    lines.extend(extreme_rows(formulas, mp))
    target.write_text("\n".join(lines) + "\n")
    sync_go_points(root)
    if args.auxiliary:
        auxiliary_outputs(target, formulas, mp, ff, lines[0])


def auxiliary_outputs(target: Path, formulas: ModuleType, mp: ModuleType,
                      ff: ModuleType | None, provenance: str) -> None:
    """Regenerate the optional artifact set only when explicitly requested."""
    for filename, rows in (("boundaries.tsv", boundary_rows(formulas, mp, ff)),
                           ("derivations.tsv", derivations(formulas, mp))):
        write_packed(target.with_name(filename), rows, provenance)


def write_packed(target: Path, rows: list[str], provenance: str) -> None:
    """Write one line per function; semicolons separate complete TSV records."""
    grouped = {}
    for row in rows[1:]:
        key = row.split("\t")[0]
        grouped.setdefault(key, []).append(row)
    packed = [rows[0], *(";".join(group) for group in grouped.values())]
    target.write_text(provenance + "\n" + "\n".join(packed) + "\n")


# ---- Scope added since 2026-12-07 (dod.md, section "Scope added since 2026-12-07") ----
NEW_FUNCTIONS = (
    "rectangular_laminar_product", "annular_laminar_product",
    "rectangular_hydraulic_diameter", "annular_hydraulic_diameter",
    "rectangular_laminar_product_u", "annular_laminar_product_u",
    "rectangular_hydraulic_diameter_u", "annular_hydraulic_diameter_u",
    "darcy_weisbach_u", "friction_factor_u", "friction_factor_with_u", "one_phase_dp_u",
)


MpF = Any  # an mpmath number
REL_SD = 0.01


def _round(kind: str, x: float) -> float:
    return x if kind == "f64" else struct.unpack("f", struct.pack("f", x))[0]


def _rect_product(mp: ModuleType, a: MpF) -> MpF:
    """Sum the exact series with tanh, summed by mpmath (independent of the crate's loop)."""
    if a == 0:
        return mp.mpf(96)
    s = mp.nsum(lambda j: mp.tanh((2 * j + 1) * mp.pi / (2 * a)) / (2 * j + 1) ** 5, [0, mp.inf])
    return 96 / ((1 + a) ** 2 * (1 - 192 * a * s / mp.pi**5))


def _ann_product(mp: ModuleType, k: MpF) -> MpF:
    """Evaluate the closed form of the laminar annulus, valid on the whole range."""
    if k == 0:
        return mp.mpf(64)
    return 64 * (1 - k) ** 2 / (1 + k**2 + (1 - k**2) / mp.log(k))


def _dh_rect(w: MpF, h: MpF) -> MpF:
    """Return the rectangular hydraulic diameter."""
    return 2 * w * h / (w + h)


def _dh_ann(ri: MpF, ro: MpF) -> MpF:
    """Return the annular hydraulic diameter."""
    return 2 * (ro - ri)


def _darcy(fd: MpF, ln: MpF, d: MpF, rho: MpF, v: MpF) -> MpF:
    """Return the Darcy-Weisbach pressure drop."""
    return fd * ln / d * rho * v * v / 2


def _uncertain_row(mp: ModuleType, name: str, kind: str, fn: Callable[..., Any],
                   xs: tuple[float, ...]) -> str:
    """Return value, standard deviation and gradient from mpmath numeric derivatives."""
    xr = [_round(kind, x) for x in xs]
    sd = [_round(kind, abs(x) * REL_SD) for x in xr]
    mx = [mp.mpf(x) for x in xr]
    grads = []
    for i in range(len(mx)):
        def one(t: MpF, i: int = i) -> MpF:
            return fn(*(t if j == i else mx[j] for j in range(len(mx))))
        grads.append(mp.diff(one, mx[i]))
    var = sum((g * mp.mpf(s)) ** 2 for g, s in zip(grads, sd, strict=True))
    out = [fn(*mx), mp.sqrt(var), *grads]
    return "\t".join([name, kind, ",".join(map(repr, xr)), ",".join(map(repr, sd)),
                      ",".join(format(float(v), ".17g") for v in out), "-"])


def scope_added_rows(mp: ModuleType, formulas: ModuleType) -> list[str]:
    """Return fresh points for the functions added since 2026-12-07; no crate call."""
    rows: list[str] = []
    ratios = (0.0371, 0.2713, 0.4937, 0.7313, 0.99731)
    ann = (0.0137, 0.2713, 0.3329, 0.3337, 0.7313, 0.99731)
    rect_pairs = ((0.0371, 1.7313), (0.2713, 0.2731), (3.1371, 0.0137), (1.2371, 1.3713))
    ann_pairs = ((0.0137, 0.4713), (0.2371, 0.3137), (1.3731, 3.7131), (0.3137, 0.31371))
    darcy_in = (0.0237, 17.31, 0.0731, 997.25, 2.371)
    clam = {n: f for n, f, *_ in formulas.FUNCTIONS}["clamond"]
    for kind in ("f64", "f32"):
        for a in ratios:
            x = _round(kind, a)
            rows.extend(("\t".join(["rectangular_laminar_product", kind, repr(x), "-",
                format(float(_rect_product(mp, mp.mpf(x))), ".17g"), "-"]),
                _uncertain_row(mp, "rectangular_laminar_product_u", kind,
                partial(_rect_product, mp), (a,))))
        for k in ann:
            x = _round(kind, k)
            rows.extend(("\t".join(["annular_laminar_product", kind, repr(x), "-",
                format(float(_ann_product(mp, mp.mpf(x))), ".17g"), "-"]),
                _uncertain_row(mp, "annular_laminar_product_u", kind,
                partial(_ann_product, mp), (k,))))
        for w, h in rect_pairs:
            xw, xh = _round(kind, w), _round(kind, h)
            rows.extend(("\t".join(["rectangular_hydraulic_diameter", kind, f"{xw!r},{xh!r}", "-",
                format(float(_dh_rect(mp.mpf(xw), mp.mpf(xh))), ".17g"), "-"]),
                _uncertain_row(mp, "rectangular_hydraulic_diameter_u", kind,
                _dh_rect, (w, h))))
        for ri, ro in ann_pairs:
            xi, xo = _round(kind, ri), _round(kind, ro)
            rows.extend(("\t".join(["annular_hydraulic_diameter", kind, f"{xi!r},{xo!r}", "-",
                format(float(_dh_ann(mp.mpf(xi), mp.mpf(xo))), ".17g"), "-"]),
                _uncertain_row(mp, "annular_hydraulic_diameter_u", kind,
                _dh_ann, (ri, ro))))
        rows.append(_uncertain_row(mp, "darcy_weisbach_u", kind,
            _darcy, darcy_in))
        for re0, ed0 in ((73123.25, 0.000237), (4713.5, 0.00371), (8.731e6, 0.0000371)):
            rows.append(_uncertain_row(mp, "friction_factor_u", kind,
                lambda r, e: clam(formulas.MP, r, e), (re0, ed0)))
        rows.extend(dispatch_pressure_rows(mp, formulas, kind))
    return rows


def dispatch_pressure_rows(mp: ModuleType, formulas: ModuleType, kind: str) -> list[str]:
    """Independent derivatives for every method and both pressure regimes."""
    rows: list[str] = []
    for name, fn, *_ in formulas.FUNCTIONS:
        if name == "friction_factor":
            continue
        def method(r: MpF, e: MpF, fn: Callable[..., Any] = fn) -> MpF:
            return fn(formulas.MP, r, e)
        for re0, ed0 in ((73123.25, 0.000237), (873215.0, 0.00371)):
            rows.append(_uncertain_row(mp, "friction_factor_with_u@" + name,
                                           kind, method, (re0, ed0)))
    generator = importlib.import_module("gen_fixtures")
    def pressure(*xs: MpF) -> MpF:
        return generator.dp_formula(formulas.MP, xs)[3]
    rows.extend(_uncertain_row(mp, "one_phase_dp_u", kind, pressure,
                (flow, 997.25, 0.00113, 0.137, 0.000031, 7.25))
                for flow in (0.000137, 0.0173, 1.731))
    return rows

def property_rows(root: Path, mp: ModuleType, formulas: ModuleType) -> None:
    """Generate independently rounded O values for rough/smooth limits and upper ed."""
    rows = [(f"# generator: tools/sverif/fresh_points.py {dt.datetime.now(dt.UTC).date()} "
             f"mpmath {mp.__version__} dps 60"),
            "function\tkind\tre\ted\to"]
    for kind in ("f64", "f32"):
        for name, fn, _, signature, *_ in formulas.FUNCTIONS:
            if name == "friction_factor":
                continue
            points = [(87321.5, 0.05), (87321.5, 1.0)] if signature == "re_ed" else []
            if name in ("colebrook", "clamond", "prandtl_von_karman_nikuradse", "von_karman"):
                points += [(r, e) for r in (8732.5, 873215.0, 8.73215e9, 8.73215e12)
                           for e in (0.0, 1e-10, 0.000237, 0.00371, 0.05)]
            for re0, ed0 in points:
                re, ed = _round(kind, re0), _round(kind, ed0)
                o = oracle_value(fn, formulas.MP, mp, re, ed)
                rows.append("\t".join(map(str, (name, kind, re, ed, o))))
    (root / "tests/sverif/generated/properties.tsv").write_text("\n".join(rows) + "\n")


def append_scope_added(root: Path, mp: ModuleType, formulas: ModuleType) -> None:
    """Replace the scope-added rows of the TSV and refresh its first line."""
    target = root / "tests/sverif/generated/fresh_points.tsv"
    keep = [ln for ln in target.read_text().splitlines()
            if ln.split("\t")[0].split("@")[0] not in NEW_FUNCTIONS]
    head = keep[0].split(" v3 ")[1] if " v3 " in keep[0] else keep[0].split(" v4 ")[1]
    keep[0] = (f"# generator: tools/sverif/fresh_points.py {dt.datetime.now(dt.UTC).date()} "
               f"v4 {head}")
    keep[0] = keep[0].replace("python ", f"mpmath-rows {mp.__version__} python ", 1) \
        if "mpmath-rows" not in keep[0] else keep[0]
    target.write_text("\n".join([*keep, *scope_added_rows(mp, formulas)]) + "\n")


if __name__ == "__main__":
    main()
