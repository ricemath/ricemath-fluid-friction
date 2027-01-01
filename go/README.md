# fluidfriction

[![Go Reference](https://pkg.go.dev/badge/ricemath.com/fluid-friction.svg)](https://pkg.go.dev/ricemath.com/fluid-friction)

**Languages:** [Rust](https://github.com/ricemath/ricemath-fluid-friction/blob/main/README.md) | [Go](https://github.com/ricemath/ricemath-fluid-friction/blob/main/go/README.md) | [Python](https://github.com/ricemath/ricemath-fluid-friction/blob/main/python/README.md) | [JavaScript and TypeScript](https://github.com/ricemath/ricemath-fluid-friction/blob/main/wasm/js/README.md) | [C](https://github.com/ricemath/ricemath-fluid-friction/blob/main/docs/c-api.md) | [R](https://github.com/ricemath/ricemath-fluid-friction/blob/main/r/README.md) | [Perl](https://github.com/ricemath/ricemath-fluid-friction/blob/main/docs/perl.md) | [Java](https://github.com/ricemath/ricemath-fluid-friction/blob/main/java/README.md) | [Ada](https://github.com/ricemath/ricemath-fluid-friction/blob/main/docs/ada.md) | [Kotlin](https://github.com/ricemath/ricemath-fluid-friction/blob/main/kotlin/README.md) | [Fortran](https://github.com/ricemath/ricemath-fluid-friction/blob/main/fortran/README.md) | [MATLAB and Octave](https://github.com/ricemath/ricemath-fluid-friction/blob/main/docs/matlab.md) | [C# and .NET](https://github.com/ricemath/ricemath-fluid-friction/blob/main/csharp/README.md) | [Excel](https://github.com/ricemath/ricemath-fluid-friction/blob/main/docs/excel.md) | [PHP](https://github.com/ricemath/ricemath-fluid-friction/blob/main/php/README.md) | [Swift](https://github.com/ricemath/ricemath-fluid-friction/blob/main/swift/README.md) | [Visual Basic](https://github.com/ricemath/ricemath-fluid-friction/blob/main/vb/README.md) | [COBOL](https://github.com/ricemath/ricemath-fluid-friction/blob/main/cobol/README.md)

Water, oil and air rub against the wall of a pipe when they flow. This rubbing wastes some of the push that moves the fluid. This library tells you how strong the rubbing is. It gives you one number, the *friction factor*. It can also turn that number into a *pressure drop*, which is the pressure that the fluid loses along the pipe. An engineer who sizes a pump, a plumber who picks a pipe size, and a student who does homework can all use it. For example, you can ask: "Water flows at 10 kg every second in a smooth pipe that is 0.1 m wide and 1 m long. How much pressure does it lose?" The answer is about 63.4 Pa.

The Go package `fluidfriction` is a pure Go port of every function. It has no cgo and uses the standard library only.

## Install

```text
go get ricemath.com/fluid-friction@latest
```

- **Go version:** Go 1.24 or newer. This is the `go` line of `go.mod`.
- **No cgo:** the package needs no C compiler and no other module.
- **Platforms:** any platform that Go supports. The package was cross built for linux/arm64, darwin/arm64, windows/amd64, js/wasm and linux/s390x.

Import line:

```text
import "ricemath.com/fluid-friction"
```

More steps are in [INSTALL.md](INSTALL.md).

## Example

This program calls three methods with the same inputs.

```go
package main

import (
	"fmt"

	ff "ricemath.com/fluid-friction"
)

func main() {
	re, ed := 1e5, 1e-4
	for _, m := range []ff.Method{ff.MethodColebrook, ff.MethodClamond, ff.MethodHaaland} {
		fd, err := ff.FrictionFactorWith(m, re, ed)
		if err != nil {
			fmt.Println(err)
			return
		}
		fmt.Printf("%s %.10g\n", m.Name(), fd)
	}
}
```

Output:

```text
colebrook 0.01851386608
clamond 0.01851386608
haaland 0.01826505301
```

Program 2 shows an error. A negative Reynolds number is not valid.

```go
package main

import (
	"errors"
	"fmt"

	ff "ricemath.com/fluid-friction"
)

func main() {
	_, err := ff.Colebrook(-1.0, 1e-4) // a negative Reynolds number is not valid
	fmt.Println(errors.Is(err, ff.ErrInvalidInput))
	var invalid *ff.InvalidInputError
	if errors.As(err, &invalid) {
		fmt.Printf("%s: %s\n", invalid.Name, invalid.Reason)
	}
	fmt.Println(err)
}
```

Output:

```text
true
re: must be finite and greater than 0
invalid input re: must be finite and greater than 0
```

## Whole pipe

`PipePressureDrop(volumeFlow, density, viscosity, diameter, roughness, length, gravity)`
returns a `PipeResult[T]` and an error. Inputs use m³/s, kg/m³, Pa s, m, m, m,
and m/s². The result holds `Velocity`, `Reynolds`, `RelativeRoughness`,
`FrictionFactor`, `PressureDrop`, `HeadLoss`, `PressureGradient`, `PumpingPower`,
and `Laminar`. All inputs must be positive and finite, except roughness may be
zero and must be below diameter. Derived values must be positive and finite.
The generic function accepts both `float64` and `float32`.
`len(Methods())` gives the method count, `Method.Name()` gives its name, and
`InvalidInputError.Name` identifies an invalid input.

## Functions

- **Fluid**: A liquid or a gas that flows.
- **Friction factor (Darcy)**: A number with no unit that says how strongly the pipe wall slows the fluid. A bigger number means more rubbing.
- **Reynolds number**: A number with no unit that says how the fluid moves. A small number means slow, smooth layers. A big number means mixed, swirling flow.
- **Laminar flow**: Smooth flow in straight layers. It happens at a small Reynolds number, below 2040 in a round pipe.
- **Turbulent flow**: Swirling, mixed flow. It happens at a big Reynolds number.
- **Roughness**: The height of the small bumps on the inside wall of the pipe, in metres.
- **Relative roughness**: The roughness divided by the pipe diameter. It has no unit.
- **Diameter**: The width of the inside of the pipe, in metres.
- **Pressure drop**: The pressure that the fluid loses as it flows along the pipe, in pascals (Pa).
- **Density**: The mass of the fluid in one cubic metre, in kg/m3.
- **Dynamic viscosity**: How much the fluid resists flowing, in Pa s. Honey has a high value. Water has a low value.
- **Correlation**: A formula that was fitted to measured data. It gives a good estimate, but not the exact value.
- **Colebrook equation**: The standard equation for the friction factor in turbulent flow. It has no simple closed form, so some functions solve it and others estimate it.
- **Method**: One way to find the friction factor. This library has 34 methods.

All friction functions give the Darcy friction factor, a number with no unit. The pressure functions use SI units: kg/s for mass flow, kg/m3 for density, Pa s for viscosity, m for lengths and Pa for pressure.

| Function | Inputs |
|---|---|
| [`Laminar`](#laminar) |  |
| [`Colebrook`](#colebrook) |  |
| [`Clamond`](#clamond) |  |
| [`Blasius`](#blasius) |  |
| [`PrandtlVonKarmanNikuradse`](#prandtlvonkarmannikuradse) |  |
| [`VonKarman`](#vonkarman) |  |
| [`Moody`](#moody) |  |
| [`Alshul1952`](#alshul1952) |  |
| [`Wood1966`](#wood1966) |  |
| [`Churchill1973`](#churchill1973) |  |
| [`Eck1973`](#eck1973) |  |
| [`Jain1976`](#jain1976) |  |
| [`SwameeJain1976`](#swameejain1976) |  |
| [`Churchill1977`](#churchill1977) |  |
| [`Chen1979`](#chen1979) |  |
| [`Round1980`](#round1980) |  |
| [`Shacham1980`](#shacham1980) |  |
| [`Barr1981`](#barr1981) |  |
| [`ZigrangSylvester1`](#zigrangsylvester1) |  |
| [`ZigrangSylvester2`](#zigrangsylvester2) |  |
| [`Haaland`](#haaland) |  |
| [`Serghides1`](#serghides1) |  |
| [`Serghides2`](#serghides2) |  |
| [`Tsal1989`](#tsal1989) |  |
| [`Manadilli1997`](#manadilli1997) |  |
| [`Romeo2002`](#romeo2002) |  |
| [`SonnadGoudar2006`](#sonnadgoudar2006) |  |
| [`RaoKumar2007`](#raokumar2007) |  |
| [`Buzzelli2008`](#buzzelli2008) |  |
| [`AvciKaragoz2009`](#avcikaragoz2009) |  |
| [`Papaevangelo2010`](#papaevangelo2010) |  |
| [`Brkic2011One`](#brkic_2011_1-go-brkic2011one) |  |
| [`Brkic2011Two`](#brkic_2011_2-go-brkic2011two) |  |
| [`Fang2011`](#fang2011) |  |
| [`FrictionFactor`](#frictionfactor) |  |
| [`FrictionFactorWith`](#frictionfactorwith) |  |
| [`DarcyWeisbach`](#darcyweisbach) |  |
| [`OnePhaseDp`](#onephasedp) |  |
| [`Name`](#name) | the method |

`FrictionFactor` uses the laminar formula below the Reynolds number 2040, and Clamond above it. `FrictionFactorWith` uses the laminar formula below 2040, and the method that you pick above it. The constant `LaminarTransitionPipe` is 2040 and the constant `Version` is the version text of the package.

A `Method` value names one of the 34 methods. The constants are `MethodLaminar`, `MethodColebrook`, `MethodClamond` and so on: `Method` and the Go function name, for example `MethodHaaland`. The function `Methods()` gives a new slice with all 34 values.

### `Laminar`

**In plain words:** Tells you the friction factor for slow, smooth flow. You need it when the Reynolds number is below about 2040.

**Call:** `func Laminar[T Float]( T) (T, error)`. Import the package as `ff`, so you call `ff.Laminar(...)`. For single precision, call `ff.Laminar[float32](...)`: the function then works in `float64` and rounds once to `float32`.

**Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|

**Result:** The Darcy friction factor, a number with no unit, greater than 0. Go gives it as `T` (the type of the inputs), with an `error` as second value. On an error the number is 0.

**Errors:**

- `*InvalidInputError` (`errors.Is(err, ErrInvalidInput)`): fails when `re` is not a finite number or is 0 or less. Correct the input that the error names, so that it is inside the limits of the table.
- `*NoValueError` (`errors.Is(err, ErrNoValue)`): fails when . It also fails when the formula gives no positive finite number. Do not correct the call. These inputs have no result. Use other values or another method.

**Example:**

```go
fd, _ := ff.Laminar(1000.0)
fmt.Printf("%.10g\n", fd)
```

Printed:

```text
0.064
```

**Method:** It divides 64 by the Reynolds number.

### `Colebrook`

**In plain words:** Tells you the friction factor for swirling flow in a pipe with a rough wall, from the standard Colebrook equation. Use it when you want the exact answer and not an estimate.

**Call:** `func Colebrook[T Float]( T) (T, error)`. Import the package as `ff`, so you call `ff.Colebrook(...)`. For single precision, call `ff.Colebrook[float32](...)`: the function then works in `float64` and rounds once to `float32`.

**Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|

**Result:** The Darcy friction factor, a number with no unit, greater than 0. Go gives it as `T` (the type of the inputs), with an `error` as second value. On an error the number is 0.

**Errors:**

- `*InvalidInputError` (`errors.Is(err, ErrInvalidInput)`): fails when `re` or `ed` is not a finite number, `re` is 0 or less, or `ed` is less than 0. Correct the input that the error names, so that it is inside the limits of the table.
- `*NoValueError` (`errors.Is(err, ErrNoValue)`): fails when . It also fails when the formula gives no positive finite number. Do not correct the call. These inputs have no result. Use other values or another method.

**Example:**

```go
fd, _ := ff.Colebrook(100000.0, 0.0001)
fmt.Printf("%.10g\n", fd)
```

Printed:

```text
0.01851386608
```

**Method:** It solves the Colebrook equation with the Lambert W function.

### `Clamond`

**In plain words:** Tells you the friction factor for swirling flow. It is almost as exact as `colebrook` and it is faster. It is the best choice for most work.

**Call:** `func Clamond[T Float]( T) (T, error)`. Import the package as `ff`, so you call `ff.Clamond(...)`. For single precision, call `ff.Clamond[float32](...)`: the function then works in `float64` and rounds once to `float32`.

**Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|

**Result:** The Darcy friction factor, a number with no unit, greater than 0. Go gives it as `T` (the type of the inputs), with an `error` as second value. On an error the number is 0.

**Errors:**

- `*InvalidInputError` (`errors.Is(err, ErrInvalidInput)`): fails when `re` or `ed` is not a finite number, `re` is 0 or less, or `ed` is less than 0. Correct the input that the error names, so that it is inside the limits of the table.
- `*NoValueError` (`errors.Is(err, ErrNoValue)`): fails when . It also fails when the formula gives no positive finite number. Do not correct the call. These inputs have no result. Use other values or another method.

**Example:**

```go
fd, _ := ff.Clamond(100000.0, 0.0001)
fmt.Printf("%.10g\n", fd)
```

Printed:

```text
0.01851386608
```

**Method:** It solves the Colebrook equation with a short, fast series of steps (the method of Clamond).

### `Blasius`

**In plain words:** Tells you the friction factor for swirling flow in a smooth pipe, with a simple formula. Use it when the wall is very smooth.

**Call:** `func Blasius[T Float]( T) (T, error)`. Import the package as `ff`, so you call `ff.Blasius(...)`. For single precision, call `ff.Blasius[float32](...)`: the function then works in `float64` and rounds once to `float32`.

**Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|

**Result:** The Darcy friction factor, a number with no unit, greater than 0. It ignores the roughness. Go gives it as `T` (the type of the inputs), with an `error` as second value. On an error the number is 0.

**Errors:**

- `*InvalidInputError` (`errors.Is(err, ErrInvalidInput)`): fails when `re` is not a finite number or is 0 or less. Correct the input that the error names, so that it is inside the limits of the table.
- `*NoValueError` (`errors.Is(err, ErrNoValue)`): fails when . It also fails when the formula gives no positive finite number. Do not correct the call. These inputs have no result. Use other values or another method.

**Example:**

```go
fd, _ := ff.Blasius(100000.0)
fmt.Printf("%.10g\n", fd)
```

Printed:

```text
0.01779247953
```

**Method:** It divides 0.3164 by the fourth root of the Reynolds number.

### `PrandtlVonKarmanNikuradse`

**In plain words:** Tells you the friction factor for swirling flow in a perfectly smooth pipe, from a well known equation. Use it when you need a smooth-pipe value that is more exact than `blasius`.

**Call:** `func PrandtlVonKarmanNikuradse[T Float]( T) (T, error)`. Import the package as `ff`, so you call `ff.PrandtlVonKarmanNikuradse(...)`. For single precision, call `ff.PrandtlVonKarmanNikuradse[float32](...)`: the function then works in `float64` and rounds once to `float32`.

**Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|

**Result:** The Darcy friction factor, a number with no unit, greater than 0. It ignores the roughness. Go gives it as `T` (the type of the inputs), with an `error` as second value. On an error the number is 0.

**Errors:**

- `*InvalidInputError` (`errors.Is(err, ErrInvalidInput)`): fails when `re` is not a finite number or is 0 or less. Correct the input that the error names, so that it is inside the limits of the table.
- `*NoValueError` (`errors.Is(err, ErrNoValue)`): fails when . It also fails when the formula gives no positive finite number. Do not correct the call. These inputs have no result. Use other values or another method.

**Example:**

```go
fd, _ := ff.PrandtlVonKarmanNikuradse(100000.0)
fmt.Printf("%.10g\n", fd)
```

Printed:

```text
0.01798977308
```

**Method:** It solves the Prandtl-von Karman-Nikuradse equation with the Lambert W function.

### `VonKarman`

**In plain words:** Tells you the friction factor for a very rough pipe when the flow is extremely fast. At that point only the roughness matters, and the speed does not.

**Call:** `func VonKarman[T Float]( T) (T, error)`. Import the package as `ff`, so you call `ff.VonKarman(...)`. For single precision, call `ff.VonKarman[float32](...)`: the function then works in `float64` and rounds once to `float32`.

**Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|

**Result:** The Darcy friction factor, a number with no unit, greater than 0. Go gives it as `T` (the type of the inputs), with an `error` as second value. On an error the number is 0.

**Errors:**

- `*InvalidInputError` (`errors.Is(err, ErrInvalidInput)`): fails when `ed` is not a finite number or is less than 0. Correct the input that the error names, so that it is inside the limits of the table.
- `*NoValueError` (`errors.Is(err, ErrNoValue)`): fails when . It also fails when the formula gives no positive finite number, for example when `ed` is 0. Do not correct the call. These inputs have no result. Use other values or another method.

**Example:**

```go
fd, _ := ff.VonKarman(0.0001)
fmt.Printf("%.10g\n", fd)
```

Printed:

```text
0.01197979708
```

**Method:** It uses the von Karman equation, which depends only on the relative roughness.

### `Moody`

**In plain words:** Tells you the friction factor for swirling flow in a rough pipe, with the formula of Moody (1947). You need it when you want to compare this formula with others, or to repeat a published result.

**Call:** `func Moody[T Float]( T) (T, error)`. Import the package as `ff`, so you call `ff.Moody(...)`. For single precision, call `ff.Moody[float32](...)`: the function then works in `float64` and rounds once to `float32`.

**Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|

**Result:** The Darcy friction factor, a number with no unit, greater than 0. Go gives it as `T` (the type of the inputs), with an `error` as second value. On an error the number is 0.

**Errors:**

- `*InvalidInputError` (`errors.Is(err, ErrInvalidInput)`): fails when `re` or `ed` is not a finite number, `re` is 0 or less, or `ed` is less than 0. Correct the input that the error names, so that it is inside the limits of the table.
- `*NoValueError` (`errors.Is(err, ErrNoValue)`): fails when . It also fails when the formula gives no positive finite number. Do not correct the call. These inputs have no result. Use other values or another method.

**Example:**

```go
fd, _ := ff.Moody(100000.0, 0.0001)
fmt.Printf("%.10g\n", fd)
```

Printed:

```text
0.01809185667
```

**Method:** It uses the formula of Moody (1947), written as one expression.

### `Alshul1952`

**In plain words:** Tells you the friction factor for swirling flow in a rough pipe, with the formula of Alshul (1952). You need it when you want to compare this formula with others, or to repeat a published result.

**Call:** `func Alshul1952[T Float]( T) (T, error)`. Import the package as `ff`, so you call `ff.Alshul1952(...)`. For single precision, call `ff.Alshul1952[float32](...)`: the function then works in `float64` and rounds once to `float32`.

**Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|

**Result:** The Darcy friction factor, a number with no unit, greater than 0. Go gives it as `T` (the type of the inputs), with an `error` as second value. On an error the number is 0.

**Errors:**

- `*InvalidInputError` (`errors.Is(err, ErrInvalidInput)`): fails when `re` or `ed` is not a finite number, `re` is 0 or less, or `ed` is less than 0. Correct the input that the error names, so that it is inside the limits of the table.
- `*NoValueError` (`errors.Is(err, ErrNoValue)`): fails when . It also fails when the formula gives no positive finite number. Do not correct the call. These inputs have no result. Use other values or another method.

**Example:**

```go
fd, _ := ff.Alshul1952(100000.0, 0.0001)
fmt.Printf("%.10g\n", fd)
```

Printed:

```text
0.01838299783
```

**Method:** It uses the formula of Alshul (1952), written as one expression.

### `Wood1966`

**In plain words:** Tells you the friction factor for swirling flow in a rough pipe, with the formula of Wood (1966). You need it when you want to compare this formula with others, or to repeat a published result.

**Call:** `func Wood1966[T Float]( T) (T, error)`. Import the package as `ff`, so you call `ff.Wood1966(...)`. For single precision, call `ff.Wood1966[float32](...)`: the function then works in `float64` and rounds once to `float32`.

**Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|

**Result:** The Darcy friction factor, a number with no unit, greater than 0. Go gives it as `T` (the type of the inputs), with an `error` as second value. On an error the number is 0.

**Errors:**

- `*InvalidInputError` (`errors.Is(err, ErrInvalidInput)`): fails when `re` or `ed` is not a finite number, `re` is 0 or less, or `ed` is less than 0. Correct the input that the error names, so that it is inside the limits of the table.
- `*NoValueError` (`errors.Is(err, ErrNoValue)`): fails when . It also fails when the formula gives no positive finite number. Do not correct the call. These inputs have no result. Use other values or another method.

**Example:**

```go
fd, _ := ff.Wood1966(100000.0, 0.0001)
fmt.Printf("%.10g\n", fd)
```

Printed:

```text
0.02158757056
```

**Method:** It uses the formula of Wood (1966), written as one expression.

### `Churchill1973`

**In plain words:** Tells you the friction factor for swirling flow in a rough pipe, with the formula of Churchill (1973). You need it when you want to compare this formula with others, or to repeat a published result.

**Call:** `func Churchill1973[T Float]( T) (T, error)`. Import the package as `ff`, so you call `ff.Churchill1973(...)`. For single precision, call `ff.Churchill1973[float32](...)`: the function then works in `float64` and rounds once to `float32`.

**Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|

**Result:** The Darcy friction factor, a number with no unit, greater than 0. Go gives it as `T` (the type of the inputs), with an `error` as second value. On an error the number is 0.

**Errors:**

- `*InvalidInputError` (`errors.Is(err, ErrInvalidInput)`): fails when `re` or `ed` is not a finite number, `re` is 0 or less, or `ed` is less than 0. Correct the input that the error names, so that it is inside the limits of the table.
- `*NoValueError` (`errors.Is(err, ErrNoValue)`): fails when . It also fails when the formula gives no positive finite number. Do not correct the call. These inputs have no result. Use other values or another method.

**Example:**

```go
fd, _ := ff.Churchill1973(100000.0, 0.0001)
fmt.Printf("%.10g\n", fd)
```

Printed:

```text
0.01846708694
```

**Method:** It uses the formula of Churchill (1973), written as one expression.

### `Eck1973`

**In plain words:** Tells you the friction factor for swirling flow in a rough pipe, with the formula of Eck (1973). You need it when you want to compare this formula with others, or to repeat a published result.

**Call:** `func Eck1973[T Float]( T) (T, error)`. Import the package as `ff`, so you call `ff.Eck1973(...)`. For single precision, call `ff.Eck1973[float32](...)`: the function then works in `float64` and rounds once to `float32`.

**Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|

**Result:** The Darcy friction factor, a number with no unit, greater than 0. Go gives it as `T` (the type of the inputs), with an `error` as second value. On an error the number is 0.

**Errors:**

- `*InvalidInputError` (`errors.Is(err, ErrInvalidInput)`): fails when `re` or `ed` is not a finite number, `re` is 0 or less, or `ed` is less than 0. Correct the input that the error names, so that it is inside the limits of the table.
- `*NoValueError` (`errors.Is(err, ErrNoValue)`): fails when . It also fails when the formula gives no positive finite number. Do not correct the call. These inputs have no result. Use other values or another method.

**Example:**

```go
fd, _ := ff.Eck1973(100000.0, 0.0001)
fmt.Printf("%.10g\n", fd)
```

Printed:

```text
0.01775666973
```

**Method:** It uses the formula of Eck (1973), written as one expression.

### `Jain1976`

**In plain words:** Tells you the friction factor for swirling flow in a rough pipe, with the formula of Jain (1976). You need it when you want to compare this formula with others, or to repeat a published result.

**Call:** `func Jain1976[T Float]( T) (T, error)`. Import the package as `ff`, so you call `ff.Jain1976(...)`. For single precision, call `ff.Jain1976[float32](...)`: the function then works in `float64` and rounds once to `float32`.

**Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|

**Result:** The Darcy friction factor, a number with no unit, greater than 0. Go gives it as `T` (the type of the inputs), with an `error` as second value. On an error the number is 0.

**Errors:**

- `*InvalidInputError` (`errors.Is(err, ErrInvalidInput)`): fails when `re` or `ed` is not a finite number, `re` is 0 or less, or `ed` is less than 0. Correct the input that the error names, so that it is inside the limits of the table.
- `*NoValueError` (`errors.Is(err, ErrNoValue)`): fails when . It also fails when the formula gives no positive finite number. Do not correct the call. These inputs have no result. Use other values or another method.

**Example:**

```go
fd, _ := ff.Jain1976(100000.0, 0.0001)
fmt.Printf("%.10g\n", fd)
```

Printed:

```text
0.01843656031
```

**Method:** It uses the formula of Jain (1976), written as one expression.

### `SwameeJain1976`

**In plain words:** Tells you the friction factor for swirling flow in a rough pipe, with the formula of Swamee and Jain (1976). You need it when you want to compare this formula with others, or to repeat a published result.

**Call:** `func SwameeJain1976[T Float]( T) (T, error)`. Import the package as `ff`, so you call `ff.SwameeJain1976(...)`. For single precision, call `ff.SwameeJain1976[float32](...)`: the function then works in `float64` and rounds once to `float32`.

**Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|

**Result:** The Darcy friction factor, a number with no unit, greater than 0. Go gives it as `T` (the type of the inputs), with an `error` as second value. On an error the number is 0.

**Errors:**

- `*InvalidInputError` (`errors.Is(err, ErrInvalidInput)`): fails when `re` or `ed` is not a finite number, `re` is 0 or less, or `ed` is less than 0. Correct the input that the error names, so that it is inside the limits of the table.
- `*NoValueError` (`errors.Is(err, ErrNoValue)`): fails when . It also fails when the formula gives no positive finite number. Do not correct the call. These inputs have no result. Use other values or another method.

**Example:**

```go
fd, _ := ff.SwameeJain1976(100000.0, 0.0001)
fmt.Printf("%.10g\n", fd)
```

Printed:

```text
0.01845242443
```

**Method:** It uses the formula of Swamee and Jain (1976), written as one expression.

### `Churchill1977`

**In plain words:** Tells you the friction factor for swirling flow in a rough pipe, with the formula of Churchill (1977). You need it when you want to compare this formula with others, or to repeat a published result.

**Call:** `func Churchill1977[T Float]( T) (T, error)`. Import the package as `ff`, so you call `ff.Churchill1977(...)`. For single precision, call `ff.Churchill1977[float32](...)`: the function then works in `float64` and rounds once to `float32`.

**Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|

**Result:** The Darcy friction factor, a number with no unit, greater than 0. Go gives it as `T` (the type of the inputs), with an `error` as second value. On an error the number is 0.

**Errors:**

- `*InvalidInputError` (`errors.Is(err, ErrInvalidInput)`): fails when `re` or `ed` is not a finite number, `re` is 0 or less, or `ed` is less than 0. Correct the input that the error names, so that it is inside the limits of the table.
- `*NoValueError` (`errors.Is(err, ErrNoValue)`): fails when . It also fails when the formula gives no positive finite number. Do not correct the call. These inputs have no result. Use other values or another method.

**Example:**

```go
fd, _ := ff.Churchill1977(100000.0, 0.0001)
fmt.Printf("%.10g\n", fd)
```

Printed:

```text
0.01846262457
```

**Method:** It uses the formula of Churchill (1977), written as one expression.

### `Chen1979`

**In plain words:** Tells you the friction factor for swirling flow in a rough pipe, with the formula of Chen (1979). You need it when you want to compare this formula with others, or to repeat a published result.

**Call:** `func Chen1979[T Float]( T) (T, error)`. Import the package as `ff`, so you call `ff.Chen1979(...)`. For single precision, call `ff.Chen1979[float32](...)`: the function then works in `float64` and rounds once to `float32`.

**Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|

**Result:** The Darcy friction factor, a number with no unit, greater than 0. Go gives it as `T` (the type of the inputs), with an `error` as second value. On an error the number is 0.

**Errors:**

- `*InvalidInputError` (`errors.Is(err, ErrInvalidInput)`): fails when `re` or `ed` is not a finite number, `re` is 0 or less, or `ed` is less than 0. Correct the input that the error names, so that it is inside the limits of the table.
- `*NoValueError` (`errors.Is(err, ErrNoValue)`): fails when . It also fails when the formula gives no positive finite number. Do not correct the call. These inputs have no result. Use other values or another method.

**Example:**

```go
fd, _ := ff.Chen1979(100000.0, 0.0001)
fmt.Printf("%.10g\n", fd)
```

Printed:

```text
0.01855281751
```

**Method:** It uses the formula of Chen (1979), written as one expression.

### `Round1980`

**In plain words:** Tells you the friction factor for swirling flow in a rough pipe, with the formula of Round (1980). You need it when you want to compare this formula with others, or to repeat a published result.

**Call:** `func Round1980[T Float]( T) (T, error)`. Import the package as `ff`, so you call `ff.Round1980(...)`. For single precision, call `ff.Round1980[float32](...)`: the function then works in `float64` and rounds once to `float32`.

**Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|

**Result:** The Darcy friction factor, a number with no unit, greater than 0. Go gives it as `T` (the type of the inputs), with an `error` as second value. On an error the number is 0.

**Errors:**

- `*InvalidInputError` (`errors.Is(err, ErrInvalidInput)`): fails when `re` or `ed` is not a finite number, `re` is 0 or less, or `ed` is less than 0. Correct the input that the error names, so that it is inside the limits of the table.
- `*NoValueError` (`errors.Is(err, ErrNoValue)`): fails when . It also fails when the formula gives no positive finite number. Do not correct the call. These inputs have no result. Use other values or another method.

**Example:**

```go
fd, _ := ff.Round1980(100000.0, 0.0001)
fmt.Printf("%.10g\n", fd)
```

Printed:

```text
0.01831475391
```

**Method:** It uses the formula of Round (1980), written as one expression.

### `Shacham1980`

**In plain words:** Tells you the friction factor for swirling flow in a rough pipe, with the formula of Shacham (1980). You need it when you want to compare this formula with others, or to repeat a published result.

**Call:** `func Shacham1980[T Float]( T) (T, error)`. Import the package as `ff`, so you call `ff.Shacham1980(...)`. For single precision, call `ff.Shacham1980[float32](...)`: the function then works in `float64` and rounds once to `float32`.

**Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|

**Result:** The Darcy friction factor, a number with no unit, greater than 0. Go gives it as `T` (the type of the inputs), with an `error` as second value. On an error the number is 0.

**Errors:**

- `*InvalidInputError` (`errors.Is(err, ErrInvalidInput)`): fails when `re` or `ed` is not a finite number, `re` is 0 or less, or `ed` is less than 0. Correct the input that the error names, so that it is inside the limits of the table.
- `*NoValueError` (`errors.Is(err, ErrNoValue)`): fails when . It also fails when the formula gives no positive finite number. Do not correct the call. These inputs have no result. Use other values or another method.

**Example:**

```go
fd, _ := ff.Shacham1980(100000.0, 0.0001)
fmt.Printf("%.10g\n", fd)
```

Printed:

```text
0.01860641215
```

**Method:** It uses the formula of Shacham (1980), written as one expression.

### `Barr1981`

**In plain words:** Tells you the friction factor for swirling flow in a rough pipe, with the formula of Barr (1981). You need it when you want to compare this formula with others, or to repeat a published result.

**Call:** `func Barr1981[T Float]( T) (T, error)`. Import the package as `ff`, so you call `ff.Barr1981(...)`. For single precision, call `ff.Barr1981[float32](...)`: the function then works in `float64` and rounds once to `float32`.

**Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|

**Result:** The Darcy friction factor, a number with no unit, greater than 0. Go gives it as `T` (the type of the inputs), with an `error` as second value. On an error the number is 0.

**Errors:**

- `*InvalidInputError` (`errors.Is(err, ErrInvalidInput)`): fails when `re` or `ed` is not a finite number, `re` is 0 or less, or `ed` is less than 0. Correct the input that the error names, so that it is inside the limits of the table.
- `*NoValueError` (`errors.Is(err, ErrNoValue)`): fails when . It also fails when the formula gives no positive finite number. Do not correct the call. These inputs have no result. Use other values or another method.

**Example:**

```go
fd, _ := ff.Barr1981(100000.0, 0.0001)
fmt.Printf("%.10g\n", fd)
```

Printed:

```text
0.01849836033
```

**Method:** It uses the formula of Barr (1981), written as one expression.

### `ZigrangSylvester1`

**In plain words:** Tells you the friction factor for swirling flow in a rough pipe, with the formula of Zigrang and Sylvester (1982), first formula. You need it when you want to compare this formula with others, or to repeat a published result.

**Call:** `func ZigrangSylvester1[T Float]( T) (T, error)`. Import the package as `ff`, so you call `ff.ZigrangSylvester1(...)`. For single precision, call `ff.ZigrangSylvester1[float32](...)`: the function then works in `float64` and rounds once to `float32`.

**Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|

**Result:** The Darcy friction factor, a number with no unit, greater than 0. Go gives it as `T` (the type of the inputs), with an `error` as second value. On an error the number is 0.

**Errors:**

- `*InvalidInputError` (`errors.Is(err, ErrInvalidInput)`): fails when `re` or `ed` is not a finite number, `re` is 0 or less, or `ed` is less than 0. Correct the input that the error names, so that it is inside the limits of the table.
- `*NoValueError` (`errors.Is(err, ErrNoValue)`): fails when . It also fails when the formula gives no positive finite number. Do not correct the call. These inputs have no result. Use other values or another method.

**Example:**

```go
fd, _ := ff.ZigrangSylvester1(100000.0, 0.0001)
fmt.Printf("%.10g\n", fd)
```

Printed:

```text
0.01864689243
```

**Method:** It uses the formula of Zigrang and Sylvester (1982), first formula, written as one expression.

### `ZigrangSylvester2`

**In plain words:** Tells you the friction factor for swirling flow in a rough pipe, with the formula of Zigrang and Sylvester (1982), second formula. You need it when you want to compare this formula with others, or to repeat a published result.

**Call:** `func ZigrangSylvester2[T Float]( T) (T, error)`. Import the package as `ff`, so you call `ff.ZigrangSylvester2(...)`. For single precision, call `ff.ZigrangSylvester2[float32](...)`: the function then works in `float64` and rounds once to `float32`.

**Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|

**Result:** The Darcy friction factor, a number with no unit, greater than 0. Go gives it as `T` (the type of the inputs), with an `error` as second value. On an error the number is 0.

**Errors:**

- `*InvalidInputError` (`errors.Is(err, ErrInvalidInput)`): fails when `re` or `ed` is not a finite number, `re` is 0 or less, or `ed` is less than 0. Correct the input that the error names, so that it is inside the limits of the table.
- `*NoValueError` (`errors.Is(err, ErrNoValue)`): fails when . It also fails when the formula gives no positive finite number. Do not correct the call. These inputs have no result. Use other values or another method.

**Example:**

```go
fd, _ := ff.ZigrangSylvester2(100000.0, 0.0001)
fmt.Printf("%.10g\n", fd)
```

Printed:

```text
0.01850021312
```

**Method:** It uses the formula of Zigrang and Sylvester (1982), second formula, written as one expression.

### `Haaland`

**In plain words:** Tells you the friction factor for swirling flow in a rough pipe, with the formula of Haaland (1983). You need it when you want to compare this formula with others, or to repeat a published result.

**Call:** `func Haaland[T Float]( T) (T, error)`. Import the package as `ff`, so you call `ff.Haaland(...)`. For single precision, call `ff.Haaland[float32](...)`: the function then works in `float64` and rounds once to `float32`.

**Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|

**Result:** The Darcy friction factor, a number with no unit, greater than 0. Go gives it as `T` (the type of the inputs), with an `error` as second value. On an error the number is 0.

**Errors:**

- `*InvalidInputError` (`errors.Is(err, ErrInvalidInput)`): fails when `re` or `ed` is not a finite number, `re` is 0 or less, or `ed` is less than 0. Correct the input that the error names, so that it is inside the limits of the table.
- `*NoValueError` (`errors.Is(err, ErrNoValue)`): fails when . It also fails when the formula gives no positive finite number. Do not correct the call. These inputs have no result. Use other values or another method.

**Example:**

```go
fd, _ := ff.Haaland(100000.0, 0.0001)
fmt.Printf("%.10g\n", fd)
```

Printed:

```text
0.01826505301
```

**Method:** It uses the formula of Haaland (1983), written as one expression.

### `Serghides1`

**In plain words:** Tells you the friction factor for swirling flow in a rough pipe, with the formula of Serghides (1984), first formula. You need it when you want to compare this formula with others, or to repeat a published result.

**Call:** `func Serghides1[T Float]( T) (T, error)`. Import the package as `ff`, so you call `ff.Serghides1(...)`. For single precision, call `ff.Serghides1[float32](...)`: the function then works in `float64` and rounds once to `float32`.

**Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|

**Result:** The Darcy friction factor, a number with no unit, greater than 0. Go gives it as `T` (the type of the inputs), with an `error` as second value. On an error the number is 0.

**Errors:**

- `*InvalidInputError` (`errors.Is(err, ErrInvalidInput)`): fails when `re` or `ed` is not a finite number, `re` is 0 or less, or `ed` is less than 0. Correct the input that the error names, so that it is inside the limits of the table.
- `*NoValueError` (`errors.Is(err, ErrNoValue)`): fails when . It also fails when the formula gives no positive finite number. Do not correct the call. These inputs have no result. Use other values or another method.

**Example:**

```go
fd, _ := ff.Serghides1(100000.0, 0.0001)
fmt.Printf("%.10g\n", fd)
```

Printed:

```text
0.01851358983
```

**Method:** It uses the formula of Serghides (1984), first formula, written as one expression.

### `Serghides2`

**In plain words:** Tells you the friction factor for swirling flow in a rough pipe, with the formula of Serghides (1984), second formula. You need it when you want to compare this formula with others, or to repeat a published result.

**Call:** `func Serghides2[T Float]( T) (T, error)`. Import the package as `ff`, so you call `ff.Serghides2(...)`. For single precision, call `ff.Serghides2[float32](...)`: the function then works in `float64` and rounds once to `float32`.

**Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|

**Result:** The Darcy friction factor, a number with no unit, greater than 0. Go gives it as `T` (the type of the inputs), with an `error` as second value. On an error the number is 0.

**Errors:**

- `*InvalidInputError` (`errors.Is(err, ErrInvalidInput)`): fails when `re` or `ed` is not a finite number, `re` is 0 or less, or `ed` is less than 0. Correct the input that the error names, so that it is inside the limits of the table.
- `*NoValueError` (`errors.Is(err, ErrNoValue)`): fails when . It also fails when the formula gives no positive finite number. Do not correct the call. These inputs have no result. Use other values or another method.

**Example:**

```go
fd, _ := ff.Serghides2(100000.0, 0.0001)
fmt.Printf("%.10g\n", fd)
```

Printed:

```text
0.01848637756
```

**Method:** It uses the formula of Serghides (1984), second formula, written as one expression.

### `Tsal1989`

**In plain words:** Tells you the friction factor for swirling flow in a rough pipe, with the formula of Tsal (1989). You need it when you want to compare this formula with others, or to repeat a published result.

**Call:** `func Tsal1989[T Float]( T) (T, error)`. Import the package as `ff`, so you call `ff.Tsal1989(...)`. For single precision, call `ff.Tsal1989[float32](...)`: the function then works in `float64` and rounds once to `float32`.

**Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|

**Result:** The Darcy friction factor, a number with no unit, greater than 0. Go gives it as `T` (the type of the inputs), with an `error` as second value. On an error the number is 0.

**Errors:**

- `*InvalidInputError` (`errors.Is(err, ErrInvalidInput)`): fails when `re` or `ed` is not a finite number, `re` is 0 or less, or `ed` is less than 0. Correct the input that the error names, so that it is inside the limits of the table.
- `*NoValueError` (`errors.Is(err, ErrNoValue)`): fails when . It also fails when the formula gives no positive finite number. Do not correct the call. These inputs have no result. Use other values or another method.

**Example:**

```go
fd, _ := ff.Tsal1989(100000.0, 0.0001)
fmt.Printf("%.10g\n", fd)
```

Printed:

```text
0.01838299783
```

**Method:** It uses the formula of Tsal (1989), written as one expression.

### `Manadilli1997`

**In plain words:** Tells you the friction factor for swirling flow in a rough pipe, with the formula of Manadilli (1997). You need it when you want to compare this formula with others, or to repeat a published result.

**Call:** `func Manadilli1997[T Float]( T) (T, error)`. Import the package as `ff`, so you call `ff.Manadilli1997(...)`. For single precision, call `ff.Manadilli1997[float32](...)`: the function then works in `float64` and rounds once to `float32`.

**Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|

**Result:** The Darcy friction factor, a number with no unit, greater than 0. Go gives it as `T` (the type of the inputs), with an `error` as second value. On an error the number is 0.

**Errors:**

- `*InvalidInputError` (`errors.Is(err, ErrInvalidInput)`): fails when `re` or `ed` is not a finite number, `re` is 0 or less, or `ed` is less than 0. Correct the input that the error names, so that it is inside the limits of the table.
- `*NoValueError` (`errors.Is(err, ErrNoValue)`): fails when . It also fails when the formula gives no positive finite number. Do not correct the call. These inputs have no result. Use other values or another method.

**Example:**

```go
fd, _ := ff.Manadilli1997(100000.0, 0.0001)
fmt.Printf("%.10g\n", fd)
```

Printed:

```text
0.0185696465
```

**Method:** It uses the formula of Manadilli (1997), written as one expression.

### `Romeo2002`

**In plain words:** Tells you the friction factor for swirling flow in a rough pipe, with the formula of Romeo (2002). You need it when you want to compare this formula with others, or to repeat a published result.

**Call:** `func Romeo2002[T Float]( T) (T, error)`. Import the package as `ff`, so you call `ff.Romeo2002(...)`. For single precision, call `ff.Romeo2002[float32](...)`: the function then works in `float64` and rounds once to `float32`.

**Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|

**Result:** The Darcy friction factor, a number with no unit, greater than 0. Go gives it as `T` (the type of the inputs), with an `error` as second value. On an error the number is 0.

**Errors:**

- `*InvalidInputError` (`errors.Is(err, ErrInvalidInput)`): fails when `re` or `ed` is not a finite number, `re` is 0 or less, or `ed` is less than 0. Correct the input that the error names, so that it is inside the limits of the table.
- `*NoValueError` (`errors.Is(err, ErrNoValue)`): fails when . It also fails when the formula gives no positive finite number. Do not correct the call. These inputs have no result. Use other values or another method.

**Example:**

```go
fd, _ := ff.Romeo2002(100000.0, 0.0001)
fmt.Printf("%.10g\n", fd)
```

Printed:

```text
0.01853029122
```

**Method:** It uses the formula of Romeo (2002), written as one expression.

### `SonnadGoudar2006`

**In plain words:** Tells you the friction factor for swirling flow in a rough pipe, with the formula of Sonnad and Goudar (2006). You need it when you want to compare this formula with others, or to repeat a published result.

**Call:** `func SonnadGoudar2006[T Float]( T) (T, error)`. Import the package as `ff`, so you call `ff.SonnadGoudar2006(...)`. For single precision, call `ff.SonnadGoudar2006[float32](...)`: the function then works in `float64` and rounds once to `float32`.

**Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|

**Result:** The Darcy friction factor, a number with no unit, greater than 0. Go gives it as `T` (the type of the inputs), with an `error` as second value. On an error the number is 0.

**Errors:**

- `*InvalidInputError` (`errors.Is(err, ErrInvalidInput)`): fails when `re` or `ed` is not a finite number, `re` is 0 or less, or `ed` is less than 0. Correct the input that the error names, so that it is inside the limits of the table.
- `*NoValueError` (`errors.Is(err, ErrNoValue)`): fails when . It also fails when the formula gives no positive finite number. Do not correct the call. These inputs have no result. Use other values or another method.

**Example:**

```go
fd, _ := ff.SonnadGoudar2006(100000.0, 0.0001)
fmt.Printf("%.10g\n", fd)
```

Printed:

```text
0.01859712699
```

**Method:** It uses the formula of Sonnad and Goudar (2006), written as one expression.

### `RaoKumar2007`

**In plain words:** Tells you the friction factor for swirling flow in a rough pipe, with the formula of Rao and Kumar (2007). You need it when you want to compare this formula with others, or to repeat a published result.

**Call:** `func RaoKumar2007[T Float]( T) (T, error)`. Import the package as `ff`, so you call `ff.RaoKumar2007(...)`. For single precision, call `ff.RaoKumar2007[float32](...)`: the function then works in `float64` and rounds once to `float32`.

**Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|

**Result:** The Darcy friction factor, a number with no unit, greater than 0. Go gives it as `T` (the type of the inputs), with an `error` as second value. On an error the number is 0.

**Errors:**

- `*InvalidInputError` (`errors.Is(err, ErrInvalidInput)`): fails when `re` or `ed` is not a finite number, `re` is 0 or less, or `ed` is less than 0. Correct the input that the error names, so that it is inside the limits of the table.
- `*NoValueError` (`errors.Is(err, ErrNoValue)`): fails when . It also fails when the formula gives no positive finite number. Do not correct the call. These inputs have no result. Use other values or another method.

**Example:**

```go
fd, _ := ff.RaoKumar2007(100000.0, 0.0001)
fmt.Printf("%.10g\n", fd)
```

Printed:

```text
0.01197759335
```

**Method:** It uses the formula of Rao and Kumar (2007), written as one expression.

### `Buzzelli2008`

**In plain words:** Tells you the friction factor for swirling flow in a rough pipe, with the formula of Buzzelli (2008). You need it when you want to compare this formula with others, or to repeat a published result.

**Call:** `func Buzzelli2008[T Float]( T) (T, error)`. Import the package as `ff`, so you call `ff.Buzzelli2008(...)`. For single precision, call `ff.Buzzelli2008[float32](...)`: the function then works in `float64` and rounds once to `float32`.

**Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|

**Result:** The Darcy friction factor, a number with no unit, greater than 0. Go gives it as `T` (the type of the inputs), with an `error` as second value. On an error the number is 0.

**Errors:**

- `*InvalidInputError` (`errors.Is(err, ErrInvalidInput)`): fails when `re` or `ed` is not a finite number, `re` is 0 or less, or `ed` is less than 0. Correct the input that the error names, so that it is inside the limits of the table.
- `*NoValueError` (`errors.Is(err, ErrNoValue)`): fails when . It also fails when the formula gives no positive finite number. Do not correct the call. These inputs have no result. Use other values or another method.

**Example:**

```go
fd, _ := ff.Buzzelli2008(100000.0, 0.0001)
fmt.Printf("%.10g\n", fd)
```

Printed:

```text
0.0185139484
```

**Method:** It uses the formula of Buzzelli (2008), written as one expression.

### `AvciKaragoz2009`

**In plain words:** Tells you the friction factor for swirling flow in a rough pipe, with the formula of Avci and Karagoz (2009). You need it when you want to compare this formula with others, or to repeat a published result.

**Call:** `func AvciKaragoz2009[T Float]( T) (T, error)`. Import the package as `ff`, so you call `ff.AvciKaragoz2009(...)`. For single precision, call `ff.AvciKaragoz2009[float32](...)`: the function then works in `float64` and rounds once to `float32`.

**Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|

**Result:** The Darcy friction factor, a number with no unit, greater than 0. Go gives it as `T` (the type of the inputs), with an `error` as second value. On an error the number is 0.

**Errors:**

- `*InvalidInputError` (`errors.Is(err, ErrInvalidInput)`): fails when `re` or `ed` is not a finite number, `re` is 0 or less, or `ed` is less than 0. Correct the input that the error names, so that it is inside the limits of the table.
- `*NoValueError` (`errors.Is(err, ErrNoValue)`): fails when . It also fails when the formula gives no positive finite number. Do not correct the call. These inputs have no result. Use other values or another method.

**Example:**

```go
fd, _ := ff.AvciKaragoz2009(100000.0, 0.0001)
fmt.Printf("%.10g\n", fd)
```

Printed:

```text
0.01857058061
```

**Method:** It uses the formula of Avci and Karagoz (2009), written as one expression.

### `Papaevangelo2010`

**In plain words:** Tells you the friction factor for swirling flow in a rough pipe, with the formula of Papaevangelo (2010). You need it when you want to compare this formula with others, or to repeat a published result.

**Call:** `func Papaevangelo2010[T Float]( T) (T, error)`. Import the package as `ff`, so you call `ff.Papaevangelo2010(...)`. For single precision, call `ff.Papaevangelo2010[float32](...)`: the function then works in `float64` and rounds once to `float32`.

**Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|

**Result:** The Darcy friction factor, a number with no unit, greater than 0. Go gives it as `T` (the type of the inputs), with an `error` as second value. On an error the number is 0.

**Errors:**

- `*InvalidInputError` (`errors.Is(err, ErrInvalidInput)`): fails when `re` or `ed` is not a finite number, `re` is 0 or less, or `ed` is less than 0. Correct the input that the error names, so that it is inside the limits of the table.
- `*NoValueError` (`errors.Is(err, ErrNoValue)`): fails when . It also fails when the formula gives no positive finite number. Do not correct the call. These inputs have no result. Use other values or another method.

**Example:**

```go
fd, _ := ff.Papaevangelo2010(100000.0, 0.0001)
fmt.Printf("%.10g\n", fd)
```

Printed:

```text
0.01852512842
```

**Method:** It uses the formula of Papaevangelo (2010), written as one expression.

### `brkic_2011_1` (Go: `Brkic2011One`)

**In plain words:** Tells you the friction factor for swirling flow in a rough pipe, with the formula of Brkic (2011), first formula. You need it when you want to compare this formula with others, or to repeat a published result.

**Call:** `func Brkic2011One[T Float]( T) (T, error)`. Import the package as `ff`, so you call `ff.Brkic2011One(...)`. For single precision, call `ff.Brkic2011One[float32](...)`: the function then works in `float64` and rounds once to `float32`.

**Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|

**Result:** The Darcy friction factor, a number with no unit, greater than 0. Go gives it as `T` (the type of the inputs), with an `error` as second value. On an error the number is 0.

**Errors:**

- `*InvalidInputError` (`errors.Is(err, ErrInvalidInput)`): fails when `re` or `ed` is not a finite number, `re` is 0 or less, or `ed` is less than 0. Correct the input that the error names, so that it is inside the limits of the table.
- `*NoValueError` (`errors.Is(err, ErrNoValue)`): fails when . It also fails when the formula gives no positive finite number. Do not correct the call. These inputs have no result. Use other values or another method.

**Example:**

```go
fd, _ := ff.Brkic2011One(100000.0, 0.0001)
fmt.Printf("%.10g\n", fd)
```

Printed:

```text
0.01812455874
```

**Method:** It uses the formula of Brkic (2011), first formula, written as one expression.

### `brkic_2011_2` (Go: `Brkic2011Two`)

**In plain words:** Tells you the friction factor for swirling flow in a rough pipe, with the formula of Brkic (2011), second formula. You need it when you want to compare this formula with others, or to repeat a published result.

**Call:** `func Brkic2011Two[T Float]( T) (T, error)`. Import the package as `ff`, so you call `ff.Brkic2011Two(...)`. For single precision, call `ff.Brkic2011Two[float32](...)`: the function then works in `float64` and rounds once to `float32`.

**Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|

**Result:** The Darcy friction factor, a number with no unit, greater than 0. Go gives it as `T` (the type of the inputs), with an `error` as second value. On an error the number is 0.

**Errors:**

- `*InvalidInputError` (`errors.Is(err, ErrInvalidInput)`): fails when `re` or `ed` is not a finite number, `re` is 0 or less, or `ed` is less than 0. Correct the input that the error names, so that it is inside the limits of the table.
- `*NoValueError` (`errors.Is(err, ErrNoValue)`): fails when . It also fails when the formula gives no positive finite number. Do not correct the call. These inputs have no result. Use other values or another method.

**Example:**

```go
fd, _ := ff.Brkic2011Two(100000.0, 0.0001)
fmt.Printf("%.10g\n", fd)
```

Printed:

```text
0.01861974541
```

**Method:** It uses the formula of Brkic (2011), second formula, written as one expression.

### `Fang2011`

**In plain words:** Tells you the friction factor for swirling flow in a rough pipe, with the formula of Fang (2011). You need it when you want to compare this formula with others, or to repeat a published result.

**Call:** `func Fang2011[T Float]( T) (T, error)`. Import the package as `ff`, so you call `ff.Fang2011(...)`. For single precision, call `ff.Fang2011[float32](...)`: the function then works in `float64` and rounds once to `float32`.

**Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|

**Result:** The Darcy friction factor, a number with no unit, greater than 0. Go gives it as `T` (the type of the inputs), with an `error` as second value. On an error the number is 0.

**Errors:**

- `*InvalidInputError` (`errors.Is(err, ErrInvalidInput)`): fails when `re` or `ed` is not a finite number, `re` is 0 or less, or `ed` is less than 0. Correct the input that the error names, so that it is inside the limits of the table.
- `*NoValueError` (`errors.Is(err, ErrNoValue)`): fails when . It also fails when the formula gives no positive finite number. Do not correct the call. These inputs have no result. Use other values or another method.

**Example:**

```go
fd, _ := ff.Fang2011(100000.0, 0.0001)
fmt.Printf("%.10g\n", fd)
```

Printed:

```text
0.01848139068
```

**Method:** It uses the formula of Fang (2011), written as one expression.

### `FrictionFactor`

**In plain words:** Tells you the friction factor when you do not care which formula is used. It uses the smooth-flow formula for slow flow and the Clamond solution for fast flow.

**Call:** `func FrictionFactor[T Float]( T) (T, error)`. Import the package as `ff`, so you call `ff.FrictionFactor(...)`. For single precision, call `ff.FrictionFactor[float32](...)`: the function then works in `float64` and rounds once to `float32`.

**Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|

**Result:** The Darcy friction factor, a number with no unit, greater than 0. Go gives it as `T` (the type of the inputs), with an `error` as second value. On an error the number is 0.

**Errors:**

- `*InvalidInputError` (`errors.Is(err, ErrInvalidInput)`): fails when `re` or `ed` is not a finite number, `re` is 0 or less, or `ed` is less than 0. Correct the input that the error names, so that it is inside the limits of the table.
- `*NoValueError` (`errors.Is(err, ErrNoValue)`): fails when . It also fails when the formula gives no positive finite number. Do not correct the call. These inputs have no result. Use other values or another method.

**Example:**

```go
fd, _ := ff.FrictionFactor(100000.0, 0.0001)
fmt.Printf("%.10g\n", fd)
```

Printed:

```text
0.01851386608
```

**Method:** It calls `friction_factor_with` with the method `Clamond`.

### `FrictionFactorWith`

**In plain words:** Tells you the friction factor with the method that you pick. Use it when you want to compare methods or to repeat the work of a book.

**Call:** `func FrictionFactorWith[T Float](m Method, re, ed T) (T, error)`. Import the package as `ff`, so you call `ff.FrictionFactorWith(...)`. For single precision, call `ff.FrictionFactorWith[float32](...)`: the function then works in `float64` and rounds once to `float32`.

**Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|

**Result:** The Darcy friction factor, a number with no unit, greater than 0. Below the Reynolds number 2040 every method gives the laminar value. Go gives it as `T` (the type of the inputs), with an `error` as second value. On an error the number is 0.

**Errors:**

- `*InvalidInputError` (`errors.Is(err, ErrInvalidInput)`): fails when `re` or `ed` is not a finite number, `re` is 0 or less, or `ed` is less than 0. Correct the input that the error names, so that it is inside the limits of the table.
- `*NoValueError` (`errors.Is(err, ErrNoValue)`): fails when . It also fails when the formula gives no positive finite number. Do not correct the call. These inputs have no result. Use other values or another method.

**Example:**

```go
fd, _ := ff.FrictionFactorWith(ff.MethodHaaland, 100000.0, 0.0001)
fmt.Printf("%.10g\n", fd)
```

Printed:

```text
0.01826505301
```

**Method:** It checks the inputs, uses the laminar formula below 2040, and calls the chosen function above it.

### `DarcyWeisbach`

**In plain words:** Tells you how much pressure the fluid loses along a pipe, when you already know the friction factor and the speed.

**Call:** `func DarcyWeisbach[T Float]( T) (T, error)`. Import the package as `ff`, so you call `ff.DarcyWeisbach(...)`. For single precision, call `ff.DarcyWeisbach[float32](...)`: the function then works in `float64` and rounds once to `float32`.

**Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|

**Result:** The pressure drop in Pa, greater than 0. Go gives it as `T` (the type of the inputs), with an `error` as second value. On an error the number is 0.

**Errors:**

- `*InvalidInputError` (`errors.Is(err, ErrInvalidInput)`): fails when `fd`, `l`, `d` or `rho` is not finite or is 0 or less, or `v` is not finite or is less than 0. Correct the input that the error names, so that it is inside the limits of the table.
- `*NoValueError` (`errors.Is(err, ErrNoValue)`): fails when . It also fails when the result is not positive and finite, for example when `v` is 0. Do not correct the call. These inputs have no result. Use other values or another method.

**Example:**

```go
fd, _ := ff.DarcyWeisbach(0.02, 100.0, 0.1, 1000.0, 2.0)
fmt.Printf("%.10g\n", fd)
```

Printed:

```text
40000
```

**Method:** It multiplies the friction factor, the length divided by the diameter, and half of the density times the speed squared.

### `OnePhaseDp`

**In plain words:** Tells you how much pressure a single liquid or gas loses along a round pipe, when you know how much flows and what the fluid is.

**Call:** `func OnePhaseDp[T Float](m, rho, mu, d, roughness, l T) (T, error)`. Import the package as `ff`, so you call `ff.OnePhaseDp(...)`. For single precision, call `ff.OnePhaseDp[float32](...)`: the function then works in `float64` and rounds once to `float32`.

**Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|

**Result:** The pressure drop in Pa, greater than 0. Go gives it as `T` (the type of the inputs), with an `error` as second value. On an error the number is 0.

**Errors:**

- `*InvalidInputError` (`errors.Is(err, ErrInvalidInput)`): fails when An input is outside its range. Correct the input that the error names, so that it is inside the limits of the table.
- `*NoValueError` (`errors.Is(err, ErrNoValue)`): fails when . It also fails when a value that the function works out, such as the speed, is not finite, or when the result is not positive and finite. Do not correct the call. These inputs have no result. Use other values or another method.

**Example:**

```go
fd, _ := ff.OnePhaseDp(10.0, 1000.0, 1e-5, 0.1, 0.0, 1.0)
fmt.Printf("%.10g\n", fd)
```

Printed:

```text
63.43447321
```

**Method:** It works out the speed and the Reynolds number, finds the friction factor with `friction_factor`, and then uses `darcy_weisbach`.

### `Name`

**In plain words:** Tells you the short text name of a method, for example for a menu or a report. You call it as `Method::name`.

In Go, the call is the method `Name` of a `Method` value. The method `String` gives the same text.

**Call:** `func (m Method) Name() string`

**Inputs:** the receiver `m`, one `Method` value.

**Result:** A fixed text, for example `moody`. A value that is not a known method gives the empty text.

**Errors:** None. This function never fails.

**Example:**

```go
fmt.Println(ff.MethodMoody.Name())
```

Printed:

```text
moody
```

**Method:** It returns a fixed name for each method.

## Errors

Every value function returns `(T, error)`. There are two kinds of error. Test the kind with `errors.Is` and a sentinel (a fixed error value). Read the fields with `errors.As` and a pointer to the error type.

| Kind | Sentinel | Type | Fields | Meaning |
|---|---|---|---|---|
| Invalid input | `ErrInvalidInput` | `*InvalidInputError` | `Name`, `Reason` | An input is NaN, infinite or outside its limits. `Name` is the input, for example `re`. |
| No value | `ErrNoValue` | `*NoValueError` | `Reason` | The inputs are valid, but the formula has no positive finite result. |

The text of an error is `invalid input <name>: <reason>` or `no value: <reason>`. An unknown `Method` value gives an `InvalidInputError` with the name `method`.

```go
_, err := ff.Colebrook(-1.0, 1e-4)
if errors.Is(err, ff.ErrInvalidInput) {
	var invalid *ff.InvalidInputError
	errors.As(err, &invalid)
	fmt.Println(invalid.Name)
}
```

## Number types

- All functions are generic over `Float`. `Float` is `float32` or `float64`, or a type whose underlying type is one of them. An untyped constant such as `1e5` gives `float64`.
- For `float32`, the function works in `float64` and rounds once to `float32`. Expect a relative error of a few `float32` machine epsilons. A very large or very small input can overflow or underflow, and the library then gives an error.
- `Method` is an integer type. Use the constants, for example `MethodClamond`.
- Inputs have no unit, except in the pressure functions, which use SI units.

## Accuracy

The library has a validation report: [validation-report.json](https://github.com/ricemath/ricemath-fluid-friction/blob/main/docs/validation-report.json).
It holds 4,484 test inputs for `float64` (double precision) and 4,482 for `float32` (single precision).
Each formula was compared with a reference answer that was worked out with 60 digits (the mpmath library).

- The error unit is the *machine epsilon*: the smallest step between two numbers of that type. It is about 2.2e-16 for `float64` and 1.2e-7 for `float32`.
- The largest error for `float64` is 13.56 machine epsilons, for `colebrook`. That is a relative error of about 3.0e-15.
- The largest error for `float32` is 9.95 machine epsilons, for `clamond`.
- These numbers are for the test inputs. They are not a limit for all possible inputs.
- A correlation is a fitted formula. It is close to the Colebrook equation only inside its own range, and this library does not check that range. Read the formula page of the method before you rely on it.
- Go uses its own maths functions (`math.Log`, `math.Pow` and others). Their last bits differ from the Rust library. The tests check that the Go results agree with the reference values inside the test tolerances, and not that every bit is equal.

## Versions

- **Tag form:** each release is the git tag `go/vX.Y.Z`, for example `go/v0.1.2`.
- **Version number:** it is the version of the Rust crate. The constant `Version` holds it.
- **Stability:** v0 makes no stability promise.
- **Changes:** [CHANGELOG.md](CHANGELOG.md) lists them.

## Release notes

Version 0.1.2 is the first Go release. Read [CHANGELOG.md](CHANGELOG.md) for the changes.

## Documentation

- https://pkg.go.dev/ricemath.com/fluid-friction
- https://github.com/ricemath/ricemath-fluid-friction/blob/HEAD/docs/go.md

Ask a question or report a fault on the [issues page](https://github.com/ricemath/ricemath-fluid-friction/issues). To work on the package, read [CONTRIBUTING.md](CONTRIBUTING.md).

## Licence

MIT OR Apache-2.0. The licence texts are [LICENSE-MIT](LICENSE-MIT) and [LICENSE-APACHE](LICENSE-APACHE).

## Technical notes

These notes are for people who work on the Go package.

### Results and bits

Go uses `math.Log`, `Log10`, `Log1p`, `Exp`, `Pow` and `Cbrt`. They give other last bits than
the libm routines of the Rust. So Go results equal the Rust results only within the fixture
tolerances `k * eps`, not in every bit. `sqrt` is correctly rounded in both.

For `float32`, Go computes each function in `float64` and rounds once.

FMA rule: products that feed a sum are written `T(x*y) + z`, so no architecture fuses them into
an FMA.

### Tests

The Go tests replay the four fixture files (`friction.tsv`, `friction_f32.tsv`, `pressure.tsv`
and `pressure_f32.tsv` in `tests/fixtures/`) with the routes of `tests/common/mod.rs`.

The Go steps of `tools/gate.sh` run these checks from `go/`; a step prints `SKIPPED` when its
tool is not installed:

- `go build ./...` and `go vet ./...`, with no `require` line and no `go.sum`;
- `gofumpt -l .` and `goimports -l .`;
- `staticcheck ./...`;
- `golangci-lint run ./...` with `go/.golangci.yml`;
- `go test -race ./...` and one run of each benchmark;
- cross builds (`GOOS`, `GOARCH`) for linux/arm64, darwin/arm64, windows/amd64, js/wasm and
  big-endian linux/s390x (with `go vet` for the last one).

The README examples are tested by `go/docs_readme_test.go`: it runs each example call and each program of this page, and compares the output with the text of the page.

### cgo package

Import `ricemath.com/fluid-friction/cgo` as `frictioncgo`. It needs cgo, a C compiler and the static library: first run `cargo build --release -p ricemath-fluid-friction-capi` from the repository root. All 38 functions have float64 signatures and float32 variants with suffix `F32`. Methods and errors use the pure Go types. With `CGO_ENABLED=0`, only package documentation builds. Choose pure Go by default for its simpler build, cross compilation and speed in this run. Choose cgo when Rust bits are required; scalar C calls and status conversion add overhead. These timings are one run, not a platform-wide guarantee.

cgo retains the Rust bits; pure Go agrees within fixture tolerances. `TestAgreement` covers four fixture files and logs counts per function and precision: 8,095/9,454 successful evaluations have equal bits (85.63%). Rows with oracle `-` give `ErrNoValue` in both packages and are excluded. One run of `go test -run '^$' -bench . -benchtime 1s ./cgo/` from `go/`, on Intel(R) Xeon(R) CPU @ 2.80GHz, at `re = 1e5`, `ed = 1e-4`:

| Benchmark | BenchmarkColebrookGo | BenchmarkColebrookCgo | BenchmarkClamondGo | BenchmarkClamondCgo |
|---|---:|---:|---:|---:|
| ns/op | 299.9 | 482.0 | 124.5 | 265.0 |

Not in this language: alshul_1952_propagate, alshul_1952_u, avci_karagoz_2009_propagate, avci_karagoz_2009_u, barr_1981_propagate, barr_1981_u, blasius_propagate, blasius_u, brkic_2011_1_propagate, brkic_2011_1_u, brkic_2011_2_propagate, brkic_2011_2_u, buzzelli_2008_propagate, buzzelli_2008_u, chen_1979_propagate, chen_1979_u, churchill_1973_propagate, churchill_1973_u, churchill_1977_propagate, churchill_1977_u, clamond_propagate, clamond_u, colebrook_propagate, colebrook_u, darcy_weisbach_propagate, darcy_weisbach_u, eck_1973_propagate, eck_1973_u, fang_2011_propagate, fang_2011_u, friction_factor_propagate, friction_factor_u, friction_factor_with_propagate, friction_factor_with_u, haaland_propagate, haaland_u, jain_1976_propagate, jain_1976_u, laminar_propagate, laminar_u, manadilli_1997_propagate, manadilli_1997_u, moody_propagate, moody_u, one_phase_dp_propagate, one_phase_dp_u, papaevangelo_2010_propagate, papaevangelo_2010_u, prandtl_von_karman_nikuradse_propagate, prandtl_von_karman_nikuradse_u, rao_kumar_2007_propagate, rao_kumar_2007_u, romeo_2002_propagate, romeo_2002_u, round_1980_propagate, round_1980_u, serghides_1_propagate, serghides_1_u, serghides_2_propagate, serghides_2_u, shacham_1980_propagate, shacham_1980_u, sonnad_goudar_2006_propagate, sonnad_goudar_2006_u, swamee_jain_1976_propagate, swamee_jain_1976_u, tsal_1989_propagate, tsal_1989_u, von_karman_propagate, von_karman_u, wood_1966_propagate, wood_1966_u, zigrang_sylvester_1_propagate, zigrang_sylvester_1_u, zigrang_sylvester_2_propagate, zigrang_sylvester_2_u

---
**[justanyone.com](https://justanyone.com)** is the home page of Kevin J. Rice, who makes this library.

Copyright (c) 2026 Kevin J. Rice. Licensed under the [MIT licence](https://github.com/ricemath/ricemath-fluid-friction/blob/main/LICENSE-MIT) or the [Apache Licence 2.0](https://github.com/ricemath/ricemath-fluid-friction/blob/main/LICENSE-APACHE), at your option.

<!-- user-page -->
