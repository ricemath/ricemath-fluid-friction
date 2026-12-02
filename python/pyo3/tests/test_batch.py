#!/usr/bin/env python3
# Copyright (c) 2026 Kevin J. Rice
"""Given typed buffers, verify lane parity and atomic validation failures."""

import math
import struct
from array import array

import pytest
import ricemath_fluid_friction_pyo3 as native
from test_dispatch import check


def verify(name: str, inputs: list, kind: str, method: object = None) -> None:
    """When a batch runs, then each lane has scalar bits or its scalar error status."""
    suffix = "_f32" if kind == "f" else ""
    buffers = [array(kind, values) for values in inputs]
    count = len(buffers[0])
    values, statuses = array(kind, [123]) * count, array("i", [123]) * count
    args = [memoryview(buf).toreadonly() if k % 2 else buf for k, buf in enumerate(buffers)]
    prefix = () if method is None else (method,)
    getattr(native, name + "_batch" + suffix)(*prefix, *args, values, statuses)
    for lane in range(count):
        try:
            expected = getattr(native, name + suffix)(*prefix, *(buf[lane] for buf in buffers))
        except native.FrictionError as error:
            check(statuses[lane] == error.status and math.isnan(values[lane]))
        else:
            check(statuses[lane] == 0)
            check(struct.pack(kind, values[lane]) == struct.pack(kind, expected))


@pytest.mark.parametrize("kind", ["d", "f"])
@pytest.mark.parametrize("count", [0, 1, 63, 64, 65, 1000])
def test_batches(kind: str, count: int) -> None:
    """Given chunk boundaries and invalid lanes, then all methods match scalar calls."""
    re = [500 + (1e8 - 500) * k / 999 for k in range(count)]
    ed = [0.05 * k / 999 for k in range(count)]
    for lane in range(0, count, 17):
        re[lane] = float("nan") if lane % 2 else -1
    for lane in range(3, count, 23):
        ed[lane] = -0.001
    verify("friction_factor", [re, ed], kind)
    for index in range(34):
        verify("friction_factor_with", [re, ed], kind, index)
    count = min(count, 200)
    pressure = [[base] * count for base in (0.02, 10, 0.1, 1000, 2)]
    for lane in range(0, count, 2):
        pressure[lane % 5][lane] = (0, -1, float("nan"), float("inf"))[lane % 4]
    verify("darcy_weisbach", pressure, kind)


@pytest.mark.parametrize("kind", ["d", "f"])
@pytest.mark.parametrize("name", ["friction_factor", "friction_factor_with", "darcy_weisbach"])
def test_buffer_errors(kind: str, name: str) -> None:
    """Given invalid buffers, then validation raises before either output changes."""
    function = getattr(native, name + "_batch" + ("_f32" if kind == "f" else ""))
    prefix = (2,) if name == "friction_factor_with" else ()
    count = 5 if name == "darcy_weisbach" else 2
    for position in range(count + 2):
        buffers = [array(kind, [1, 1]) for _ in range(count + 1)] + [array("i", [7, 7])]
        buffers[position].append(9)
        before = [buf.tobytes() for buf in buffers]
        with pytest.raises(native.LengthMismatchError) as caught:
            function(*prefix, *buffers)
        check(isinstance(caught.value, ValueError))
        check((caught.value.expected, caught.value.found) == ((3, 2) if position == 0 else (2, 3)))
        check([buf.tobytes() for buf in buffers] == before)
    for position in range(count + 2):
        for bad in (b"12345678", array("h", [1, 1]), memoryview(array(kind, [1] * 4))[::2]):
            buffers = [array(kind, [1, 1]) for _ in range(count + 1)] + [array("i", [7, 7])]
            buffers[position] = bad
            before = [bytes(buf) for buf in buffers]
            with pytest.raises(BufferError):
                function(*prefix, *buffers)
            check([bytes(buf) for buf in buffers] == before)
    for position in (count, count + 1):
        buffers = [array(kind, [1, 1]) for _ in range(count + 1)] + [array("i", [7, 7])]
        buffers[position] = memoryview(buffers[position]).toreadonly()
        before = [bytes(buf) for buf in buffers]
        with pytest.raises(BufferError):
            function(*prefix, *buffers)
        check([bytes(buf) for buf in buffers] == before)
    check(native.batch_kernel() in ("scalar", "x86-64-v3 avx2", "aarch64 neon"))
