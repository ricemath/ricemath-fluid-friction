# First steps with pipe friction

This library computes the Darcy friction factor for single-phase flow in a round pipe.
It can also compute the pressure lost to friction.
Use SI units for pressure calculations.
Run the cells in order with Python 3.11 or newer.
The install cell pins version 0.1.2.

```python
%pip install -q pyrmathfluidfriction==0.1.2
import pyrmathfluidfriction as friction
```

## 1. Find a friction factor

The Reynolds number and relative roughness have no units.
Relative roughness is wall roughness divided by inside diameter, in the same length unit.
For Re = 100000 and relative roughness = 0.0001, find the Darcy factor.
The default uses the laminar law below Re = 2040 and Clamond above it.
This switch does not describe uncertainty in transition flow.
See the [friction-factor guide](../docs/guide/pipe-friction-factor-from-reynolds-number.md).

```python
re = 1e5
ed = 1e-4
default_fd = friction.friction_factor(re, ed)
print("Darcy factor (no unit):")
default_fd
```

## 2. Solve Colebrook

Use Colebrook for turbulent flow, above about Re = 4000.
It does not switch to the laminar law.
Both inputs and the returned Darcy factor have no units.
See the [Colebrook guide](../docs/guide/colebrook-pipe-friction-factor.md).

```python
exact_fd = friction.colebrook(re, ed)
print("Colebrook Darcy factor (no unit):")
exact_fd
```

## 3. Find the pressure drop

Take mass flow 10 kg/s, density 1000 kg/m³ and dynamic viscosity 0.00001 Pa·s.
Use inside diameter 0.1 m, absolute roughness 0 m and length 1 m.
The result is in pascals (Pa).
The second call uses the mean velocity in m/s and a Darcy factor.
A Fanning factor would give the wrong pressure drop here.
See the [pressure-drop guide](../docs/guide/darcy-weisbach-pipe-pressure-drop.md).

```python
import math

m, rho, mu = 10.0, 1000.0, 1e-5
d, roughness, length = 0.1, 0.0, 1.0
dp = friction.one_phase_dp(m, rho, mu, d, roughness, length)
v = m / (math.pi / 4.0 * d * d * rho)
pipe_re = rho * v * d / mu
pipe_fd = friction.friction_factor(pipe_re, roughness / d)
supplied_dp = friction.darcy_weisbach(pipe_fd, length, d, rho, v)
print(f"From mass flow: {dp:.15g} Pa")
print(f"From velocity and factor: {supplied_dp:.15g} Pa")
```

## Include an uncertainty

Give each measurement a nominal value and a standard deviation.
Here Re = 100000 +/- 1000 and relative roughness = 0.0001 +/- 0.00001.
These inputs are independent and have no units.
This small measured type supplies the arithmetic used by the package.
Use it only for independent inputs, each used once in a call.
The returned standard deviation has no unit either.
This first-order estimate assumes small input errors.
It does not include error in the physical flow model.
See [numbers with an uncertainty](../docs/guide/numbers-with-an-uncertainty.md).

```python
from dataclasses import dataclass

@dataclass
class IndependentMeasurement:
    nominal: float
    std_dev: float

    def __sub__(self, constant):
        return IndependentMeasurement(self.nominal - constant, self.std_dev)

    def __rmul__(self, constant):
        return IndependentMeasurement(constant * self.nominal, abs(constant) * self.std_dev)

    def __add__(self, other):
        if isinstance(other, IndependentMeasurement):
            return IndependentMeasurement(
                self.nominal + other.nominal, math.hypot(self.std_dev, other.std_dev)
            )
        return IndependentMeasurement(self.nominal + other, self.std_dev)

    __radd__ = __add__

measured_re = IndependentMeasurement(nominal=1e5, std_dev=1e3)
measured_ed = IndependentMeasurement(nominal=1e-4, std_dev=1e-5)
measured_fd = friction.colebrook(measured_re, measured_ed)
print(f"Darcy factor: {measured_fd.nominal:.15g} +/- {measured_fd.std_dev:.15g}")
```

## Read an error

A negative Reynolds number is invalid.
The error code describes the problem and `input` names the input to correct.
Correct the input before calling again. Do not replace the error with zero.

```python
try:
    friction.colebrook(-1.0, 1e-4)
except friction.InvalidInputError as error:
    print(f"{error.code}: {error.input}")
```

## Make a table

Hold relative roughness at 0.01 and change the Reynolds number.
Both table columns have no units.

```python
rows = []
print("Re           Darcy factor")
for table_re in (4000.0, 1e5, 1e8):
    table_fd = friction.friction_factor(table_re, 0.01)
    rows.append((table_re, table_fd))
    print(f"{table_re:12g} {table_fd:.15g}")
```

## Exercise and answer

For laminar flow at Re = 1000, what is the Darcy factor?
Use the laminar law, 64 / Re. There are no units.
Run this cell to see the answer. Try Re = 2000 next.

```python
answer = friction.laminar(1000.0)
print("Answer: the Darcy factor at Re = 1000 is")
answer
```

## Optional picture

If matplotlib is installed, this cell draws the table.
The saved notebook contains no picture.

```python
try:
    import matplotlib
    import matplotlib.pyplot as plt
except ImportError:
    pass
else:
    figure = plt.figure()
    line = plt.plot([row[0] for row in rows], [row[1] for row in rows])
    label = plt.xlabel("Reynolds number (no unit)")
    label = plt.ylabel("Darcy factor (no unit)")
    plt.show()
    plt.close(figure)
```

## Read more

See the [function page](../docs/pages/functions.md) and the [Python function list](../python/README.md#functions).
The [Python source](../python/pyrmathfluidfriction/__init__.py) calls the library.
The [Colebrook source](../src/colebrook.rs) implements the equation.
