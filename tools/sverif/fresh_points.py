"""Generate independent SVERIF samples; run from the repository root."""

import argparse
import datetime as dt
import importlib
import math
import struct
import subprocess
import sys
from pathlib import Path


def fluids_value(ff: object, name: str, signature: str, re: float | None, ed: float | None) -> str:
    """Return a float64 upstream reference, or an explicit missing marker."""
    if ff is None:
        return "-"
    try:
        call = getattr(ff, name)
        value = call(ed) if signature == "ed" else call(re) if signature == "re" else call(re, ed)
        return format(value, ".17g") if math.isfinite(value) and value > 0 else "-"
    except (ValueError, ZeroDivisionError, OverflowError):
        return "-"


def oracle_value(
    fn: object, backend: object, mp: object, re: float | None, ed: float | None
) -> str:
    """Evaluate the oracle after rounding inputs, with explicit domain failures."""
    try:
        value = fn(backend, mp.mpf(re or 1), mp.mpf(0 if ed is None else ed))
        return (
            format(float(value), ".17g")
            if value is not None and mp.isfinite(value) and value > 0
            else "-"
        )
    except (ValueError, ZeroDivisionError, TypeError):
        return "-"


def pressure_points(lines: list[str], formulas: object, mp: object) -> None:
    """Append fresh pressure values from independently composed SI formulas."""
    generator = importlib.import_module("gen_fixtures")
    for kind in ("f64", "f32"):
        convert = float if kind == "f64" else lambda x: struct.unpack("f", struct.pack("f", x))[0]
        for flow in (0.000137, 0.0173, 1.731, 13.73, 37.13):
            p = tuple(convert(x) for x in (flow, 997.25, 0.00113, 0.137, 0.000031, 7.25))
            v, _, fd, dp = generator.dp_formula(formulas.MP, *(mp.mpf(x) for x in p))
            dw = tuple(convert(float(x)) for x in (fd, p[5], p[3], p[1], v))
            expected = mp.mpf(dw[0]) * dw[1] / dw[2] * dw[3] * dw[4] * dw[4] / 2
            for name, inputs, value in (("one_phase_dp", p, dp), ("darcy_weisbach", dw, expected)):
                lines.append(
                    "\t".join(
                        [
                            name,
                            kind,
                            ",".join(map(repr, inputs)),
                            "-",
                            format(float(value), ".17g"),
                            "-",
                        ]
                    )
                )


def sample_points(name: str, signature: str, bounds: tuple | None) -> list[tuple[float, float]]:
    """Choose interior, range-neighbor and regime samples deterministically."""
    lo, hi, elo, ehi = bounds or (4e3, 1e8, 0.0, 0.05)
    points = [
        (73123.25, 0.000237),
        ((lo or 7312.5) * 1.00031, 0.000237),
        ((hi or 7.31e8) * 0.99969, 0.000237),
        (82731.5, max(elo or 0, 1e-9) * 1.0031),
        (82731.5, (ehi or 0.031) * 0.99969),
        (2039.75 if name == "friction_factor" else 2040.25, 0.000237),
    ]
    if name == "tsal_1989":
        threshold = 68 / ((0.018 / 0.11) ** 4 - 0.000237)
        points[-2:] = [
            (threshold * 0.9999, 0.000237),
            (threshold * 1.0001, 0.000237),
        ]
    if signature == "ed":
        points = [(1.0, e) for e in (0.000237, 1e-9, 0.0499845, 0.00371, 0.0000371, 0.01731)]
    return points


def main() -> None:
    """Round inputs before evaluating the independent 60-digit oracle."""
    parser = argparse.ArgumentParser(description=__doc__)
    parser.add_argument("--fluids-src", type=Path)
    args = parser.parse_args()
    root = Path(__file__).resolve().parents[2]
    sys.path.insert(0, str(root / "tools/oracle"))
    mp = importlib.import_module("mpmath")
    if mp.__version__ != "1.3.0":
        raise RuntimeError
    formulas = importlib.import_module("formulas")
    mp.mp.dps = 60
    ff, commit = None, "none"
    if args.fluids_src:
        commit = subprocess.check_output(
            ["/usr/bin/git", "rev-parse", "HEAD"], cwd=args.fluids_src, text=True
        ).strip()
        if commit != "7737f7051109d4de62cfccfc38af37a9214c3103":
            raise RuntimeError
        sys.path.insert(0, str(args.fluids_src))
        ff = importlib.import_module("fluids.friction")
    lines = [
        (
            f"# generator: tools/sverif/fresh_points.py {dt.datetime.now(dt.UTC).date()} "
            f"mpmath {mp.__version__} fluids {commit}"
        ),
        "function\tkind\tre\ted\to\tx",
    ]
    for kind in ("f64", "f32"):
        rounded = float if kind == "f64" else lambda x: struct.unpack("f", struct.pack("f", x))[0]
        old = set()
        source = root / f"tests/fixtures/friction{'_f32' if kind == 'f32' else ''}.tsv"
        for line in filter(
            lambda row: not row.startswith(("#", "function")), source.read_text().splitlines()
        ):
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
                lines.append(
                    "\t".join(
                        [
                            name,
                            kind,
                            "-" if re is None else repr(re),
                            "-" if ed is None else repr(ed),
                            oracle,
                            x,
                        ]
                    )
                )
    lines.extend(
        line.replace("friction_factor\t", "friction_factor_with\t", 1)
        for line in tuple(lines)
        if line.startswith("friction_factor\t")
    )
    pressure_points(lines, formulas, mp)
    target = root / "tests/sverif/generated/fresh_points.tsv"
    target.write_text("\n".join(lines) + "\n")


if __name__ == "__main__":
    main()
