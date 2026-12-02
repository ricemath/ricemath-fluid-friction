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
import sys
import warnings
from pathlib import Path
from typing import Any, TextIO

Dyn = Any  # a number of a route (mpmath, numpy or float), or a module of the oracle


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


def fmt(v: Dyn) -> str:
    """Return the shortest round-trip text of a value as binary64."""
    return repr(float(v))


def valid(v: Dyn) -> bool:
    """Return True when v is a finite real value above zero."""
    if isinstance(v, mpmath.mpf):
        return bool(mpmath.isfinite(v) and v > 0)
    if isinstance(v, (mpmath.mpc, complex)):
        return False
    try:
        return math.isfinite(float(v)) and float(v) > 0
    except (TypeError, ValueError, OverflowError):
        return False


def to_type(v: Dyn, kind: str) -> float | None:
    """Round an input to the type of the file (f32 or f64)."""
    if v is None:
        return None
    return float(numpy.float32(v)) if kind == "f32" else float(v)


def ev(fn: Dyn, M: Dyn, re: Dyn, ed: Dyn) -> Dyn:
    """Evaluate a formula in the number type M; None when it has no valid value."""
    try:
        with numpy.errstate(all="ignore"), warnings.catch_warnings():
            warnings.simplefilter("ignore")
            r = fn(M, M.v(1.0 if re is None else re), M.v(1.0 if ed is None else ed))
    except (ZeroDivisionError, ValueError, OverflowError):
        return None
    return r if valid(r) else None


def fluids_value(ff: Dyn, name: str, args: str, re: Dyn, ed: Dyn) -> float | None:
    """Call the fluids function of that name (route X); None when it has no valid value."""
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


def _within(v: Dyn, lo: Dyn, hi: Dyn) -> bool:
    """Return True when v is unset or between the set bounds."""
    return v is None or ((lo is None or v >= lo) and (hi is None or v <= hi))


def in_range(rng: Dyn, re: Dyn, ed: Dyn) -> bool:
    """Return True when Re and eD are in the stated range of the function."""
    lo_re, hi_re, lo_ed, hi_ed = rng
    return _within(re, lo_re, hi_re) and _within(ed, lo_ed, hi_ed)


def pow2ceil(v: float) -> int:
    """Return the smallest power of two that is at least v (and at least 1)."""
    return 1 if v <= 1 else 2 ** math.ceil(math.log2(v))


def round_up_2(v: float) -> float:
    """Round v up to 2 significant digits."""
    if v == 0:
        return 0.0
    e = math.floor(math.log10(v)) - 1
    return math.ceil(v / 10.0**e) * 10.0**e


def _route_x(
    kind: str, at: tuple[Dyn, ...], o: Dyn, x: float | None, notes: list[str]
) -> tuple[float | None, float]:
    """Compare the fluids value x with o; return x (None when dropped) and its error in eps."""
    if x is None:
        return None, 0.0
    name, re, ed = at
    xe = float(abs(mpf(x) - o) / o)
    if xe > X_DROP:
        notes.append(f"{name} Re={re} eD={ed}: route X dropped, fluids {x} is {xe:.2e} from o")
        return None, 0.0
    return x, (xe / EPS[kind] if kind == "f64" else 0.0)


def _function_rows(kind: str, ff: Dyn, entry: Dyn, notes: list[str]) -> tuple[list[Dyn], float]:
    """Evaluate the points of one function; return its rows and the largest error (in eps)."""
    name, fn, fl, args, rng, points, evaluable = entry
    float_type = F32 if kind == "f32" else F64
    band_rng = rng if rng is not None else formulas.COMMON_RANGE
    rows: list[Dyn] = []
    max_err = 0.0
    seen: set[Dyn] = set()
    for re0, ed0 in points:
        re, ed = to_type(re0, kind), to_type(ed0, kind)
        if (re is not None and not math.isfinite(re)) or (ed is not None and not math.isfinite(ed)):
            notes.append(f"{name} Re={re0} eD={ed0}: input not finite in {kind}")
            continue
        if (re, ed) in seen:
            continue
        seen.add((re, ed))
        o = ev(fn, MP, re, ed)
        fv = ev(fn, float_type, re, ed) if evaluable else None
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
        x, xerr = _route_x(kind, (name, re, ed), o, x, notes)
        max_err = max(max_err, xerr)
        rows.append([name, re, ed, o, x, in_range(band_rng, re, ed)])
    return rows, max_err


def _band(rows: list[Dyn]) -> str:
    """Return the route P band of a function from its in-range rows."""
    dev = 0.0
    for _, re, ed, o, _, inr in rows:
        if o is not None and inr:
            c = formulas.colebrook_mp(re, 0.0 if ed is None else ed, DPS)
            dev = max(dev, float(abs(o - c) / c))
    return format(round_up_2(dev * 1.1), ".2g")


def _mono(rows: list[Dyn]) -> str:
    """Return yes when o falls strictly as Re rises along each eD line, else no."""
    lines: dict[Dyn, list[Dyn]] = {}
    for _, re, ed, o, _, _ in rows:
        if o is not None:
            lines.setdefault(ed, []).append((re, o))
    mono = "yes"
    for pts in lines.values():
        pts.sort()
        for (_, o1), (_, o2) in itertools.pairwise(pts):
            if not o2 < o1:
                mono = "no"
    return mono


def make_rows(kind: str, ff: Dyn, bands: dict[str, str]) -> tuple[list[Dyn], list[str]]:
    """Make the text rows of the friction file of one type, and the notes."""
    out: list[Dyn] = []
    notes: list[str] = []
    explicit_names = {n for n, _, _ in formulas.EXPLICIT}
    for entry in formulas.FUNCTIONS:
        name, args, evaluable = entry[0], entry[3], entry[6]
        explicit_like = name in explicit_names or name in (
            "clamond",
            "blasius",
            "prandtl_von_karman_nikuradse",
        )
        rows, max_err = _function_rows(kind, ff, entry, notes)
        k = max(K_MIN if evaluable else K_MIN_IMPLICIT, pow2ceil(4 * max_err))
        # band (from the f64 rows; the f32 file uses the same value)
        if kind == "f64":
            bands[name] = _band(rows) if explicit_like else "-"
        # monotone flag
        mono = "-" if args == "ed" else _mono(rows)
        for name_, re, ed, o, x, inr in rows:
            out.append(
                [
                    name_,
                    "-" if re is None else fmt(re),
                    "-" if ed is None else fmt(ed),
                    "1" if inr else "0",
                    "-" if o is None else fmt(o),
                    "-" if o is None else mpmath.nstr(o, 30),
                    "-" if x is None else fmt(x),
                    str(k),
                    bands[name],
                    mono,
                ]
            )
    return out, notes


# ---- pressure drop ------------------------------------------------------------------------


def dp_formula(M: Dyn, p: tuple[Dyn, ...]) -> tuple[Dyn, Any, Any, Dyn]:
    """Return v, re, fd and dp of one point p = (m, rho, mu, d, roughness, length) in type M."""
    m, rho, mu, d, rough, length = p
    pi = mpmath.pi if M is MP else M.c(repr(math.pi))
    v = m / (M.c("0.25") * pi * d * d * rho)
    re = rho * v * d / mu
    fd = formulas.friction_factor(M, re, rough / d)
    return v, re, fd, fd * length / d * (M.c("0.5") * rho * v * v)


def pressure_rows(kind: str, ff: Dyn) -> tuple[list[Dyn], list[str]]:
    """Make the text rows of the pressure file of one type, and the notes."""
    float_type = F32 if kind == "f32" else F64
    pts = [(10.0, 1000.0, 1e-5, 0.1, 0.0, 1.0)]  # the example of fluids one_phase_dP
    pts.extend(
        itertools.product(
            (1e-4, 0.01, 1.0, 10.0),
            (1.2, 1000.0),
            (1.8e-5, 1e-3),
            (0.01, 0.1),
            (0.0, 4.5e-5),
            (1.0, 100.0),
        )
    )
    rows: list[Dyn] = []
    notes: list[str] = []
    max_err = 0.0
    for raw in pts:
        p = tuple(to_type(v, kind) for v in raw)
        o = dp_formula(MP, tuple(mpf(v) for v in p))
        with numpy.errstate(all="ignore"):
            fv = dp_formula(float_type, tuple(float_type.v(v) for v in p))
        max_err = max(max_err, float(abs(mpf(float(fv[3])) - o[3]) / o[3]) / EPS[kind])
        x = float(ff.one_phase_dP(*p[:5], L=p[5]))
        xe = float(abs(mpf(x) - o[3]) / o[3])
        if xe > X_DROP:
            notes.append(f"one_phase_dp {p}: route X dropped, fluids {x} is {xe:.2e} from o")
            x = None
        elif kind == "f64":
            max_err = max(max_err, xe / EPS[kind])
        rows.append(
            [
                *(fmt(v) for v in p),
                fmt(o[0]),
                fmt(o[1]),
                fmt(o[2]),
                fmt(o[3]),
                mpmath.nstr(o[3], 30),
                "-" if x is None else fmt(x),
            ]
        )
    k = str(max(K_MIN, pow2ceil(4 * max_err)))
    return [[*r, k] for r in rows], notes


def header(
    fh: TextIO, versions: str, what: tuple[str, int], notes: list[str], rules: list[str]
) -> None:
    """Write the comment header of a fixture file; what = (description, number of rows)."""
    fh.write(f"# generator: tools/oracle/gen_fixtures.py {GENERATOR_VERSION}; {versions}\n")
    fh.write(f"# file: {what[0]}; {what[1]} rows\n")
    fh.write(f"# route O: the formulas of tools/oracle/formulas.py in mpmath at {DPS} digits\n")
    fh.writelines(f"# {r}\n" for r in rules)
    fh.writelines(f"# note: {note}\n" for note in notes)


def sha256(path: Path) -> str:
    """Return the sha256 hex digest of a file."""
    with path.open("rb") as fh:
        return hashlib.sha256(fh.read()).hexdigest()


def _write_table(path: Path, head: tuple[Dyn, ...], columns: list[str], rows: list[Dyn]) -> None:
    """Write one fixture file: the header, the column line and the rows."""
    with path.open("w", encoding="utf-8", newline="\n") as fh:
        header(fh, *head)
        fh.write("\t".join(columns) + "\n")
        fh.writelines("\t".join(r) + "\n" for r in rows)


_PRESSURE_RULE = (
    "inputs m rho mu d roughness l (SI); v = m / (pi/4 d^2 rho); re = rho v d / mu; "
    "fd = friction_factor(re, roughness / d); dp = fd l / d * rho v^2 / 2 (all route O, "
    "nearest binary64); x = fluids one_phase_dP; check of dp as in friction.tsv with k"
)


def _git_head(repo: Path) -> str:
    """Return the commit id of HEAD of a git clone, read from its .git folder (no process)."""
    git_dir = repo / ".git"
    if git_dir.is_file():  # a linked work tree: "gitdir: PATH"
        git_dir = (repo / git_dir.read_text().split(":", 1)[1].strip()).resolve()
    head = (git_dir / "HEAD").read_text().strip()
    if not head.startswith("ref: "):
        return head
    ref = head[5:]
    ref_file = git_dir / ref
    if ref_file.is_file():
        return ref_file.read_text().strip()
    for line in (git_dir / "packed-refs").read_text().splitlines():
        if line.endswith(f" {ref}"):
            return line.split()[0]
    message = f"cannot resolve {ref} in {git_dir}"
    raise ValueError(message)


def main() -> None:
    """Write the fixture files and the MANIFEST."""
    ap = argparse.ArgumentParser()
    ap.add_argument("--fluids-src", required=True)
    ap.add_argument("--date", required=True)
    ap.add_argument("--out", default="tests/fixtures")
    args = ap.parse_args()
    src = Path(args.fluids_src).resolve()
    commit = _git_head(src)
    sys.path.insert(0, str(src))
    ff = importlib.import_module("fluids.friction")

    mpmath.mp.dps = DPS
    versions = (
        f"python {sys.version.split()[0]}; mpmath {mpmath.__version__}; "
        f"numpy {numpy.__version__}; fluids commit {commit}; date {args.date}"
    )
    out = Path(args.out)
    files: list[tuple[Path, int]] = []
    bands: dict[str, str] = {}
    for kind in ("f64", "f32"):
        rows, notes = make_rows(kind, ff, bands)
        path = out / ("friction.tsv" if kind == "f64" else "friction_f32.tsv")
        head = (versions, (f"{kind} friction factors", len(rows)), notes, RULES)
        _write_table(path, head, COLUMNS, rows)
        files.append((path, len(rows)))
        print(f"{path}: {len(rows)} rows, {len(notes)} notes")
        prow, pnotes = pressure_rows(kind, ff)
        path = out / ("pressure.tsv" if kind == "f64" else "pressure_f32.tsv")
        head = (
            versions,
            (f"{kind} one-phase pressure drop", len(prow)),
            pnotes,
            [_PRESSURE_RULE],
        )
        _write_table(path, head, P_COLUMNS, prow)
        files.append((path, len(prow)))
        print(f"{path}: {len(prow)} rows")
    here = Path(__file__).resolve().parent
    tracked = [*files, (here / "formulas.py", 0), (Path(__file__).resolve(), 0)]
    root = (here / ".." / "..").resolve()
    with (out / "MANIFEST").open("w", encoding="utf-8", newline="\n") as fh:
        fh.write(
            "# sha256 of each fixture file and of the generator sources; rows = data rows "
            "(0 for a source file). Written by tools/oracle/gen_fixtures.py; checked by "
            "tools/check_fixtures.py.\n"
        )
        for path, n in tracked:
            fh.write(f"{sha256(path)}  {n}  {path.resolve().relative_to(root)}\n")


if __name__ == "__main__":
    main()
