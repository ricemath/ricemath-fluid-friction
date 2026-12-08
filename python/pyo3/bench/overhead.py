#!/usr/bin/env python3
# Copyright (c) 2026 Kevin J. Rice
"""Measure ctypes and pyo3 call overhead, and pyo3 loop versus batch cost."""

import argparse
import platform
import sys
import timeit
from array import array
from functools import partial

import pyrmathfluidfriction as ctypes
from pyrmathfluidfriction import _native_pyo3 as pyo3  # pyright: ignore[reportMissingModuleSource]


def main() -> None:
    """Print three scalar comparisons and one loop-versus-batch comparison."""
    parser = argparse.ArgumentParser(description=__doc__)
    parser.add_argument("--quick", action="store_true", help="use fewer timed calls")
    args = parser.parse_args()
    count = 1000 if args.quick else 100_000
    sys.stdout.write("| function | ctypes ns/call | pyo3 ns/call | ratio |\n")
    sys.stdout.write("|---|---:|---:|---:|\n")
    for name in ("colebrook", "haaland", "friction_factor_with"):
        calls = []
        for package in (ctypes, pyo3):
            function = getattr(package, name)
            params = (1e5, 1e-4)
            if name == "friction_factor_with":
                params = (package.Method.BLASIUS, *params)
            calls.append(timeit.Timer(partial(function, *params)))
        left, right = (
            sorted(call.repeat(repeat=5, number=count))[2] * 1e9 / count for call in calls
        )
        label = name + " (Blasius)" if name == "friction_factor_with" else name
        sys.stdout.write(f"| {label} | {left:.3f} | {right:.3f} | {left / right:.3f} |\n")
    lanes = 10_000
    re, ed = array("d", [1e5]) * lanes, array("d", [1e-4]) * lanes
    values, statuses = array("d", [0]) * lanes, array("i", [0]) * lanes
    method = pyo3.Method.BLASIUS

    loop = timeit.Timer(
        "for lane in range(lanes):\n"
        "    values[lane] = pyo3.friction_factor_with(method, re[lane], ed[lane])",
        globals=locals() | {"pyo3": pyo3},
    )
    batch = timeit.Timer(
        partial(pyo3.friction_factor_with_batch, method, re, ed, values, statuses),
    )
    count = 2 if args.quick else 100
    left, right = (
        sorted(timer.repeat(repeat=5, number=count))[2] * 1e9 / (count * lanes)
        for timer in (loop, batch)
    )
    sys.stdout.write(
        f"| Blasius batch (ns/lane; loop vs batch) | "
        f"{left:.3f} | {right:.3f} | {left / right:.3f} |\n",
    )
    sys.stdout.write(
        f"Machine: {platform.machine()}, Python {sys.version.split()[0]}, {pyo3.batch_kernel()}\n",
    )


if __name__ == "__main__":
    main()
