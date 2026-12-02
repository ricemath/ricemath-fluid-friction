"""Write the fixtures of tests/fixtures/ and their MANIFEST.

Run from the repository root (needs mpmath and numpy; the gate does not run this file):

    nice -n 10 python3 -I tools/oracle/gen_fixtures.py --fluids-src PATH --date YYYY-MM-DD

After a non-numerical lint edit, `--refresh-source-hashes` verifies fixture bytes and
refreshes only generator source hashes without loading oracle dependencies.

PATH is a clone of fluids (Caleb Bell, MIT). The only fluids code that runs is the import
of `fluids.friction` and the calls of its functions (route X).

Route O: each formula of tools/oracle/formulas.py in mpmath at DPS digits (Colebrook and
Prandtl-von Karman-Nikuradse: the implicit equation solved by bisection at that precision,
residual checked). Route X: the fluids function of the same name in float64 at the same
inputs. The tolerance factor k, the band and the monotone flag are defined in RULES below.
"""

import argparse
import hashlib
import importlib
import itertools
import math
import shutil
import subprocess
import sys
import warnings
from pathlib import Path
from typing import Any, TextIO


def refresh_source_hashes() -> None:
    """Refresh generator hashes after a non-numerical lint edit; verify fixture bytes first."""
    root = Path(__file__).resolve().parents[2]
    manifest = root / "tests/fixtures/MANIFEST"
    lines = manifest.read_text().splitlines(keepends=True)
    refreshed = []
    for line in lines:
        if line.startswith("#") or not line.strip():
            refreshed.append(line)
            continue
        digest, rows, name = line.split()
        actual = hashlib.sha256((root / name).read_bytes()).hexdigest()
        if name.startswith("tests/fixtures/"):
            if actual != digest:
                message = f"fixture changed: {name}"
                raise ValueError(message)
            refreshed.append(line)
        elif name in {"tools/oracle/formulas.py", "tools/oracle/gen_fixtures.py"}:
            refreshed.append(f"{actual}  {rows}  {name}\n")
        else:
            message = f"unexpected manifest source: {name}"
            raise ValueError(message)
    manifest.write_text("".join(refreshed))


if __name__ == "__main__" and sys.argv[1:] == ["--refresh-source-hashes"]:
    refresh_source_hashes()
    sys.exit(0)

sys.path.insert(0, str(Path(__file__).resolve().parent))

# Oracle dependencies are optional; the hash-only mode above needs only the standard library.
mpmath = importlib.import_module("mpmath")
numpy = importlib.import_module("numpy")
mpf = mpmath.mpf

formulas = importlib.import_module("formulas")
F32, F64, MP = formulas.F32, formulas.F64, formulas.MP

GENERATOR_VERSION = "1.0"
DPS = 60
EPS = {"f64": 2.0**-52, "f32": 2.0**-23}
K_MIN = 16
K_MIN_IMPLICIT = 64
X_DROP = 1e-9
COLUMNS = ["function", "re", "ed", "in_range", "o", "o_dec", "x", "k", "band", "mono"]
P_COLUMNS = ["m", "rho", "mu", "d", "roughness", "l", "v", "re", "fd", "dp", "dp_dec", "x", "k"]
RULES = [
    (
        "o: the route O value rounded to the nearest binary64 value ('-': the formula has no "
        "positive finite value there, and the function must return an error); o_dec: 30 digits"
    ),
    (
        "x: the fluids value (float64) at the same inputs ('-': fluids gave no positive finite "
        f"value, or it is more than {X_DROP} (relative) from o; such rows are listed below)"
    ),
    (
        "route O check: |y - o| <= k * eps * |o|; route X check: |y - x| <= k * eps * |x| + "
        "|x - o|; eps = 2^-52 (f64 file) or 2^-23 (f32 file)"
    ),
    (
        "k (per function and file): the smallest power of two >= 4 * (largest error of a float "
        "evaluation of the formula in this type, numpy, in units of eps * |o|; f64 file: also "
        f"of fluids), at least {K_MIN} ({K_MIN_IMPLICIT} for colebrook and "
        "prandtl_von_karman_nikuradse)"
    ),
    (
        "in_range: 1 when the inputs are in the stated range of the function (the fluids table "
        "fmethods or the docstring; a correlation with no stated range uses 4e3 <= Re <= 1e8, "
        "0 <= eD <= 0.05)"
    ),
    (
        "band (route P): the largest |o - c| / c over the in_range rows, c = the Colebrook "
        "oracle at the same inputs, times 1.1, rounded up to 2 digits ('-': no band check); "
        "check: |y - colebrook(re, ed)| <= band * c + 2 * k * eps * c"
    ),
    (
        "mono (route P): yes when o falls strictly as Re rises along each eD line of the grid; "
        "check: along each eD line the computed value y does not rise by more than "
        "2 * k * eps * y from one Re to the next larger Re ('-': not checked)"
    ),
]


def fmt(v):
    return repr(float(v))


def valid(v):
    if isinstance(v, mpmath.mpf):
        return mpmath.isfinite(v) and v > 0
    if isinstance(v, (mpmath.mpc, complex)):
        return False
    try:
        return math.isfinite(float(v)) and float(v) > 0
    except (TypeError, ValueError, OverflowError):
        return False


def to_type(v, kind):
    if v is None:
        return None
    return float(numpy.float32(v)) if kind == "f32" else float(v)


def ev(fn, M, re, ed):
    try:
        with numpy.errstate(all="ignore"), warnings.catch_warnings():
            warnings.simplefilter("ignore")
            r = fn(M, M.v(1.0 if re is None else re), M.v(1.0 if ed is None else ed))
    except (ZeroDivisionError, ValueError, OverflowError):
        return None
    return r if valid(r) else None


def fluids_value(ff, name, args, re, ed):
    fn = getattr(ff, name)
    try:
        with warnings.catch_warnings():
            warnings.simplefilter("ignore")
            if args == "re":
                r = fn(re)
            elif args == "ed":
                r = fn(ed)
            elif name == "friction_factor":
                r = fn(Re=re, eD=ed)
            else:
                r = fn(re, ed)
    except (ZeroDivisionError, ValueError, OverflowError, TypeError):
        return None
    return float(r) if valid(r) else None


def in_range(rng, re, ed):
    lo_re, hi_re, lo_ed, hi_ed = rng

    def ok(v, lo, hi):
        return v is None or ((lo is None or v >= lo) and (hi is None or v <= hi))

    return ok(re, lo_re, hi_re) and ok(ed, lo_ed, hi_ed)


def pow2ceil(v):
    return 1 if v <= 1 else 2 ** math.ceil(math.log2(v))


def round_up_2(v):
    if v == 0:
        return 0.0
    e = math.floor(math.log10(v)) - 1
    return math.ceil(v / 10.0**e) * 10.0**e


def make_rows(kind, ff, bands):
    F = F32 if kind == "f32" else F64
    out, notes = [], []
    for name, fn, fl, args, rng, points, evaluable in formulas.FUNCTIONS:
        explicit_like = name in {n for n, _, _ in formulas.EXPLICIT} or name in ("clamond", "blasius",
                                                                                   "prandtl_von_karman_nikuradse")
        band_rng = rng if rng is not None else formulas.COMMON_RANGE
        rows, max_err, seen = [], 0.0, set()
        for re0, ed0 in points:
            re, ed = to_type(re0, kind), to_type(ed0, kind)
            if (re is not None and not math.isfinite(re)) or (ed is not None and not math.isfinite(ed)):
                notes.append(f"{name} Re={re0} eD={ed0}: input not finite in {kind}")
                continue
            if (re, ed) in seen:
                continue
            seen.add((re, ed))
            o = ev(fn, MP, re, ed)
            fv = ev(fn, F, re, ed) if evaluable else None
            x = fluids_value(ff, fl, args, re, ed)
            if o is None:
                if evaluable and fv is not None:
                    notes.append(f"{name} Re={re} eD={ed}: dropped, no oracle value but a float value")
                    continue
                if x is not None:
                    notes.append(f"{name} Re={re} eD={ed}: no oracle value; fluids gives {x}")
                rows.append([name, re, ed, None, None, None])
                continue
            if evaluable:
                if fv is None:
                    notes.append(f"{name} Re={re} eD={ed}: dropped, the float evaluation has no value")
                    continue
                max_err = max(max_err, float(abs(mpf(float(fv)) - o) / abs(o)) / EPS[kind])
            if x is not None:
                xe = float(abs(mpf(x) - o) / o)
                if xe > X_DROP:
                    notes.append(f"{name} Re={re} eD={ed}: route X dropped, fluids {x} is {xe:.2e} from o")
                    x = None
                elif kind == "f64":
                    max_err = max(max_err, xe / EPS[kind])
            rows.append([name, re, ed, o, x, in_range(band_rng, re, ed)])
        k = max(K_MIN if evaluable else K_MIN_IMPLICIT, pow2ceil(4 * max_err))
        # band (from the f64 rows; the f32 file uses the same value)
        if kind == "f64":
            if explicit_like:
                dev = 0.0
                for _, re, ed, o, _, inr in rows:
                    if o is not None and inr:
                        c = formulas.colebrook_mp(re, 0.0 if ed is None else ed, DPS)
                        dev = max(dev, float(abs(o - c) / c))
                bands[name] = format(round_up_2(dev * 1.1), ".2g")
            else:
                bands[name] = "-"
        # monotone flag
        mono = "-"
        if args != "ed":
            lines = {}
            for _, re, ed, o, _, _ in rows:
                if o is not None:
                    lines.setdefault(ed, []).append((re, o))
            mono = "yes"
            for ed, pts in lines.items():
                pts.sort()
                for (r1, o1), (r2, o2) in zip(pts, pts[1:]):
                    if not o2 < o1:
                        mono = "no"
        for name_, re, ed, o, x, inr in rows:
            out.append([name_, "-" if re is None else fmt(re), "-" if ed is None else fmt(ed),
                        "1" if inr else "0", "-" if o is None else fmt(o),
                        "-" if o is None else mpmath.nstr(o, 30), "-" if x is None else fmt(x),
                        str(k), bands[name], mono])
    return out, notes


# ---- pressure drop ------------------------------------------------------------------------


def dp_formula(M, m, rho, mu, d, rough, length):
    pi = mpmath.pi if M is MP else M.c(repr(math.pi))
    v = m / (M.c("0.25") * pi * d * d * rho)
    re = rho * v * d / mu
    fd = formulas.friction_factor(M, re, rough / d)
    return v, re, fd, fd * length / d * (M.c("0.5") * rho * v * v)


def pressure_rows(kind, fcore, ff):
    F = F32 if kind == "f32" else F64
    pts = [(10.0, 1000.0, 1e-5, 0.1, 0.0, 1.0)]  # the example of fluids one_phase_dP
    for m in (1e-4, 0.01, 1.0, 10.0):
        for rho in (1.2, 1000.0):
            for mu in (1.8e-5, 1e-3):
                for d in (0.01, 0.1):
                    for rough in (0.0, 4.5e-5):
                        for length in (1.0, 100.0):
                            pts.append((m, rho, mu, d, rough, length))
    rows, max_err, notes = [], 0.0, []
    for p in pts:
        p = tuple(to_type(v, kind) for v in p)
        o = dp_formula(MP, *(mpf(v) for v in p))
        with numpy.errstate(all="ignore"):
            fv = dp_formula(F, *(F.v(v) for v in p))
        max_err = max(max_err, float(abs(mpf(float(fv[3])) - o[3]) / o[3]) / EPS[kind])
        x = float(ff.one_phase_dP(*p[:5], L=p[5]))
        xe = float(abs(mpf(x) - o[3]) / o[3])
        if xe > X_DROP:
            notes.append(f"one_phase_dp {p}: route X dropped, fluids {x} is {xe:.2e} from o")
            x = None
        elif kind == "f64":
            max_err = max(max_err, xe / EPS[kind])
        rows.append([fmt(v) for v in p] + [fmt(o[0]), fmt(o[1]), fmt(o[2]), fmt(o[3]),
                                           mpmath.nstr(o[3], 30), "-" if x is None else fmt(x)])
    k = str(max(K_MIN, pow2ceil(4 * max_err)))
    return [r + [k] for r in rows], notes


def header(fh, versions, what, n, notes, rules):
    fh.write(f"# generator: tools/oracle/gen_fixtures.py {GENERATOR_VERSION}; {versions}\n")
    fh.write(f"# file: {what}; {n} rows\n")
    fh.write(f"# route O: the formulas of tools/oracle/formulas.py in mpmath at {DPS} digits\n")
    for r in rules:
        fh.write(f"# {r}\n")
    for note in notes:
        fh.write(f"# note: {note}\n")


def sha256(path):
    with open(path, "rb") as fh:
        return hashlib.sha256(fh.read()).hexdigest()


def main():
    ap = argparse.ArgumentParser()
    ap.add_argument("--fluids-src", required=True)
    ap.add_argument("--date", required=True)
    ap.add_argument("--out", default="tests/fixtures")
    args = ap.parse_args()
    src = os.path.abspath(args.fluids_src)
    commit = subprocess.run(["git", "-C", src, "rev-parse", "HEAD"], capture_output=True, text=True,
                            check=True).stdout.strip()
    sys.path.insert(0, src)
    ff = importlib.import_module("fluids.friction")
    fcore = importlib.import_module("fluids.core")

    mpmath.mp.dps = DPS
    versions = (f"python {sys.version.split()[0]}; mpmath {mpmath.__version__}; numpy {numpy.__version__}; "
                f"fluids commit {commit}; date {args.date}")
    files, bands = [], {}
    for kind in ("f64", "f32"):
        rows, notes = make_rows(kind, ff, bands)
        name = "friction.tsv" if kind == "f64" else "friction_f32.tsv"
        path = os.path.join(args.out, name)
        with open(path, "w", encoding="utf-8", newline="\n") as fh:
            header(fh, versions, f"{kind} friction factors", len(rows), notes, RULES)
            fh.write("\t".join(COLUMNS) + "\n")
            for r in rows:
                fh.write("\t".join(r) + "\n")
        files.append((path, len(rows)))
        print(f"{path}: {len(rows)} rows, {len(notes)} notes")
        prow, pnotes = pressure_rows(kind, fcore, ff)
        name = "pressure.tsv" if kind == "f64" else "pressure_f32.tsv"
        path = os.path.join(args.out, name)
        with open(path, "w", encoding="utf-8", newline="\n") as fh:
            header(fh, versions, f"{kind} one-phase pressure drop", len(prow), pnotes, [
                "inputs m rho mu d roughness l (SI); v = m / (pi/4 d^2 rho); re = rho v d / mu; "
                "fd = friction_factor(re, roughness / d); dp = fd l / d * rho v^2 / 2 (all route O, "
                "nearest binary64); x = fluids one_phase_dP; check of dp as in friction.tsv with k"])
            fh.write("\t".join(P_COLUMNS) + "\n")
            for r in prow:
                fh.write("\t".join(r) + "\n")
        files.append((path, len(prow)))
        print(f"{path}: {len(prow)} rows")
    here = os.path.dirname(os.path.abspath(__file__))
    tracked = files + [(os.path.join(here, "formulas.py"), 0), (os.path.abspath(__file__), 0)]
    root = os.path.abspath(os.path.join(here, "..", ".."))
    with open(os.path.join(args.out, "MANIFEST"), "w", encoding="utf-8", newline="\n") as fh:
        fh.write("# sha256 of each fixture file and of the generator sources; rows = data rows "
                 "(0 for a source file). Written by tools/oracle/gen_fixtures.py; checked by "
                 "tools/check_fixtures.py.\n")
        for path, n in tracked:
            fh.write(f"{sha256(path)}  {n}  {os.path.relpath(os.path.abspath(path), root)}\n")


if __name__ == "__main__":
    main()
