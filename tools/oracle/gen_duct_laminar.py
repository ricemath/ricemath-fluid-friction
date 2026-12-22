"""Generate duct references from no-slip Poisson velocity solutions, without Rust.

Run: python3 tools/oracle/gen_duct_laminar.py
O uses 90-digit analytic integration; X integrates the velocity independently.
The existing round-pipe fixtures and generator are deliberately untouched.
"""

import hashlib
import platform
import struct
from pathlib import Path
from typing import Any, cast

import mpmath as mp

ROOT = Path(__file__).resolve().parents[2]
Dyn = Any  # mpmath numbers, matching the shared oracle typing convention


def rectangle(ratio: Dyn) -> tuple[Dyn, Dyn]:
    """Integrate the separated no-slip solution with G=mu=h=1."""
    if not ratio:
        return mp.mpf(96), mp.mpf(96)
    width = 1 / ratio
    # Split off the exactly summable odd-mode tail at tanh=1.
    odd_fifth = (1 - mp.mpf(2) ** -5) * mp.zeta(5)
    correction = mp.fsum((mp.tanh(n * mp.pi * width / 2) - 1) / n**5 for n in range(1, 129, 2))
    mean = (1 - 192 * (odd_fifth + correction) / (width * mp.pi**5)) / 12
    diameter = 2 * width / (1 + width)
    product = 2 * diameter**2 / mean
    # Independent quadrature of each transverse velocity mode across x.
    # Integrate wall distance t=x/h; symmetry avoids huge cosh arguments.
    wall_integrals = mp.fsum(
        cast(
            "Dyn",
            mp.quad(
                lambda t, n=n: (
                    (mp.exp(-n * mp.pi * t) + mp.exp(-n * mp.pi * (width - t)))
                    / (1 + mp.exp(-n * mp.pi * width))
                ),
                [0, width / 2],
            ),
        )
        / n**4
        for n in range(1, 65, 2)
    )
    mean_x = mp.mpf(1) / 12 - 16 * wall_integrals / (width * mp.pi**4)
    return product, 2 * diameter**2 / mean_x


def annulus(ratio: Dyn) -> tuple[Dyn, Dyn]:
    """Solve radial velocity and integrate r*u(r), with G=mu=Ro=1."""
    if not ratio:
        return mp.mpf(64), mp.mpf(64)
    log_ratio = mp.log(ratio)
    mean = (1 + ratio**2 + (1 - ratio**2) / log_ratio) / 8
    diameter = 2 * (1 - ratio)

    def velocity(radius: Dyn) -> Dyn:
        return (1 - radius**2 - (1 - ratio**2) * mp.log(radius) / log_ratio) / 4

    mean_x = 2 * mp.quad(lambda r: r * velocity(r), [ratio, (1 + ratio) / 2, 1]) / (1 - ratio**2)
    return 2 * diameter**2 / mean, 2 * diameter**2 / mean_x


def main() -> None:
    """Write the generated table and its source-and-data integrity manifest."""
    rows = []
    ratios = [
        0.0,
        1e-12,
        0.001,
        0.01,
        0.1,
        0.25,
        1 / 3,
        0.5,
        0.75,
        0.9,
        0.99,
        0.999999,
        1 - 2**-24,
        1 - 2**-53,
        1.0,
    ]
    ratios = sorted(set(ratios + [struct.unpack("f", struct.pack("f", a))[0] for a in ratios]))
    for name, solve in (
        ("rectangular_laminar_product", rectangle),
        ("annular_laminar_product", annulus),
    ):
        for a in ratios:
            if name.startswith("annular") and a == 1:
                continue
            o, x = solve(mp.mpf(a))
            rows.append(f"{name}\t{a!r}\t0.0\t{float(o)!r}\t{float(x)!r}")
    for a, b in (
        (1.0, 1.0),
        (1.0, 2.0),
        (0.0, 1.0),
        (0.25, 1.0),
        (1e-200, 1e200),
        (1e200, 2e200),
        (2**-100, 2**-99),
    ):
        ma, mb = mp.mpf(a), mp.mpf(b)
        if a:
            value = 2 * ma * mb / (ma + mb)
            rows.append(
                f"rectangular_hydraulic_diameter\t{a!r}\t{b!r}\t{float(value)!r}\t{float(value)!r}"
            )
        if a < b:
            value = 2 * (mb - ma)
            rows.append(
                f"annular_hydraulic_diameter\t{a!r}\t{b!r}\t{float(value)!r}\t{float(value)!r}"
            )
    target = ROOT / "tests/data/duct_laminar.tsv"
    target.write_text(
        "# generator: tools/oracle/gen_duct_laminar.py version 1.0; date 2026-12-22\n"
        f"# Python {platform.python_version()}; mpmath {mp.__version__}; precision 90 digits\n"
        "# numpy/fluids: unused; derived no-slip velocity equations, no external source\n"
        "# O: 64 eps relative f64; 8 eps f32 for exactly represented inputs\n"
        "# X: velocity quadrature, 1e-7 relative (rectangle: 32 odd wall modes)\n"
        "# P: parallel plates, circular pipe, geometry symmetry and scaling\n"
        "function\ta\tb\to\tx\n" + "\n".join(rows) + "\n",
        encoding="utf-8",
    )
    paths = ["tools/oracle/gen_duct_laminar.py", "tests/data/duct_laminar.tsv"]
    (ROOT / "tests/data/duct_laminar.MANIFEST").write_text(
        "".join(
            f"{hashlib.sha256((ROOT / path).read_bytes()).hexdigest()}  {path}\n" for path in paths
        ),
        encoding="utf-8",
    )


if __name__ == "__main__":
    with mp.workdps(90):
        main()
