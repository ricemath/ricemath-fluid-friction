# pyrmathfluidfriction: notes for Python users

## Number types

The functions accept `float` and `int`. Each calculation returns a `float`.

```python
import pyrmathfluidfriction as friction

assert friction.laminar(1000) == friction.laminar(1000.0)
assert isinstance(friction.laminar(1000), float)
```

## 32-bit forms

Each calculation function has an `_f32` form, for example `colebrook_f32`.
It rounds the inputs to 32 bits and calculates in 32 bits.
It returns the 32-bit result as a `float`.

```python
import pyrmathfluidfriction as friction

print(friction.colebrook(1e5, 1e-4), friction.colebrook_f32(1e5, 1e-4))
```

## Sequences and buffers

The public functions take one value for each parameter. They do not take lists or arrays.
Use a loop or a list comprehension for many values.

```python
import pyrmathfluidfriction as friction

factors = [friction.friction_factor(re, 1e-4) for re in (1e4, 1e5, 1e6)]
assert len(factors) == 3
```

## Batch functions of the pyo3 module

The module `pyrmathfluidfriction._native_pyo3` also has batch functions, for example `friction_factor_batch`.
The package does not export them, and the underscore marks the module as private.
They fill your contiguous buffers, for example `array.array`, and NumPy is not necessary.
A failed item gets NaN and a status code.

## NaN and infinity

A NaN or infinite input raises `InvalidInputError`.
A calculation without a finite positive result raises `NoValueError`.

```python
import pyrmathfluidfriction as friction

try:
    friction.colebrook(float("nan"), 1e-4)
except friction.InvalidInputError as error:
    assert error.input == "re"
```

## Exceptions

The package raises exceptions. It does not return status codes.

| Python class | Also a subclass of | Rust error | C status kind |
|---|---|---|---|
| `InvalidInputError` | `ValueError` | `Error::InvalidInput` | 1 |
| `NoValueError` | `ArithmeticError` | `Error::NoValue` | 2 |
| `UnknownMethodError` | `ValueError` | none (unknown method number) | 6 |

All three are subclasses of `FrictionError`, which has the attributes `status`, `code` and `input`.
For an input error, `status` is the full C status, which also holds the position of the input.
`LibraryNotFoundError` is an `OSError`, and only the import raises it.

```python
import pyrmathfluidfriction as friction

try:
    friction.friction_factor_with(999, 1e5, 1e-4)
except friction.UnknownMethodError as error:
    assert (error.status, error.code) == (6, "unknown_method")
```

## Keyword arguments and defaults

You can give each argument by its name. No argument has a default value.

```python
import pyrmathfluidfriction as friction

friction.friction_factor(re=1e5, ed=1e-4)
```

## Method numbers

`Method` is an `IntEnum` that starts at 0.
`friction_factor_with` accepts a `Method` member or its integer.

```python
import pyrmathfluidfriction as friction

by_name = friction.friction_factor_with(friction.Method.COLEBROOK, 1e5, 1e-4)
assert by_name == friction.friction_factor_with(1, 1e5, 1e-4)
```

## Threads and the GIL

You can call the functions from many threads.
The scalar functions of the pyo3 module keep the GIL during the calculation.
The batch functions of the pyo3 module release the GIL during the calculation.
The `ctypes` layer releases the GIL during each C call.

## The backend in use

The package uses the pyo3 module when it can import it, as in a wheel.
If it cannot, it uses `ctypes` with a [self-built C library](python-install.md#use-a-self-built-c-library).
The private attribute `_BACKEND` shows `pyo3` or `ctypes`.

```python
import pyrmathfluidfriction as friction

print(friction._BACKEND)
```

## Differences from the Rust API

Rust functions return a `Result`. Python functions return a `float` or raise an exception.
Rust selects 32 bits or 64 bits by the number type. Python uses the `_f32` suffix.
Python writes the method names in capitals, for example `Method.SWAMEE_JAIN_1976`.
The function names and the SI units are the same.

## Version and type hints

`__version__` is the version of the Rust calculation core.
The package has type stubs and a `py.typed` marker for type checkers.

## Source package and free-threaded Python

The source package comes from `maturin sdist`, and it holds the Rust sources of the root crate, `capi/` and `python/pyo3/`; it has no built C library, because the pyo3 module keeps the exported C functions (`python/pyo3/src/keep.rs`, written by `tools/gen_keep.py`) and the ctypes layer loads them from the module file as its last place.
The free-threaded wheel is built with `--no-default-features --features free-threaded`, which declares the module with `gil_used = false`; PyO3 supports this only from Python 3.14, so there is no 3.13t wheel.
The workflow `wheels.yml` builds both as artifacts named `extra-...`, so the `publish` job does not take them.
