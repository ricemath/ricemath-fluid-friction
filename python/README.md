# pyrmathfluidfriction

**Languages:** [Rust](https://github.com/ricemath/ricemath-fluid-friction/blob/main/README.md) | [Go](https://github.com/ricemath/ricemath-fluid-friction/blob/main/go/README.md) | [Python](https://github.com/ricemath/ricemath-fluid-friction/blob/main/python/README.md) | [JavaScript and TypeScript](https://github.com/ricemath/ricemath-fluid-friction/blob/main/wasm/js/README.md) | [C](https://github.com/ricemath/ricemath-fluid-friction/blob/main/docs/c-api.md) | [R](https://github.com/ricemath/ricemath-fluid-friction/blob/main/r/README.md) | [Perl](https://github.com/ricemath/ricemath-fluid-friction/blob/main/docs/perl.md) | [Java](https://github.com/ricemath/ricemath-fluid-friction/blob/main/java/README.md) | [Ada](https://github.com/ricemath/ricemath-fluid-friction/blob/main/docs/ada.md) | [Kotlin](https://github.com/ricemath/ricemath-fluid-friction/blob/main/kotlin/README.md) | [Fortran](https://github.com/ricemath/ricemath-fluid-friction/blob/main/fortran/README.md) | [MATLAB and Octave](https://github.com/ricemath/ricemath-fluid-friction/blob/main/docs/matlab.md) | [C# and .NET](https://github.com/ricemath/ricemath-fluid-friction/blob/main/csharp/README.md) | [Excel](https://github.com/ricemath/ricemath-fluid-friction/blob/main/docs/excel.md) | [PHP](https://github.com/ricemath/ricemath-fluid-friction/blob/main/php/README.md) | [Swift](https://github.com/ricemath/ricemath-fluid-friction/blob/main/swift/README.md) | [Visual Basic](https://github.com/ricemath/ricemath-fluid-friction/blob/main/vb/README.md) | [COBOL](https://github.com/ricemath/ricemath-fluid-friction/blob/main/cobol/README.md)

Water, oil and air rub against the wall of a pipe when they flow. This rubbing wastes some of the push that moves the fluid. This library tells you how strong the rubbing is. It gives you one number, the *friction factor*. It can also turn that number into a *pressure drop*, which is the pressure that the fluid loses along the pipe. An engineer who sizes a pump, a plumber who picks a pipe size, and a student who does homework can all use it. For example, you can ask: "Water flows at 10 kg every second in a smooth pipe that is 0.1 m wide and 1 m long. How much pressure does it lose?" The answer is about 63.4 Pa.

`pyrmathfluidfriction` is the Python package of this library. You need no knowledge of Rust to use it. The formulas follow the `fluids` library by Caleb Bell.

## Install

```sh
pip install pyrmathfluidfriction
```

Then import the package in your program:

```python
import pyrmathfluidfriction as friction
```

The package needs Python 3.11 or newer.
A wheel is a ready-made package file. It has no runtime dependency. We build wheels for these platforms:

- Linux x86_64
- Linux aarch64
- macOS x86_64
- macOS arm64
- Windows AMD64

Read the [install guide](https://github.com/ricemath/ricemath-fluid-friction/blob/main/docs/python-install.md), the [wheel notes](https://github.com/ricemath/ricemath-fluid-friction/blob/main/docs/python-wheels.md) and the [Python notes](https://github.com/ricemath/ricemath-fluid-friction/blob/main/docs/python-notes.md).

| Platform | Package | State |
| --- | --- | --- |
| Linux, macOS and Windows (Python 3.11 and later) | Wheel (abi3) | On PyPI |
| Other systems that have Rust (for example FreeBSD, riscv64, ppc64le) | Source package | Build from the source when no wheel is available |
| Free-threaded Python 3.14t | Wheel (free-threaded) | Built on release runs; build from source if no wheel is available |

[Try it in a notebook](https://colab.research.google.com/github/ricemath/ricemath-fluid-friction/blob/main/notebooks/first_steps.ipynb).

## Quick start

This program gets a friction factor and a pressure drop. `re` is the Reynolds number. `ed` is the roughness divided by the pipe diameter.

```python
import pyrmathfluidfriction as friction

# Reynolds number and relative roughness (roughness / diameter).
fd = friction.friction_factor(1e5, 1e-4)
print(f"Darcy friction factor: {fd:.6f}")

# Mass flow kg/s, density kg/m³, viscosity Pa·s, diameter m, roughness m, length m.
dp = friction.one_phase_dp(0.6, 1000.0, 1e-3, 0.05, 1e-5, 10.0)
print(f"Pressure drop: {dp:.1f} Pa")
```

The program prints this:

```text
Darcy friction factor: 0.018514
Pressure drop: 262.0 Pa
```

This program shows an error. A negative Reynolds number is not valid:

```python
import pyrmathfluidfriction as friction

try:
    friction.colebrook(-1.0, 1e-4)
except friction.InvalidInputError as error:
    print(f"{error.code}: {error.input}")
```

The program prints this:

```text
invalid_input: re
```

## Number types

Use the same function name for each number type. Python `float` inputs keep the
usual 64-bit result. Integer inputs and `fractions.Fraction` inputs use a checked
ratio conversion. A float beside an integer or a Fraction uses the plain form;
each integer must fit in a float without losing bits. For example, `2**53 + 1`
raises `InvalidInputError`. `bool` inputs raise `TypeError`. A zero denominator is
rejected by `Fraction` itself with `ZeroDivisionError`.

```python
from fractions import Fraction
import pyrmathfluidfriction as friction

print(friction.laminar(128.0))
print(friction.laminar(128))
print(friction.laminar(Fraction(256, 2)))
```

The program prints this:

```text
0.5
0.5
0.5
```

When all real inputs are `numpy.float32`, the same name selects the 32-bit form.
The package never imports NumPy; import it in your program if you use it.
For example, `friction.laminar(numpy.float32(128))` returns `0.5`.
The existing explicit form `friction.laminar_f32(128.0)` also returns `0.5`.
A value outside the finite 32-bit range raises `InvalidInputError` after conversion.
Mixing float32 with other number types uses the plain form.
The `method` argument selects a formula and does not affect number-type selection.

Every scalar function in the shared [number-form list](../docs/number-forms.tsv)
has its listed forms, including the `pipe_pressure_drop` result record.
The list currently has only rounded ratio results for these functions; their
outputs remain floats (or a record of floats). An exact ratio result would be a
`fractions.Fraction`; no scalar binding currently has that result form.
`friction_factor_with_batch`, `friction_factor_batch` and `darcy_weisbach_batch`
have no Python forms: the present scalar binding has no caller-owned array or
output-buffer interface. Use scalar calls for these inputs. Measured-number
support follows the existing uncertainty interface below.

## Functions

Each name links to its section. Each function also has a 32-bit form with the suffix `_f32`, for example `colebrook_f32`.

| Group | Functions |
| --- | --- |
| Exact and limiting solutions | [`laminar`](#laminar), [`colebrook`](#colebrook), [`clamond`](#clamond), [`blasius`](#blasius), [`prandtl_von_karman_nikuradse`](#prandtl_von_karman_nikuradse), [`von_karman`](#von_karman) |
| Explicit correlations (formulas fitted to measured data) | [`moody`](#moody), [`alshul_1952`](#alshul_1952), [`wood_1966`](#wood_1966), [`churchill_1973`](#churchill_1973), [`eck_1973`](#eck_1973), [`jain_1976`](#jain_1976), [`swamee_jain_1976`](#swamee_jain_1976), [`churchill_1977`](#churchill_1977), [`chen_1979`](#chen_1979), [`round_1980`](#round_1980), [`shacham_1980`](#shacham_1980), [`barr_1981`](#barr_1981), [`zigrang_sylvester_1`](#zigrang_sylvester_1), [`zigrang_sylvester_2`](#zigrang_sylvester_2), [`haaland`](#haaland), [`serghides_1`](#serghides_1), [`serghides_2`](#serghides_2), [`tsal_1989`](#tsal_1989), [`manadilli_1997`](#manadilli_1997), [`romeo_2002`](#romeo_2002), [`sonnad_goudar_2006`](#sonnad_goudar_2006), [`rao_kumar_2007`](#rao_kumar_2007), [`buzzelli_2008`](#buzzelli_2008), [`avci_karagoz_2009`](#avci_karagoz_2009), [`papaevangelo_2010`](#papaevangelo_2010), [`brkic_2011_1`](#brkic_2011_1), [`brkic_2011_2`](#brkic_2011_2), [`fang_2011`](#fang_2011) |
| Laminar ducts | [`rectangular_laminar_product`](#rectangular_laminar_product), [`annular_laminar_product`](#annular_laminar_product), [`rectangular_hydraulic_diameter`](#rectangular_hydraulic_diameter), [`annular_hydraulic_diameter`](#annular_hydraulic_diameter) |
| Choosing a method | [`friction_factor`](#friction_factor), [`friction_factor_with`](#friction_factor_with) |
| Pressure drop | [`darcy_weisbach`](#darcy_weisbach), [`one_phase_dp`](#one_phase_dp) |
| Other names | [`Method`](#method), `LAMINAR_TRANSITION_PIPE`, `__version__` |

All functions return a Python `float`. `re` is the Reynolds number. `ed` is the roughness divided by the pipe diameter.

### `laminar`

**In plain words:** Tells you the friction factor for slow, smooth flow. You need it when the Reynolds number is below about 2040.

**Call:** `laminar(re: float) -> float`

**32-bit form:** `laminar_f32(re: float) -> float`

**Inputs:**

| Name | Type | Unit | Meaning | Limits |
| --- | --- | --- | --- | --- |
| `re` | float | none | Reynolds number | It must be a finite number greater than 0. |

**Result:** `float`. The Darcy friction factor, a number with no unit, greater than 0.

**Errors:**

- `InvalidInputError` (also a `ValueError`). Cause: `re` is not a finite number or is 0 or less. Fix: Give each input inside the limits in the table above.
- `NoValueError` (also an `ArithmeticError`). Cause: the formula gives no positive finite number. Fix: Change the inputs. The formula has no finite positive result for them.

**Example:**

```python
from pyrmathfluidfriction import laminar

fd = laminar(1000.0)
print(f"{fd:.6f}")
```

The program prints this:

```text
0.064000
```

**Method:** It divides 64 by the Reynolds number.

### `colebrook`

**In plain words:** Tells you the friction factor for swirling flow in a pipe with a rough wall, from the standard Colebrook equation. Use it when you want the exact answer and not an estimate.

**Call:** `colebrook(re: float, ed: float) -> float`

**32-bit form:** `colebrook_f32(re: float, ed: float) -> float`

**Inputs:**

| Name | Type | Unit | Meaning | Limits |
| --- | --- | --- | --- | --- |
| `re` | float | none | Reynolds number | It must be a finite number greater than 0. |
| `ed` | float | none | relative roughness (roughness divided by pipe diameter) | It must be a finite number of 0 or more. |

**Result:** `float`. The Darcy friction factor, a number with no unit, greater than 0.

**Errors:**

- `InvalidInputError` (also a `ValueError`). Cause: `re` or `ed` is not a finite number, `re` is 0 or less, or `ed` is less than 0. Fix: Give each input inside the limits in the table above.
- `NoValueError` (also an `ArithmeticError`). Cause: the formula gives no positive finite number. Fix: Change the inputs. The formula has no finite positive result for them.

**Example:**

```python
from pyrmathfluidfriction import colebrook

fd = colebrook(1e5, 1e-4)
print(f"{fd:.6f}")
```

The program prints this:

```text
0.018514
```

**Method:** It solves the Colebrook equation with the Lambert W function.

### `clamond`

**In plain words:** Tells you the friction factor for swirling flow. It is almost as exact as `colebrook` and it is faster. It is the best choice for most work.

**Call:** `clamond(re: float, ed: float) -> float`

**32-bit form:** `clamond_f32(re: float, ed: float) -> float`

**Inputs:**

| Name | Type | Unit | Meaning | Limits |
| --- | --- | --- | --- | --- |
| `re` | float | none | Reynolds number | It must be a finite number greater than 0. |
| `ed` | float | none | relative roughness (roughness divided by pipe diameter) | It must be a finite number of 0 or more. |

**Result:** `float`. The Darcy friction factor, a number with no unit, greater than 0.

**Errors:**

- `InvalidInputError` (also a `ValueError`). Cause: `re` or `ed` is not a finite number, `re` is 0 or less, or `ed` is less than 0. Fix: Give each input inside the limits in the table above.
- `NoValueError` (also an `ArithmeticError`). Cause: the formula gives no positive finite number. Fix: Change the inputs. The formula has no finite positive result for them.

**Example:**

```python
from pyrmathfluidfriction import clamond

fd = clamond(1e5, 1e-4)
print(f"{fd:.6f}")
```

The program prints this:

```text
0.018514
```

**Method:** It solves the Colebrook equation with a short, fast series of steps (the method of Clamond).

### `blasius`

**In plain words:** Tells you the friction factor for swirling flow in a smooth pipe, with a simple formula. Use it when the wall is very smooth.

**Call:** `blasius(re: float) -> float`

**32-bit form:** `blasius_f32(re: float) -> float`

**Inputs:**

| Name | Type | Unit | Meaning | Limits |
| --- | --- | --- | --- | --- |
| `re` | float | none | Reynolds number | It must be a finite number greater than 0. The formula was made for 3000 to 200000. |

**Result:** `float`. The Darcy friction factor, a number with no unit, greater than 0. It ignores the roughness.

**Errors:**

- `InvalidInputError` (also a `ValueError`). Cause: `re` is not a finite number or is 0 or less. Fix: Give each input inside the limits in the table above.
- `NoValueError` (also an `ArithmeticError`). Cause: the formula gives no positive finite number. Fix: Change the inputs. The formula has no finite positive result for them.

**Example:**

```python
from pyrmathfluidfriction import blasius

fd = blasius(1e5)
print(f"{fd:.6f}")
```

The program prints this:

```text
0.017792
```

**Method:** It divides 0.3164 by the fourth root of the Reynolds number.

### `prandtl_von_karman_nikuradse`

**In plain words:** Tells you the friction factor for swirling flow in a perfectly smooth pipe, from a well known equation. Use it when you need a smooth-pipe value that is more exact than `blasius`.

**Call:** `prandtl_von_karman_nikuradse(re: float) -> float`

**32-bit form:** `prandtl_von_karman_nikuradse_f32(re: float) -> float`

**Inputs:**

| Name | Type | Unit | Meaning | Limits |
| --- | --- | --- | --- | --- |
| `re` | float | none | Reynolds number | It must be a finite number greater than 0. |

**Result:** `float`. The Darcy friction factor, a number with no unit, greater than 0. It ignores the roughness.

**Errors:**

- `InvalidInputError` (also a `ValueError`). Cause: `re` is not a finite number or is 0 or less. Fix: Give each input inside the limits in the table above.
- `NoValueError` (also an `ArithmeticError`). Cause: the formula gives no positive finite number. Fix: Change the inputs. The formula has no finite positive result for them.

**Example:**

```python
from pyrmathfluidfriction import prandtl_von_karman_nikuradse

fd = prandtl_von_karman_nikuradse(1e5)
print(f"{fd:.6f}")
```

The program prints this:

```text
0.017990
```

**Method:** It solves the Prandtl-von Karman-Nikuradse equation with the Lambert W function.

### `von_karman`

**In plain words:** Tells you the friction factor for a very rough pipe when the flow is extremely fast. At that point only the roughness matters, and the speed does not.

**Call:** `von_karman(ed: float) -> float`

**32-bit form:** `von_karman_f32(ed: float) -> float`

**Inputs:**

| Name | Type | Unit | Meaning | Limits |
| --- | --- | --- | --- | --- |
| `ed` | float | none | relative roughness (roughness divided by pipe diameter) | It must be a finite number of 0 or more. The value 0 gives no result. |

**Result:** `float`. The Darcy friction factor, a number with no unit, greater than 0.

**Errors:**

- `InvalidInputError` (also a `ValueError`). Cause: `ed` is not a finite number or is less than 0. Fix: Give each input inside the limits in the table above.
- `NoValueError` (also an `ArithmeticError`). Cause: the formula gives no positive finite number, for example when `ed` is 0. Fix: Change the inputs. The formula has no finite positive result for them.

**Example:**

```python
from pyrmathfluidfriction import von_karman

fd = von_karman(1e-4)
print(f"{fd:.6f}")
```

The program prints this:

```text
0.011980
```

**Method:** It uses the von Karman equation, which depends only on the relative roughness.

### `moody`

**In plain words:** Tells you the friction factor for swirling flow in a rough pipe, with the formula of Moody (1947). You need it when you want to compare this formula with others, or to repeat a published result.

**Call:** `moody(re: float, ed: float) -> float`

**32-bit form:** `moody_f32(re: float, ed: float) -> float`

**Inputs:**

| Name | Type | Unit | Meaning | Limits |
| --- | --- | --- | --- | --- |
| `re` | float | none | Reynolds number | It must be a finite number greater than 0. Best range: 4000 to 100 million; roughness 0 to below 0.01. |
| `ed` | float | none | relative roughness (roughness divided by pipe diameter) | It must be a finite number of 0 or more. |

**Result:** `float`. The Darcy friction factor, a number with no unit, greater than 0.

**Errors:**

- `InvalidInputError` (also a `ValueError`). Cause: `re` or `ed` is not a finite number, `re` is 0 or less, or `ed` is less than 0. Fix: Give each input inside the limits in the table above.
- `NoValueError` (also an `ArithmeticError`). Cause: the formula gives no positive finite number. Fix: Change the inputs. The formula has no finite positive result for them.

**Example:**

```python
from pyrmathfluidfriction import moody

fd = moody(1e5, 1e-4)
print(f"{fd:.6f}")
```

The program prints this:

```text
0.018092
```

**Method:** It uses the formula of Moody (1947), written as one expression.

### `alshul_1952`

**In plain words:** Tells you the friction factor for swirling flow in a rough pipe, with the formula of Alshul (1952). You need it when you want to compare this formula with others, or to repeat a published result.

**Call:** `alshul_1952(re: float, ed: float) -> float`

**32-bit form:** `alshul_1952_f32(re: float, ed: float) -> float`

**Inputs:**

| Name | Type | Unit | Meaning | Limits |
| --- | --- | --- | --- | --- |
| `re` | float | none | Reynolds number | It must be a finite number greater than 0. The author gave no range. |
| `ed` | float | none | relative roughness (roughness divided by pipe diameter) | It must be a finite number of 0 or more. |

**Result:** `float`. The Darcy friction factor, a number with no unit, greater than 0.

**Errors:**

- `InvalidInputError` (also a `ValueError`). Cause: `re` or `ed` is not a finite number, `re` is 0 or less, or `ed` is less than 0. Fix: Give each input inside the limits in the table above.
- `NoValueError` (also an `ArithmeticError`). Cause: the formula gives no positive finite number. Fix: Change the inputs. The formula has no finite positive result for them.

**Example:**

```python
from pyrmathfluidfriction import alshul_1952

fd = alshul_1952(1e5, 1e-4)
print(f"{fd:.6f}")
```

The program prints this:

```text
0.018383
```

**Method:** It uses the formula of Alshul (1952), written as one expression.

### `wood_1966`

**In plain words:** Tells you the friction factor for swirling flow in a rough pipe, with the formula of Wood (1966). You need it when you want to compare this formula with others, or to repeat a published result.

**Call:** `wood_1966(re: float, ed: float) -> float`

**32-bit form:** `wood_1966_f32(re: float, ed: float) -> float`

**Inputs:**

| Name | Type | Unit | Meaning | Limits |
| --- | --- | --- | --- | --- |
| `re` | float | none | Reynolds number | It must be a finite number greater than 0. Best range: 4000 to 50 million; roughness 0.00001 to 0.04. |
| `ed` | float | none | relative roughness (roughness divided by pipe diameter) | It must be a finite number of 0 or more. |

**Result:** `float`. The Darcy friction factor, a number with no unit, greater than 0.

**Errors:**

- `InvalidInputError` (also a `ValueError`). Cause: `re` or `ed` is not a finite number, `re` is 0 or less, or `ed` is less than 0. Fix: Give each input inside the limits in the table above.
- `NoValueError` (also an `ArithmeticError`). Cause: the formula gives no positive finite number. Fix: Change the inputs. The formula has no finite positive result for them.

**Example:**

```python
from pyrmathfluidfriction import wood_1966

fd = wood_1966(1e5, 1e-4)
print(f"{fd:.6f}")
```

The program prints this:

```text
0.021588
```

**Method:** It uses the formula of Wood (1966), written as one expression.

### `churchill_1973`

**In plain words:** Tells you the friction factor for swirling flow in a rough pipe, with the formula of Churchill (1973). You need it when you want to compare this formula with others, or to repeat a published result.

**Call:** `churchill_1973(re: float, ed: float) -> float`

**32-bit form:** `churchill_1973_f32(re: float, ed: float) -> float`

**Inputs:**

| Name | Type | Unit | Meaning | Limits |
| --- | --- | --- | --- | --- |
| `re` | float | none | Reynolds number | It must be a finite number greater than 0. The author gave no range. |
| `ed` | float | none | relative roughness (roughness divided by pipe diameter) | It must be a finite number of 0 or more. |

**Result:** `float`. The Darcy friction factor, a number with no unit, greater than 0.

**Errors:**

- `InvalidInputError` (also a `ValueError`). Cause: `re` or `ed` is not a finite number, `re` is 0 or less, or `ed` is less than 0. Fix: Give each input inside the limits in the table above.
- `NoValueError` (also an `ArithmeticError`). Cause: the formula gives no positive finite number. Fix: Change the inputs. The formula has no finite positive result for them.

**Example:**

```python
from pyrmathfluidfriction import churchill_1973

fd = churchill_1973(1e5, 1e-4)
print(f"{fd:.6f}")
```

The program prints this:

```text
0.018467
```

**Method:** It uses the formula of Churchill (1973), written as one expression.

### `eck_1973`

**In plain words:** Tells you the friction factor for swirling flow in a rough pipe, with the formula of Eck (1973). You need it when you want to compare this formula with others, or to repeat a published result.

**Call:** `eck_1973(re: float, ed: float) -> float`

**32-bit form:** `eck_1973_f32(re: float, ed: float) -> float`

**Inputs:**

| Name | Type | Unit | Meaning | Limits |
| --- | --- | --- | --- | --- |
| `re` | float | none | Reynolds number | It must be a finite number greater than 0. The author gave no range. |
| `ed` | float | none | relative roughness (roughness divided by pipe diameter) | It must be a finite number of 0 or more. |

**Result:** `float`. The Darcy friction factor, a number with no unit, greater than 0.

**Errors:**

- `InvalidInputError` (also a `ValueError`). Cause: `re` or `ed` is not a finite number, `re` is 0 or less, or `ed` is less than 0. Fix: Give each input inside the limits in the table above.
- `NoValueError` (also an `ArithmeticError`). Cause: the formula gives no positive finite number. Fix: Change the inputs. The formula has no finite positive result for them.

**Example:**

```python
from pyrmathfluidfriction import eck_1973

fd = eck_1973(1e5, 1e-4)
print(f"{fd:.6f}")
```

The program prints this:

```text
0.017757
```

**Method:** It uses the formula of Eck (1973), written as one expression.

### `jain_1976`

**In plain words:** Tells you the friction factor for swirling flow in a rough pipe, with the formula of Jain (1976). You need it when you want to compare this formula with others, or to repeat a published result.

**Call:** `jain_1976(re: float, ed: float) -> float`

**32-bit form:** `jain_1976_f32(re: float, ed: float) -> float`

**Inputs:**

| Name | Type | Unit | Meaning | Limits |
| --- | --- | --- | --- | --- |
| `re` | float | none | Reynolds number | It must be a finite number greater than 0. Best range: 5000 to 10 million; roughness 0.00004 to 0.05. |
| `ed` | float | none | relative roughness (roughness divided by pipe diameter) | It must be a finite number of 0 or more. |

**Result:** `float`. The Darcy friction factor, a number with no unit, greater than 0.

**Errors:**

- `InvalidInputError` (also a `ValueError`). Cause: `re` or `ed` is not a finite number, `re` is 0 or less, or `ed` is less than 0. Fix: Give each input inside the limits in the table above.
- `NoValueError` (also an `ArithmeticError`). Cause: the formula gives no positive finite number. Fix: Change the inputs. The formula has no finite positive result for them.

**Example:**

```python
from pyrmathfluidfriction import jain_1976

fd = jain_1976(1e5, 1e-4)
print(f"{fd:.6f}")
```

The program prints this:

```text
0.018437
```

**Method:** It uses the formula of Jain (1976), written as one expression.

### `swamee_jain_1976`

**In plain words:** Tells you the friction factor for swirling flow in a rough pipe, with the formula of Swamee and Jain (1976). You need it when you want to compare this formula with others, or to repeat a published result.

**Call:** `swamee_jain_1976(re: float, ed: float) -> float`

**32-bit form:** `swamee_jain_1976_f32(re: float, ed: float) -> float`

**Inputs:**

| Name | Type | Unit | Meaning | Limits |
| --- | --- | --- | --- | --- |
| `re` | float | none | Reynolds number | It must be a finite number greater than 0. Best range: 5000 to 100 million; roughness 0.000001 to 0.05. |
| `ed` | float | none | relative roughness (roughness divided by pipe diameter) | It must be a finite number of 0 or more. |

**Result:** `float`. The Darcy friction factor, a number with no unit, greater than 0.

**Errors:**

- `InvalidInputError` (also a `ValueError`). Cause: `re` or `ed` is not a finite number, `re` is 0 or less, or `ed` is less than 0. Fix: Give each input inside the limits in the table above.
- `NoValueError` (also an `ArithmeticError`). Cause: the formula gives no positive finite number. Fix: Change the inputs. The formula has no finite positive result for them.

**Example:**

```python
from pyrmathfluidfriction import swamee_jain_1976

fd = swamee_jain_1976(1e5, 1e-4)
print(f"{fd:.6f}")
```

The program prints this:

```text
0.018452
```

**Method:** It uses the formula of Swamee and Jain (1976), written as one expression.

### `churchill_1977`

**In plain words:** Tells you the friction factor for swirling flow in a rough pipe, with the formula of Churchill (1977). You need it when you want to compare this formula with others, or to repeat a published result.

**Call:** `churchill_1977(re: float, ed: float) -> float`

**32-bit form:** `churchill_1977_f32(re: float, ed: float) -> float`

**Inputs:**

| Name | Type | Unit | Meaning | Limits |
| --- | --- | --- | --- | --- |
| `re` | float | none | Reynolds number | It must be a finite number greater than 0. The author gave no range. |
| `ed` | float | none | relative roughness (roughness divided by pipe diameter) | It must be a finite number of 0 or more. |

**Result:** `float`. The Darcy friction factor, a number with no unit, greater than 0.

**Errors:**

- `InvalidInputError` (also a `ValueError`). Cause: `re` or `ed` is not a finite number, `re` is 0 or less, or `ed` is less than 0. Fix: Give each input inside the limits in the table above.
- `NoValueError` (also an `ArithmeticError`). Cause: the formula gives no positive finite number. Fix: Change the inputs. The formula has no finite positive result for them.

**Example:**

```python
from pyrmathfluidfriction import churchill_1977

fd = churchill_1977(1e5, 1e-4)
print(f"{fd:.6f}")
```

The program prints this:

```text
0.018463
```

**Method:** It uses the formula of Churchill (1977), written as one expression.

### `chen_1979`

**In plain words:** Tells you the friction factor for swirling flow in a rough pipe, with the formula of Chen (1979). You need it when you want to compare this formula with others, or to repeat a published result.

**Call:** `chen_1979(re: float, ed: float) -> float`

**32-bit form:** `chen_1979_f32(re: float, ed: float) -> float`

**Inputs:**

| Name | Type | Unit | Meaning | Limits |
| --- | --- | --- | --- | --- |
| `re` | float | none | Reynolds number | It must be a finite number greater than 0. Best range: 4000 to 400 million; roughness 0.0000001 to 0.05. |
| `ed` | float | none | relative roughness (roughness divided by pipe diameter) | It must be a finite number of 0 or more. |

**Result:** `float`. The Darcy friction factor, a number with no unit, greater than 0.

**Errors:**

- `InvalidInputError` (also a `ValueError`). Cause: `re` or `ed` is not a finite number, `re` is 0 or less, or `ed` is less than 0. Fix: Give each input inside the limits in the table above.
- `NoValueError` (also an `ArithmeticError`). Cause: the formula gives no positive finite number. Fix: Change the inputs. The formula has no finite positive result for them.

**Example:**

```python
from pyrmathfluidfriction import chen_1979

fd = chen_1979(1e5, 1e-4)
print(f"{fd:.6f}")
```

The program prints this:

```text
0.018553
```

**Method:** It uses the formula of Chen (1979), written as one expression.

### `round_1980`

**In plain words:** Tells you the friction factor for swirling flow in a rough pipe, with the formula of Round (1980). You need it when you want to compare this formula with others, or to repeat a published result.

**Call:** `round_1980(re: float, ed: float) -> float`

**32-bit form:** `round_1980_f32(re: float, ed: float) -> float`

**Inputs:**

| Name | Type | Unit | Meaning | Limits |
| --- | --- | --- | --- | --- |
| `re` | float | none | Reynolds number | It must be a finite number greater than 0. Best range: 4000 to 400 million; roughness 0 to 0.05. |
| `ed` | float | none | relative roughness (roughness divided by pipe diameter) | It must be a finite number of 0 or more. |

**Result:** `float`. The Darcy friction factor, a number with no unit, greater than 0.

**Errors:**

- `InvalidInputError` (also a `ValueError`). Cause: `re` or `ed` is not a finite number, `re` is 0 or less, or `ed` is less than 0. Fix: Give each input inside the limits in the table above.
- `NoValueError` (also an `ArithmeticError`). Cause: the formula gives no positive finite number. Fix: Change the inputs. The formula has no finite positive result for them.

**Example:**

```python
from pyrmathfluidfriction import round_1980

fd = round_1980(1e5, 1e-4)
print(f"{fd:.6f}")
```

The program prints this:

```text
0.018315
```

**Method:** It uses the formula of Round (1980), written as one expression.

### `shacham_1980`

**In plain words:** Tells you the friction factor for swirling flow in a rough pipe, with the formula of Shacham (1980). You need it when you want to compare this formula with others, or to repeat a published result.

**Call:** `shacham_1980(re: float, ed: float) -> float`

**32-bit form:** `shacham_1980_f32(re: float, ed: float) -> float`

**Inputs:**

| Name | Type | Unit | Meaning | Limits |
| --- | --- | --- | --- | --- |
| `re` | float | none | Reynolds number | It must be a finite number greater than 0. Best range: 4000 to 400 million. |
| `ed` | float | none | relative roughness (roughness divided by pipe diameter) | It must be a finite number of 0 or more. |

**Result:** `float`. The Darcy friction factor, a number with no unit, greater than 0.

**Errors:**

- `InvalidInputError` (also a `ValueError`). Cause: `re` or `ed` is not a finite number, `re` is 0 or less, or `ed` is less than 0. Fix: Give each input inside the limits in the table above.
- `NoValueError` (also an `ArithmeticError`). Cause: the formula gives no positive finite number. Fix: Change the inputs. The formula has no finite positive result for them.

**Example:**

```python
from pyrmathfluidfriction import shacham_1980

fd = shacham_1980(1e5, 1e-4)
print(f"{fd:.6f}")
```

The program prints this:

```text
0.018606
```

**Method:** It uses the formula of Shacham (1980), written as one expression.

### `barr_1981`

**In plain words:** Tells you the friction factor for swirling flow in a rough pipe, with the formula of Barr (1981). You need it when you want to compare this formula with others, or to repeat a published result.

**Call:** `barr_1981(re: float, ed: float) -> float`

**32-bit form:** `barr_1981_f32(re: float, ed: float) -> float`

**Inputs:**

| Name | Type | Unit | Meaning | Limits |
| --- | --- | --- | --- | --- |
| `re` | float | none | Reynolds number | It must be a finite number greater than 0. The author gave no range. |
| `ed` | float | none | relative roughness (roughness divided by pipe diameter) | It must be a finite number of 0 or more. |

**Result:** `float`. The Darcy friction factor, a number with no unit, greater than 0.

**Errors:**

- `InvalidInputError` (also a `ValueError`). Cause: `re` or `ed` is not a finite number, `re` is 0 or less, or `ed` is less than 0. Fix: Give each input inside the limits in the table above.
- `NoValueError` (also an `ArithmeticError`). Cause: the formula gives no positive finite number. Fix: Change the inputs. The formula has no finite positive result for them.

**Example:**

```python
from pyrmathfluidfriction import barr_1981

fd = barr_1981(1e5, 1e-4)
print(f"{fd:.6f}")
```

The program prints this:

```text
0.018498
```

**Method:** It uses the formula of Barr (1981), written as one expression.

### `zigrang_sylvester_1`

**In plain words:** Tells you the friction factor for swirling flow in a rough pipe, with the formula of Zigrang and Sylvester (1982), first formula. You need it when you want to compare this formula with others, or to repeat a published result.

**Call:** `zigrang_sylvester_1(re: float, ed: float) -> float`

**32-bit form:** `zigrang_sylvester_1_f32(re: float, ed: float) -> float`

**Inputs:**

| Name | Type | Unit | Meaning | Limits |
| --- | --- | --- | --- | --- |
| `re` | float | none | Reynolds number | It must be a finite number greater than 0. Best range: 4000 to 100 million; roughness 0.00004 to 0.05. |
| `ed` | float | none | relative roughness (roughness divided by pipe diameter) | It must be a finite number of 0 or more. |

**Result:** `float`. The Darcy friction factor, a number with no unit, greater than 0.

**Errors:**

- `InvalidInputError` (also a `ValueError`). Cause: `re` or `ed` is not a finite number, `re` is 0 or less, or `ed` is less than 0. Fix: Give each input inside the limits in the table above.
- `NoValueError` (also an `ArithmeticError`). Cause: the formula gives no positive finite number. Fix: Change the inputs. The formula has no finite positive result for them.

**Example:**

```python
from pyrmathfluidfriction import zigrang_sylvester_1

fd = zigrang_sylvester_1(1e5, 1e-4)
print(f"{fd:.6f}")
```

The program prints this:

```text
0.018647
```

**Method:** It uses the formula of Zigrang and Sylvester (1982), first formula, written as one expression.

### `zigrang_sylvester_2`

**In plain words:** Tells you the friction factor for swirling flow in a rough pipe, with the formula of Zigrang and Sylvester (1982), second formula. You need it when you want to compare this formula with others, or to repeat a published result.

**Call:** `zigrang_sylvester_2(re: float, ed: float) -> float`

**32-bit form:** `zigrang_sylvester_2_f32(re: float, ed: float) -> float`

**Inputs:**

| Name | Type | Unit | Meaning | Limits |
| --- | --- | --- | --- | --- |
| `re` | float | none | Reynolds number | It must be a finite number greater than 0. Best range: 4000 to 100 million; roughness 0.00004 to 0.05. |
| `ed` | float | none | relative roughness (roughness divided by pipe diameter) | It must be a finite number of 0 or more. |

**Result:** `float`. The Darcy friction factor, a number with no unit, greater than 0.

**Errors:**

- `InvalidInputError` (also a `ValueError`). Cause: `re` or `ed` is not a finite number, `re` is 0 or less, or `ed` is less than 0. Fix: Give each input inside the limits in the table above.
- `NoValueError` (also an `ArithmeticError`). Cause: the formula gives no positive finite number. Fix: Change the inputs. The formula has no finite positive result for them.

**Example:**

```python
from pyrmathfluidfriction import zigrang_sylvester_2

fd = zigrang_sylvester_2(1e5, 1e-4)
print(f"{fd:.6f}")
```

The program prints this:

```text
0.018500
```

**Method:** It uses the formula of Zigrang and Sylvester (1982), second formula, written as one expression.

### `haaland`

**In plain words:** Tells you the friction factor for swirling flow in a rough pipe, with the formula of Haaland (1983). You need it when you want to compare this formula with others, or to repeat a published result.

**Call:** `haaland(re: float, ed: float) -> float`

**32-bit form:** `haaland_f32(re: float, ed: float) -> float`

**Inputs:**

| Name | Type | Unit | Meaning | Limits |
| --- | --- | --- | --- | --- |
| `re` | float | none | Reynolds number | It must be a finite number greater than 0. Best range: 4000 to 100 million; roughness 0.000001 to 0.05. |
| `ed` | float | none | relative roughness (roughness divided by pipe diameter) | It must be a finite number of 0 or more. |

**Result:** `float`. The Darcy friction factor, a number with no unit, greater than 0.

**Errors:**

- `InvalidInputError` (also a `ValueError`). Cause: `re` or `ed` is not a finite number, `re` is 0 or less, or `ed` is less than 0. Fix: Give each input inside the limits in the table above.
- `NoValueError` (also an `ArithmeticError`). Cause: the formula gives no positive finite number. Fix: Change the inputs. The formula has no finite positive result for them.

**Example:**

```python
from pyrmathfluidfriction import haaland

fd = haaland(1e5, 1e-4)
print(f"{fd:.6f}")
```

The program prints this:

```text
0.018265
```

**Method:** It uses the formula of Haaland (1983), written as one expression.

### `serghides_1`

**In plain words:** Tells you the friction factor for swirling flow in a rough pipe, with the formula of Serghides (1984), first formula. You need it when you want to compare this formula with others, or to repeat a published result.

**Call:** `serghides_1(re: float, ed: float) -> float`

**32-bit form:** `serghides_1_f32(re: float, ed: float) -> float`

**Inputs:**

| Name | Type | Unit | Meaning | Limits |
| --- | --- | --- | --- | --- |
| `re` | float | none | Reynolds number | It must be a finite number greater than 0. The author gave no range. |
| `ed` | float | none | relative roughness (roughness divided by pipe diameter) | It must be a finite number of 0 or more. |

**Result:** `float`. The Darcy friction factor, a number with no unit, greater than 0.

**Errors:**

- `InvalidInputError` (also a `ValueError`). Cause: `re` or `ed` is not a finite number, `re` is 0 or less, or `ed` is less than 0. Fix: Give each input inside the limits in the table above.
- `NoValueError` (also an `ArithmeticError`). Cause: the formula gives no positive finite number. Fix: Change the inputs. The formula has no finite positive result for them.

**Example:**

```python
from pyrmathfluidfriction import serghides_1

fd = serghides_1(1e5, 1e-4)
print(f"{fd:.6f}")
```

The program prints this:

```text
0.018514
```

**Method:** It uses the formula of Serghides (1984), first formula, written as one expression.

### `serghides_2`

**In plain words:** Tells you the friction factor for swirling flow in a rough pipe, with the formula of Serghides (1984), second formula. You need it when you want to compare this formula with others, or to repeat a published result.

**Call:** `serghides_2(re: float, ed: float) -> float`

**32-bit form:** `serghides_2_f32(re: float, ed: float) -> float`

**Inputs:**

| Name | Type | Unit | Meaning | Limits |
| --- | --- | --- | --- | --- |
| `re` | float | none | Reynolds number | It must be a finite number greater than 0. The author gave no range. |
| `ed` | float | none | relative roughness (roughness divided by pipe diameter) | It must be a finite number of 0 or more. |

**Result:** `float`. The Darcy friction factor, a number with no unit, greater than 0.

**Errors:**

- `InvalidInputError` (also a `ValueError`). Cause: `re` or `ed` is not a finite number, `re` is 0 or less, or `ed` is less than 0. Fix: Give each input inside the limits in the table above.
- `NoValueError` (also an `ArithmeticError`). Cause: the formula gives no positive finite number. Fix: Change the inputs. The formula has no finite positive result for them.

**Example:**

```python
from pyrmathfluidfriction import serghides_2

fd = serghides_2(1e5, 1e-4)
print(f"{fd:.6f}")
```

The program prints this:

```text
0.018486
```

**Method:** It uses the formula of Serghides (1984), second formula, written as one expression.

### `tsal_1989`

**In plain words:** Tells you the friction factor for swirling flow in a rough pipe, with the formula of Tsal (1989). You need it when you want to compare this formula with others, or to repeat a published result.

**Call:** `tsal_1989(re: float, ed: float) -> float`

**32-bit form:** `tsal_1989_f32(re: float, ed: float) -> float`

**Inputs:**

| Name | Type | Unit | Meaning | Limits |
| --- | --- | --- | --- | --- |
| `re` | float | none | Reynolds number | It must be a finite number greater than 0. Best range: 4000 to 100 million; roughness 0 to 0.05. |
| `ed` | float | none | relative roughness (roughness divided by pipe diameter) | It must be a finite number of 0 or more. |

**Result:** `float`. The Darcy friction factor, a number with no unit, greater than 0.

**Errors:**

- `InvalidInputError` (also a `ValueError`). Cause: `re` or `ed` is not a finite number, `re` is 0 or less, or `ed` is less than 0. Fix: Give each input inside the limits in the table above.
- `NoValueError` (also an `ArithmeticError`). Cause: the formula gives no positive finite number. Fix: Change the inputs. The formula has no finite positive result for them.

**Example:**

```python
from pyrmathfluidfriction import tsal_1989

fd = tsal_1989(1e5, 1e-4)
print(f"{fd:.6f}")
```

The program prints this:

```text
0.018383
```

**Method:** It uses the formula of Tsal (1989), written as one expression.

### `manadilli_1997`

**In plain words:** Tells you the friction factor for swirling flow in a rough pipe, with the formula of Manadilli (1997). You need it when you want to compare this formula with others, or to repeat a published result.

**Call:** `manadilli_1997(re: float, ed: float) -> float`

**32-bit form:** `manadilli_1997_f32(re: float, ed: float) -> float`

**Inputs:**

| Name | Type | Unit | Meaning | Limits |
| --- | --- | --- | --- | --- |
| `re` | float | none | Reynolds number | It must be a finite number greater than 0. Best range: 5245 to 100 million; roughness 0 to 0.05. |
| `ed` | float | none | relative roughness (roughness divided by pipe diameter) | It must be a finite number of 0 or more. |

**Result:** `float`. The Darcy friction factor, a number with no unit, greater than 0.

**Errors:**

- `InvalidInputError` (also a `ValueError`). Cause: `re` or `ed` is not a finite number, `re` is 0 or less, or `ed` is less than 0. Fix: Give each input inside the limits in the table above.
- `NoValueError` (also an `ArithmeticError`). Cause: the formula gives no positive finite number. Fix: Change the inputs. The formula has no finite positive result for them.

**Example:**

```python
from pyrmathfluidfriction import manadilli_1997

fd = manadilli_1997(1e5, 1e-4)
print(f"{fd:.6f}")
```

The program prints this:

```text
0.018570
```

**Method:** It uses the formula of Manadilli (1997), written as one expression.

### `romeo_2002`

**In plain words:** Tells you the friction factor for swirling flow in a rough pipe, with the formula of Romeo (2002). You need it when you want to compare this formula with others, or to repeat a published result.

**Call:** `romeo_2002(re: float, ed: float) -> float`

**32-bit form:** `romeo_2002_f32(re: float, ed: float) -> float`

**Inputs:**

| Name | Type | Unit | Meaning | Limits |
| --- | --- | --- | --- | --- |
| `re` | float | none | Reynolds number | It must be a finite number greater than 0. Best range: 3000 to 150 million; roughness 0 to 0.05. |
| `ed` | float | none | relative roughness (roughness divided by pipe diameter) | It must be a finite number of 0 or more. |

**Result:** `float`. The Darcy friction factor, a number with no unit, greater than 0.

**Errors:**

- `InvalidInputError` (also a `ValueError`). Cause: `re` or `ed` is not a finite number, `re` is 0 or less, or `ed` is less than 0. Fix: Give each input inside the limits in the table above.
- `NoValueError` (also an `ArithmeticError`). Cause: the formula gives no positive finite number. Fix: Change the inputs. The formula has no finite positive result for them.

**Example:**

```python
from pyrmathfluidfriction import romeo_2002

fd = romeo_2002(1e5, 1e-4)
print(f"{fd:.6f}")
```

The program prints this:

```text
0.018530
```

**Method:** It uses the formula of Romeo (2002), written as one expression.

### `sonnad_goudar_2006`

**In plain words:** Tells you the friction factor for swirling flow in a rough pipe, with the formula of Sonnad and Goudar (2006). You need it when you want to compare this formula with others, or to repeat a published result.

**Call:** `sonnad_goudar_2006(re: float, ed: float) -> float`

**32-bit form:** `sonnad_goudar_2006_f32(re: float, ed: float) -> float`

**Inputs:**

| Name | Type | Unit | Meaning | Limits |
| --- | --- | --- | --- | --- |
| `re` | float | none | Reynolds number | It must be a finite number greater than 0. Best range: 4000 to 100 million; roughness 0.000001 to 0.05. |
| `ed` | float | none | relative roughness (roughness divided by pipe diameter) | It must be a finite number of 0 or more. |

**Result:** `float`. The Darcy friction factor, a number with no unit, greater than 0.

**Errors:**

- `InvalidInputError` (also a `ValueError`). Cause: `re` or `ed` is not a finite number, `re` is 0 or less, or `ed` is less than 0. Fix: Give each input inside the limits in the table above.
- `NoValueError` (also an `ArithmeticError`). Cause: the formula gives no positive finite number. Fix: Change the inputs. The formula has no finite positive result for them.

**Example:**

```python
from pyrmathfluidfriction import sonnad_goudar_2006

fd = sonnad_goudar_2006(1e5, 1e-4)
print(f"{fd:.6f}")
```

The program prints this:

```text
0.018597
```

**Method:** It uses the formula of Sonnad and Goudar (2006), written as one expression.

### `rao_kumar_2007`

**In plain words:** Tells you the friction factor for swirling flow in a rough pipe, with the formula of Rao and Kumar (2007). You need it when you want to compare this formula with others, or to repeat a published result.

**Call:** `rao_kumar_2007(re: float, ed: float) -> float`

**32-bit form:** `rao_kumar_2007_f32(re: float, ed: float) -> float`

**Inputs:**

| Name | Type | Unit | Meaning | Limits |
| --- | --- | --- | --- | --- |
| `re` | float | none | Reynolds number | It must be a finite number greater than 0. The author gave no range. |
| `ed` | float | none | relative roughness (roughness divided by pipe diameter) | It must be a finite number of 0 or more. |

**Result:** `float`. The Darcy friction factor, a number with no unit, greater than 0.

**Errors:**

- `InvalidInputError` (also a `ValueError`). Cause: `re` or `ed` is not a finite number, `re` is 0 or less, or `ed` is less than 0. Fix: Give each input inside the limits in the table above.
- `NoValueError` (also an `ArithmeticError`). Cause: the formula gives no positive finite number. Fix: Change the inputs. The formula has no finite positive result for them.

**Example:**

```python
from pyrmathfluidfriction import rao_kumar_2007

fd = rao_kumar_2007(1e5, 1e-4)
print(f"{fd:.6f}")
```

The program prints this:

```text
0.011978
```

**Method:** It uses the formula of Rao and Kumar (2007), written as one expression.

### `buzzelli_2008`

**In plain words:** Tells you the friction factor for swirling flow in a rough pipe, with the formula of Buzzelli (2008). You need it when you want to compare this formula with others, or to repeat a published result.

**Call:** `buzzelli_2008(re: float, ed: float) -> float`

**32-bit form:** `buzzelli_2008_f32(re: float, ed: float) -> float`

**Inputs:**

| Name | Type | Unit | Meaning | Limits |
| --- | --- | --- | --- | --- |
| `re` | float | none | Reynolds number | It must be a finite number greater than 0. The author gave no range. |
| `ed` | float | none | relative roughness (roughness divided by pipe diameter) | It must be a finite number of 0 or more. |

**Result:** `float`. The Darcy friction factor, a number with no unit, greater than 0.

**Errors:**

- `InvalidInputError` (also a `ValueError`). Cause: `re` or `ed` is not a finite number, `re` is 0 or less, or `ed` is less than 0. Fix: Give each input inside the limits in the table above.
- `NoValueError` (also an `ArithmeticError`). Cause: the formula gives no positive finite number. Fix: Change the inputs. The formula has no finite positive result for them.

**Example:**

```python
from pyrmathfluidfriction import buzzelli_2008

fd = buzzelli_2008(1e5, 1e-4)
print(f"{fd:.6f}")
```

The program prints this:

```text
0.018514
```

**Method:** It uses the formula of Buzzelli (2008), written as one expression.

### `avci_karagoz_2009`

**In plain words:** Tells you the friction factor for swirling flow in a rough pipe, with the formula of Avci and Karagoz (2009). You need it when you want to compare this formula with others, or to repeat a published result.

**Call:** `avci_karagoz_2009(re: float, ed: float) -> float`

**32-bit form:** `avci_karagoz_2009_f32(re: float, ed: float) -> float`

**Inputs:**

| Name | Type | Unit | Meaning | Limits |
| --- | --- | --- | --- | --- |
| `re` | float | none | Reynolds number | It must be a finite number greater than 0. The author gave no range. |
| `ed` | float | none | relative roughness (roughness divided by pipe diameter) | It must be a finite number of 0 or more. |

**Result:** `float`. The Darcy friction factor, a number with no unit, greater than 0.

**Errors:**

- `InvalidInputError` (also a `ValueError`). Cause: `re` or `ed` is not a finite number, `re` is 0 or less, or `ed` is less than 0. Fix: Give each input inside the limits in the table above.
- `NoValueError` (also an `ArithmeticError`). Cause: the formula gives no positive finite number. Fix: Change the inputs. The formula has no finite positive result for them.

**Example:**

```python
from pyrmathfluidfriction import avci_karagoz_2009

fd = avci_karagoz_2009(1e5, 1e-4)
print(f"{fd:.6f}")
```

The program prints this:

```text
0.018571
```

**Method:** It uses the formula of Avci and Karagoz (2009), written as one expression.

### `papaevangelo_2010`

**In plain words:** Tells you the friction factor for swirling flow in a rough pipe, with the formula of Papaevangelo (2010). You need it when you want to compare this formula with others, or to repeat a published result.

**Call:** `papaevangelo_2010(re: float, ed: float) -> float`

**32-bit form:** `papaevangelo_2010_f32(re: float, ed: float) -> float`

**Inputs:**

| Name | Type | Unit | Meaning | Limits |
| --- | --- | --- | --- | --- |
| `re` | float | none | Reynolds number | It must be a finite number greater than 0. Best range: 10000 to 10 million; roughness 0.00001 to 0.001. |
| `ed` | float | none | relative roughness (roughness divided by pipe diameter) | It must be a finite number of 0 or more. |

**Result:** `float`. The Darcy friction factor, a number with no unit, greater than 0.

**Errors:**

- `InvalidInputError` (also a `ValueError`). Cause: `re` or `ed` is not a finite number, `re` is 0 or less, or `ed` is less than 0. Fix: Give each input inside the limits in the table above.
- `NoValueError` (also an `ArithmeticError`). Cause: the formula gives no positive finite number. Fix: Change the inputs. The formula has no finite positive result for them.

**Example:**

```python
from pyrmathfluidfriction import papaevangelo_2010

fd = papaevangelo_2010(1e5, 1e-4)
print(f"{fd:.6f}")
```

The program prints this:

```text
0.018525
```

**Method:** It uses the formula of Papaevangelo (2010), written as one expression.

### `brkic_2011_1`

**In plain words:** Tells you the friction factor for swirling flow in a rough pipe, with the formula of Brkic (2011), first formula. You need it when you want to compare this formula with others, or to repeat a published result.

**Call:** `brkic_2011_1(re: float, ed: float) -> float`

**32-bit form:** `brkic_2011_1_f32(re: float, ed: float) -> float`

**Inputs:**

| Name | Type | Unit | Meaning | Limits |
| --- | --- | --- | --- | --- |
| `re` | float | none | Reynolds number | It must be a finite number greater than 0. The author gave no range. |
| `ed` | float | none | relative roughness (roughness divided by pipe diameter) | It must be a finite number of 0 or more. |

**Result:** `float`. The Darcy friction factor, a number with no unit, greater than 0.

**Errors:**

- `InvalidInputError` (also a `ValueError`). Cause: `re` or `ed` is not a finite number, `re` is 0 or less, or `ed` is less than 0. Fix: Give each input inside the limits in the table above.
- `NoValueError` (also an `ArithmeticError`). Cause: the formula gives no positive finite number. Fix: Change the inputs. The formula has no finite positive result for them.

**Example:**

```python
from pyrmathfluidfriction import brkic_2011_1

fd = brkic_2011_1(1e5, 1e-4)
print(f"{fd:.6f}")
```

The program prints this:

```text
0.018125
```

**Method:** It uses the formula of Brkic (2011), first formula, written as one expression.

### `brkic_2011_2`

**In plain words:** Tells you the friction factor for swirling flow in a rough pipe, with the formula of Brkic (2011), second formula. You need it when you want to compare this formula with others, or to repeat a published result.

**Call:** `brkic_2011_2(re: float, ed: float) -> float`

**32-bit form:** `brkic_2011_2_f32(re: float, ed: float) -> float`

**Inputs:**

| Name | Type | Unit | Meaning | Limits |
| --- | --- | --- | --- | --- |
| `re` | float | none | Reynolds number | It must be a finite number greater than 0. The author gave no range. |
| `ed` | float | none | relative roughness (roughness divided by pipe diameter) | It must be a finite number of 0 or more. |

**Result:** `float`. The Darcy friction factor, a number with no unit, greater than 0.

**Errors:**

- `InvalidInputError` (also a `ValueError`). Cause: `re` or `ed` is not a finite number, `re` is 0 or less, or `ed` is less than 0. Fix: Give each input inside the limits in the table above.
- `NoValueError` (also an `ArithmeticError`). Cause: the formula gives no positive finite number. Fix: Change the inputs. The formula has no finite positive result for them.

**Example:**

```python
from pyrmathfluidfriction import brkic_2011_2

fd = brkic_2011_2(1e5, 1e-4)
print(f"{fd:.6f}")
```

The program prints this:

```text
0.018620
```

**Method:** It uses the formula of Brkic (2011), second formula, written as one expression.

### `fang_2011`

**In plain words:** Tells you the friction factor for swirling flow in a rough pipe, with the formula of Fang (2011). You need it when you want to compare this formula with others, or to repeat a published result.

**Call:** `fang_2011(re: float, ed: float) -> float`

**32-bit form:** `fang_2011_f32(re: float, ed: float) -> float`

**Inputs:**

| Name | Type | Unit | Meaning | Limits |
| --- | --- | --- | --- | --- |
| `re` | float | none | Reynolds number | It must be a finite number greater than 0. Best range: 3000 to 100 million; roughness 0 to 0.05. |
| `ed` | float | none | relative roughness (roughness divided by pipe diameter) | It must be a finite number of 0 or more. |

**Result:** `float`. The Darcy friction factor, a number with no unit, greater than 0.

**Errors:**

- `InvalidInputError` (also a `ValueError`). Cause: `re` or `ed` is not a finite number, `re` is 0 or less, or `ed` is less than 0. Fix: Give each input inside the limits in the table above.
- `NoValueError` (also an `ArithmeticError`). Cause: the formula gives no positive finite number. Fix: Change the inputs. The formula has no finite positive result for them.

**Example:**

```python
from pyrmathfluidfriction import fang_2011

fd = fang_2011(1e5, 1e-4)
print(f"{fd:.6f}")
```

The program prints this:

```text
0.018481
```

**Method:** It uses the formula of Fang (2011), written as one expression.

### `friction_factor`

**In plain words:** Tells you the friction factor when you do not care which formula is used. It uses the smooth-flow formula for slow flow and the Clamond solution for fast flow.

**Call:** `friction_factor(re: float, ed: float) -> float`

**32-bit form:** `friction_factor_f32(re: float, ed: float) -> float`

**Inputs:**

| Name | Type | Unit | Meaning | Limits |
| --- | --- | --- | --- | --- |
| `re` | float | none | Reynolds number | It must be a finite number greater than 0. |
| `ed` | float | none | relative roughness (roughness divided by pipe diameter) | It must be a finite number of 0 or more. |

**Result:** `float`. The Darcy friction factor, a number with no unit, greater than 0.

**Errors:**

- `InvalidInputError` (also a `ValueError`). Cause: `re` or `ed` is not a finite number, `re` is 0 or less, or `ed` is less than 0. Fix: Give each input inside the limits in the table above.
- `NoValueError` (also an `ArithmeticError`). Cause: the formula gives no positive finite number. Fix: Change the inputs. The formula has no finite positive result for them.

**Example:**

```python
from pyrmathfluidfriction import friction_factor

fd = friction_factor(1e5, 1e-4)
print(f"{fd:.6f}")
```

The program prints this:

```text
0.018514
```

**Method:** It calls `friction_factor_with` with the method `Clamond`.

### `friction_factor_with`

**In plain words:** Tells you the friction factor with the method that you pick. Use it when you want to compare methods or to repeat the work of a book.

**Call:** `friction_factor_with(method: Method | int, re: float, ed: float) -> float`

**32-bit form:** `friction_factor_with_f32(method: Method | int, re: float, ed: float) -> float`

**Inputs:**

| Name | Type | Unit | Meaning | Limits |
| --- | --- | --- | --- | --- |
| `method` | `Method` or `int` | none | the method to use | A member of `Method`, or its integer value from 0 to 33. Another number raises `UnknownMethodError`. |
| `re` | float | none | Reynolds number | It must be a finite number greater than 0. |
| `ed` | float | none | relative roughness (roughness divided by pipe diameter) | It must be a finite number of 0 or more. The function checks it, even when the method does not use it. |

**Result:** `float`. The Darcy friction factor, a number with no unit, greater than 0. Below the Reynolds number 2040 every method gives the laminar value.

**Errors:**

- `InvalidInputError` (also a `ValueError`). Cause: `re` or `ed` is not a finite number, `re` is 0 or less, or `ed` is less than 0. Fix: Give each input inside the limits in the table above.
- `NoValueError` (also an `ArithmeticError`). Cause: the formula gives no positive finite number. Fix: Change the inputs. The formula has no finite positive result for them.
- `UnknownMethodError` (also a `ValueError`). Cause: `method` is an integer that is not a method number. Fix: use a member of `Method`, or a number from 0 to 33.

**Example:**

```python
from pyrmathfluidfriction import Method, friction_factor_with

fd = friction_factor_with(Method.COLEBROOK, 1e5, 1e-4)
print(f"{fd:.6f}")
```

The program prints this:

```text
0.018514
```

**Method:** It checks the inputs, uses the laminar formula below 2040, and calls the chosen function above it.

### `darcy_weisbach`

**In plain words:** Tells you how much pressure the fluid loses along a pipe, when you already know the friction factor and the speed.

**Call:** `darcy_weisbach(fd: float, l: float, d: float, rho: float, v: float) -> float`

**32-bit form:** `darcy_weisbach_f32(fd: float, l: float, d: float, rho: float, v: float) -> float`

**Inputs:**

| Name | Type | Unit | Meaning | Limits |
| --- | --- | --- | --- | --- |
| `fd` | float | none | Darcy friction factor | It must be finite and greater than 0. |
| `l` | float | m | pipe length | It must be finite and greater than 0. |
| `d` | float | m | inside diameter of the pipe | It must be finite and greater than 0. |
| `rho` | float | kg/m³ | fluid density | It must be finite and greater than 0. |
| `v` | float | m/s | mean speed of the fluid | It must be finite and 0 or more. |

**Result:** `float`. The pressure drop in Pa, greater than 0.

**Errors:**

- `InvalidInputError` (also a `ValueError`). Cause: `fd`, `l`, `d` or `rho` is not finite or is 0 or less, or `v` is not finite or is less than 0. Fix: Give each input inside the limits in the table above.
- `NoValueError` (also an `ArithmeticError`). Cause: the result is not positive and finite, for example when `v` is 0. Fix: Change the inputs. The formula has no finite positive result for them.

**Example:**

```python
from pyrmathfluidfriction import darcy_weisbach

dp = darcy_weisbach(0.02, 10.0, 0.05, 1000.0, 2.0)
print(f"{dp:.3f}")
```

The program prints this:

```text
8000.000
```

**Method:** It multiplies the friction factor, the length divided by the diameter, and half of the density times the speed squared.

### `one_phase_dp`

**In plain words:** Tells you how much pressure a single liquid or gas loses along a round pipe, when you know how much flows and what the fluid is.

**Call:** `one_phase_dp(m: float, rho: float, mu: float, d: float, roughness: float, l: float) -> float`

**32-bit form:** `one_phase_dp_f32(m: float, rho: float, mu: float, d: float, roughness: float, l: float) -> float`

**Inputs:**

| Name | Type | Unit | Meaning | Limits |
| --- | --- | --- | --- | --- |
| `m` | float | kg/s | mass flow | It must be finite and greater than 0. |
| `rho` | float | kg/m³ | fluid density | It must be finite and greater than 0. |
| `mu` | float | Pa·s | dynamic viscosity of the fluid | It must be finite and greater than 0. |
| `d` | float | m | inside diameter of the pipe | It must be finite and greater than 0. |
| `roughness` | float | m | wall roughness (not divided by the diameter) | It must be finite and 0 or more. Use 0 for a smooth pipe. |
| `l` | float | m | pipe length | It must be finite and greater than 0. |

**Result:** `float`. The pressure drop in Pa, greater than 0.

**Errors:**

- `InvalidInputError` (also a `ValueError`). Cause: An input is outside its range. Fix: Give each input inside the limits in the table above.
- `NoValueError` (also an `ArithmeticError`). Cause: a value that the function works out, such as the speed, is not finite, or when the result is not positive and finite. Fix: Change the inputs. The formula has no finite positive result for them.

**Example:**

```python
from pyrmathfluidfriction import one_phase_dp

dp = one_phase_dp(0.6, 1000.0, 1e-3, 0.05, 1e-5, 10.0)
print(f"{dp:.3f}")
```

The program prints this:

```text
261.974
```

**Method:** It works out the speed and the Reynolds number, finds the friction factor with `friction_factor`, and then uses `darcy_weisbach`.

### `pipe_pressure_drop`

**In plain words:** Gives you the whole answer for a full straight round pipe in one call: speed, Reynolds number, friction factor, pressure drop, head loss and pumping power. This function is in Rust, C, WebAssembly and Python now.

**Call:** `pipe_pressure_drop(volume_flow: float, density: float, viscosity: float, diameter: float, roughness: float, length: float, gravity: float) -> PipePressureDrop`

**32-bit form:** `pipe_pressure_drop_f32(volume_flow: float, density: float, viscosity: float, diameter: float, roughness: float, length: float, gravity: float) -> PipePressureDrop`

**Inputs:**

| Name | Type | Unit | Meaning | Limits |
| --- | --- | --- | --- | --- |
| `volume_flow` | float | m³/s | volume flow | It must be finite and greater than 0. |
| `density` | float | kg/m³ | fluid density | It must be finite and greater than 0. |
| `viscosity` | float | Pa·s | dynamic viscosity | It must be finite and greater than 0. |
| `diameter` | float | m | inside diameter of the pipe | It must be finite and greater than 0. |
| `roughness` | float | m | absolute wall roughness | It must be finite, 0 or more, and less than the diameter. |
| `length` | float | m | pipe length | It must be finite and greater than 0. |
| `gravity` | float | m/s² | gravity | It must be finite and greater than 0. Give 9.80665 for standard gravity. |

**Result:** `PipePressureDrop`, a frozen record with `velocity` (m/s), `reynolds`, `relative_roughness`, `regime` (`"laminar"` or `"turbulent"`), `friction_factor`, `pressure_drop` (Pa), `head_loss` (m), `pressure_gradient` (Pa/m) and `pumping_power` (W). For measured inputs (a value with an uncertainty) a caller uses `one_phase_dp_u`, `friction_factor_u` and `darcy_weisbach_u`; this function takes plain numbers.

**Errors:**

- `InvalidInputError` (also a `ValueError`). Cause: An input is outside its range; `error.input` names the argument. Fix: Give each input inside the limits in the table above.
- `NoValueError` (also an `ArithmeticError`). Cause: a result is not finite. Fix: Change the inputs.

**Example:**

```python
from pyrmathfluidfriction import pipe_pressure_drop

r = pipe_pressure_drop(
    volume_flow=0.005,
    density=998.2,
    viscosity=1.002e-3,
    diameter=0.08,
    roughness=4.5e-5,
    length=100.0,
    gravity=9.80665,
)
print(r.regime, f"{r.pressure_drop:.3f}")
```

The program prints this:

```text
turbulent 13098.203
```

**Method:** It works out the speed and the Reynolds number, finds the friction factor with `friction_factor`, uses `darcy_weisbach` for the pressure drop, and adds the head loss, the gradient and the hydraulic pumping power.

### `Method`

`Method` is an integer enumeration (`IntEnum`). It has 34 members, numbered 0 to 33. Each member names one way to find the friction factor, for example `Method.COLEBROOK`. Pass a member to `friction_factor_with`. The attribute `name` of a member holds its name, and `value` holds its number.

```python
from pyrmathfluidfriction import Method

print(Method.COLEBROOK.name, Method.COLEBROOK.value, len(Method))
```

The program prints this:

```text
COLEBROOK 1 34
```

`LAMINAR_TRANSITION_PIPE` is a `float` constant. Its value is 2040.0. Below this Reynolds number the flow in a round pipe counts as laminar. `__version__` is a `str`. It holds the version of the calculation core.

### `rectangular_laminar_product`

**In plain words:** Gives the Darcy friction factor times Reynolds number for smooth layers of flow in a rectangular duct.

**Call:** `rectangular_laminar_product(aspect_ratio: float) -> float`

**32-bit form:** `rectangular_laminar_product_f32(aspect_ratio: float) -> float`

**Inputs:** A dimensionless shorter/longer side ratio, finite in [0, 1]. Zero means parallel plates.

**Result:** A dimensionless product. Divide by Reynolds number based on hydraulic diameter to get the Darcy friction factor. This assumes fully developed laminar flow.

**Errors:** `InvalidInputError` when the ratio is nonfinite or outside [0, 1]. Hydraulic diameters also raise `NoValueError` if the result is nonfinite or is 0 or less.

**Example:**

```python
from pyrmathfluidfriction import rectangular_laminar_product

print(f"{rectangular_laminar_product(0.5):.6f}")
```

The program prints this:

```text
62.192225
```

**Method:** It integrates the fully developed laminar velocity series.

### `annular_laminar_product`

**In plain words:** Gives the Darcy friction factor times Reynolds number for smooth layers of flow between concentric round walls.

**Call:** `annular_laminar_product(radius_ratio: float) -> float`

**32-bit form:** `annular_laminar_product_f32(radius_ratio: float) -> float`

**Inputs:** A dimensionless inner/outer radius ratio, finite in [0, 1). Zero means a round pipe.

**Result:** A dimensionless product. Divide by Reynolds number based on hydraulic diameter to get the Darcy friction factor. This assumes fully developed laminar flow.

**Errors:** `InvalidInputError` when the ratio is nonfinite or outside [0, 1). Hydraulic diameters also raise `NoValueError` if the result is nonfinite or is 0 or less.

**Example:**

```python
from pyrmathfluidfriction import annular_laminar_product

print(f"{annular_laminar_product(0.5):.6f}")
```

The program prints this:

```text
95.250161
```

**Method:** It integrates the fully developed annular laminar velocity solution.

### `rectangular_hydraulic_diameter`

**In plain words:** Turns the width and height of a rectangular duct into its hydraulic diameter.

**Call:** `rectangular_hydraulic_diameter(width: float, height: float) -> float`

**32-bit form:** `rectangular_hydraulic_diameter_f32(width: float, height: float) -> float`

**Inputs:** Width and height in one common length unit, both finite and positive.

**Result:** A float in the input length unit, equal to 2 width height / (width + height). This assumes fully developed laminar flow.

**Errors:** `InvalidInputError` when a side is nonfinite or is 0 or less. Hydraulic diameters also raise `NoValueError` if the result is nonfinite or is 0 or less.

**Example:**

```python
from pyrmathfluidfriction import rectangular_hydraulic_diameter

print(f"{rectangular_hydraulic_diameter(0.1, 0.2):.6f}")
```

The program prints this:

```text
0.133333
```

**Method:** It uses four times area divided by wetted perimeter.

### `annular_hydraulic_diameter`

**In plain words:** Gives the hydraulic diameter of the space between concentric round walls.

**Call:** `annular_hydraulic_diameter(inner_radius: float, outer_radius: float) -> float`

**32-bit form:** `annular_hydraulic_diameter_f32(inner_radius: float, outer_radius: float) -> float`

**Inputs:** Inner and outer radius in one common length unit, finite with 0 <= inner < outer.

**Result:** A float in the input length unit, equal to twice the gap between radii. This assumes fully developed laminar flow.

**Errors:** `InvalidInputError` when a radius is nonfinite or the radii do not satisfy 0 <= inner < outer. Hydraulic diameters also raise `NoValueError` if the result is nonfinite or is 0 or less.

**Example:**

```python
from pyrmathfluidfriction import annular_hydraulic_diameter

print(f"{annular_hydraulic_diameter(0.05, 0.1):.6f}")
```

The program prints this:

```text
0.100000
```

**Method:** It uses four times area divided by wetted perimeter.

## Errors

`re` must be finite and positive. `ed` must be finite and zero or positive. A correlation can return a value outside its stated range. The package has these exception classes:

- `FrictionError`: the base class of all calculation errors. It is an `Exception`.
- `InvalidInputError`: an input is outside its limits. It is also a `ValueError`.
- `NoValueError`: there is no finite positive result. It is also an `ArithmeticError`.
- `UnknownMethodError`: the method number is not known. It is also a `ValueError`.
- `LibraryNotFoundError`: the import cannot load the calculation library. It is also an `OSError`.

Each calculation error has these attributes:

- `status`: the number of the status.
- `code`: a short text, for example `invalid_input`.
- `input`: the name of the input that caused the error, or `None`.

This program catches each kind of error:

```python
import pyrmathfluidfriction as friction

calls = [
    lambda: friction.colebrook(-1.0, 1e-4),
    lambda: friction.von_karman(0.0),
    lambda: friction.friction_factor_with(99, 1e5, 1e-4),
]
for call in calls:
    try:
        call()
    except friction.FrictionError as error:
        print(type(error).__name__, error.status, error.code, error.input)
```

The program prints this:

```text
InvalidInputError 257 invalid_input re
NoValueError 2 no_value None
UnknownMethodError 6 unknown_method None
```

Zero velocity in `darcy_weisbach` and `von_karman(0)` raise `NoValueError`. The attribute `input` is `None` when no single input caused the error. Details of the library search are in the [Python documentation](https://github.com/ricemath/ricemath-fluid-friction/blob/main/docs/python.md).

## Number types

- Each function accepts `float` and `int` inputs.
- Each function returns a Python `float`.
- A function without a suffix calculates in 64-bit precision.
- A function with the suffix `_f32` rounds the inputs to 32-bit precision. It returns the exact 32-bit result as a `float`.
- With `_f32`, a large `re` or `ed` can overflow or underflow, and this raises an error.

## Accuracy

Tests compare each formula with two references. One is a calculation with the `mpmath` library at 60 digits. The other is the `fluids` library.

The [validation report](https://github.com/ricemath/ricemath-fluid-friction/blob/main/docs/validation-report.json) has an entry for each function that has reference rows, for each precision. The friction-factor entries use 4,484 test rows for 64-bit and 4,482 test rows for 32-bit.

The largest errors in the test rows are:

- 64-bit: 13.56 units of machine epsilon against `mpmath` (function `colebrook`), and a relative difference of 1.1e-14 against `fluids` (function `colebrook`).
- 32-bit: 9.95 units of machine epsilon against `mpmath` (function `clamond`), and a relative difference of 1.2e-06 against `fluids` (function `clamond`).

A unit of machine epsilon is the size of the smallest step of a number in that precision. These results apply to the test inputs only. They are not an error limit for all inputs. The [Python documentation](https://github.com/ricemath/ricemath-fluid-friction/blob/main/docs/python.md) gives more detail.

## Measured inputs

The [guide to numbers with an uncertainty](https://github.com/ricemath/ricemath-fluid-friction/blob/main/docs/guide/numbers-with-an-uncertainty.md) shows the plain and the uncertain call side by side.

A call with plain numbers and a call with measured numbers use the same function name and the same argument order. Plain calls do not change: they return the same `float`, with the same bits, and they import no measured-number package.

A measured number is any object with a numeric `nominal` and a non-negative `std_dev` in the same unit as the plain input. Plain numbers and measured numbers may be mixed in any position.

| Plain call | Measured call |
| --- | --- |
| `friction.colebrook(1e5, 1e-4)` | `friction.colebrook(re, ed)`, with `re` and `ed` measured |
| `friction.colebrook(1e5, 1e-4)` | `friction.colebrook(re, 1e-4)`, with only `re` measured |
| returns a `float` | returns the same nominal value, built with the operators of the measured type, so it has a `std_dev` |

```python
import pyrmathfluidfriction as friction

plain = friction.colebrook(1e5, 1e-4)
measured = friction.colebrook(re, ed)  # re and ed are your measured numbers
```

Rules for measured inputs:

- Give each measured value in the unit of the plain input. No function on this page takes a temperature difference: the inputs are lengths, flows, densities, viscosities or numbers with no unit.
- When the same measured object is used in two calls, the results stay correlated. The standard deviation of `f(re) - f(re)` is 0, and that of `colebrook(re, ed) - haaland(re, ed)` follows the combined derivative, not independent values.
- A negative, infinite or NaN `std_dev` raises `BadStdDevError`. The attribute `input` names the argument.
- An input whose interval of two standard deviations leaves its limit, or lies near a corner of the formula, gives the result and a `NearLimitWarning`.
- A jump near a seam of a formula makes the uncertainty of the output unavailable: the call raises `UnavailableError`.
- Batch arrays and the `*_laminar_product` functions take plain numbers only and raise `TypeError` for a measured element.

## Release notes

Newest first. Each item is a change that a Python user can see.

- **Unreleased:** no change that a Python user can see.
- **0.1.2** (PyPI, 2026-12-14): new pages. Each function has a section in plain words with its inputs, its result, its errors and an example. No change to the functions or their results.
- **0.1.1** (PyPI, 2026-12-11): the first release of `pyrmathfluidfriction`. It has all the functions on this page.
- **0.1.0** (Rust crate, 2026-12-08): the first release of the calculation core. It has the formulas, the method choice and the pressure drop. Results are the same on every platform.

Read the full [CHANGELOG.md](https://github.com/ricemath/ricemath-fluid-friction/blob/main/CHANGELOG.d/_frame.md).

## Help

Ask a question or report a fault on the [issues page](https://github.com/ricemath/ricemath-fluid-friction/issues).

Not in this language: alshul_1952_propagate, alshul_1952_u, avci_karagoz_2009_propagate, avci_karagoz_2009_u, barr_1981_propagate, barr_1981_u, blasius_propagate, blasius_u, brkic_2011_1_propagate, brkic_2011_1_u, brkic_2011_2_propagate, brkic_2011_2_u, buzzelli_2008_propagate, buzzelli_2008_u, chen_1979_propagate, chen_1979_u, churchill_1973_propagate, churchill_1973_u, churchill_1977_propagate, churchill_1977_u, clamond_propagate, clamond_u, colebrook_propagate, colebrook_u, darcy_weisbach_propagate, darcy_weisbach_u, eck_1973_propagate, eck_1973_u, fang_2011_propagate, fang_2011_u, friction_factor_propagate, friction_factor_u, friction_factor_with_propagate, friction_factor_with_u, haaland_propagate, haaland_u, jain_1976_propagate, jain_1976_u, laminar_propagate, laminar_u, manadilli_1997_propagate, manadilli_1997_u, moody_propagate, moody_u, one_phase_dp_propagate, one_phase_dp_u, papaevangelo_2010_propagate, papaevangelo_2010_u, prandtl_von_karman_nikuradse_propagate, prandtl_von_karman_nikuradse_u, rao_kumar_2007_propagate, rao_kumar_2007_u, romeo_2002_propagate, romeo_2002_u, round_1980_propagate, round_1980_u, serghides_1_propagate, serghides_1_u, serghides_2_propagate, serghides_2_u, shacham_1980_propagate, shacham_1980_u, sonnad_goudar_2006_propagate, sonnad_goudar_2006_u, swamee_jain_1976_propagate, swamee_jain_1976_u, tsal_1989_propagate, tsal_1989_u, von_karman_propagate, von_karman_u, wood_1966_propagate, wood_1966_u, zigrang_sylvester_1_propagate, zigrang_sylvester_1_u, zigrang_sylvester_2_propagate, zigrang_sylvester_2_u

---
**[justanyone.com](https://justanyone.com)** is the home page of Kevin J. Rice, who makes this library.

Copyright (c) 2026 Kevin J. Rice. Licensed under the [MIT licence](https://github.com/ricemath/ricemath-fluid-friction/blob/main/LICENSE-MIT) or the [Apache Licence 2.0](https://github.com/ricemath/ricemath-fluid-friction/blob/main/LICENSE-APACHE), at your option.

<!-- user-page -->
