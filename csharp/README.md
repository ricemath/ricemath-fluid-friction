# fluidfriction for C# and .NET

**Languages:** [Rust](https://github.com/ricemath/ricemath-fluid-friction/blob/main/README.md) | [Go](https://github.com/ricemath/ricemath-fluid-friction/blob/main/go/README.md) | [Python](https://github.com/ricemath/ricemath-fluid-friction/blob/main/python/README.md) | [JavaScript and TypeScript](https://github.com/ricemath/ricemath-fluid-friction/blob/main/wasm/js/README.md) | [C](https://github.com/ricemath/ricemath-fluid-friction/blob/main/docs/c-api.md) | [R](https://github.com/ricemath/ricemath-fluid-friction/blob/main/r/README.md) | [Perl](https://github.com/ricemath/ricemath-fluid-friction/blob/main/docs/perl.md) | [Java](https://github.com/ricemath/ricemath-fluid-friction/blob/main/java/README.md) | [Ada](https://github.com/ricemath/ricemath-fluid-friction/blob/main/docs/ada.md) | [Kotlin (under construction)](https://github.com/ricemath/ricemath-fluid-friction/blob/main/docs/pages/under-construction.md#kotlin) | [Fortran](https://github.com/ricemath/ricemath-fluid-friction/blob/main/fortran/README.md) | [MATLAB and Octave](https://github.com/ricemath/ricemath-fluid-friction/blob/main/docs/matlab.md) | [C# and .NET](https://github.com/ricemath/ricemath-fluid-friction/blob/main/csharp/README.md) | [Excel](https://github.com/ricemath/ricemath-fluid-friction/blob/main/docs/excel.md) | [PHP (under construction)](https://github.com/ricemath/ricemath-fluid-friction/blob/main/docs/pages/under-construction.md#php) | [Swift (under construction)](https://github.com/ricemath/ricemath-fluid-friction/blob/main/docs/pages/under-construction.md#swift) | [Visual Basic (under construction)](https://github.com/ricemath/ricemath-fluid-friction/blob/main/docs/pages/under-construction.md#vb) | [COBOL](https://github.com/ricemath/ricemath-fluid-friction/blob/main/cobol/README.md)

Water, oil and air rub against the wall of a pipe when they flow. This rubbing wastes some of the push that moves the fluid. This library tells you how strong the rubbing is. It gives you one number, the *friction factor*. It can also turn that number into a *pressure drop*, which is the pressure that the fluid loses along the pipe. An engineer who sizes a pump, a plumber who picks a pipe size, and a student who does homework can all use it. For example, you can ask: "Water flows at 10 kg every second in a smooth pipe that is 0.1 m wide and 1 m long. How much pressure does it lose?" The answer is about 63.4 Pa.

The assembly `RiceMath.FluidFriction` calls the C library of this project. It uses source-generated P/Invoke (`LibraryImport`). It needs no other package. You can call it from C#, F# and Visual Basic.

## Install

- **.NET version:** .NET 10 or newer.
- **Build it from the source.** Until the package is on NuGet, build it from the source. Do these steps in a copy of this repository:
  1. Run `cargo build --release -p ricemath-fluid-friction-capi` to build the C library.
  2. Run `dotnet build csharp/src/RiceMath.FluidFriction.csproj`.
  3. In your project, run `dotnet add reference csharp/src/RiceMath.FluidFriction.csproj` (use the path of the copy).
  4. Set the environment variable `RICEMATH_FLUID_FRICTION_LIB` to the full path of the C library file that step 1 made (in `target/release/`).
- **Install from NuGet (later).** When the package is on NuGet, this command installs it: `dotnet add package RiceMath.FluidFriction`. The package then holds the C library, so you install nothing else.
- **Platforms in the package:** linux-x64, linux-arm64, osx-x64, osx-arm64 and win-x64. The platform win-arm64 is not in the package, because no workflow of this project builds the C library for it. On win-arm64, build the library yourself and set `RICEMATH_FLUID_FRICTION_LIB`.
- **The C library:** the assembly calls the library `ricemath_fluid_friction_capi`. Build it with `cargo build --release -p ricemath-fluid-friction-capi`. The file is `libricemath_fluid_friction_capi.so` on Linux, `libricemath_fluid_friction_capi.dylib` on macOS and `ricemath_fluid_friction_capi.dll` on Windows.
- **How the assembly finds the library:** it uses the first of these that works. (1) The file named by the environment variable `RICEMATH_FLUID_FRICTION_LIB`. (2) A library of the package, in `runtimes/<platform>/native/` or next to the assembly. (3) The system library search. When none works, the error message names the variable and the file name to look for.

## Example

This program asks for a pressure drop, for one friction factor, and then makes an error on purpose.

```csharp
using System.Globalization;
using RiceMath.FluidFriction;

double dp = FluidFriction.OnePhaseDp(10.0, 1000.0, 1e-5, 0.1, 0.0, 1.0);
Console.WriteLine("pressure drop: " + dp.ToString("F4", CultureInfo.InvariantCulture) + " Pa");
Console.WriteLine("colebrook: " + FluidFriction.Colebrook(1e5, 1e-4).ToString("F10", CultureInfo.InvariantCulture));
try
{
    FluidFriction.Colebrook(-1.0, 0.0);
}
catch (FluidFrictionException e)
{
    Console.WriteLine(e.Kind + " at input " + e.InputIndex + " (" + e.KindName + ")");
}
```

Output:

```text
pressure drop: 63.4345 Pa
colebrook: 0.0185138661
InvalidInput at input 0 (invalid_input)
```

### The same call in F#

```fsharp
open RiceMath.FluidFriction

let dp = FluidFriction.OnePhaseDp(10.0, 1000.0, 1e-5, 0.1, 0.0, 1.0)
printfn "pressure drop: %.4f Pa" dp

try
    FluidFriction.Colebrook(-1.0, 0.0) |> ignore
with :? FluidFrictionException as e ->
    printfn "%A at input %d (%s)" e.Kind e.InputIndex e.KindName
```

### The same call in Visual Basic

```vb
Imports System.Globalization
Imports RiceMath.FluidFriction

Module Example
    Sub Main()
        Dim dp As Double = FluidFriction.OnePhaseDp(10.0, 1000.0, 0.00001, 0.1, 0.0, 1.0)
        Console.WriteLine("pressure drop: " & dp.ToString("F4", CultureInfo.InvariantCulture) & " Pa")
        Try
            FluidFriction.Colebrook(-1.0, 0.0)
        Catch e As FluidFrictionException
            Console.WriteLine(e.Kind.ToString() & " at input " & e.InputIndex & " (" & e.KindName & ")")
        End Try
    End Sub
End Module
```

## Functions

Every function has a `double` form and a `float` form. They are static methods of `FluidFriction`. A method takes plain numbers and returns a plain number. No function of the C library takes an array or a callback, and no function returns a structure, so no method needs a `readonly record struct`, a `ReadOnlySpan` or a delegate. The C# methods are named in PascalCase: `Alshul1952`, `ZigrangSylvester1` and `Brkic2011_1`.

Also in `FluidFriction`:
### MethodName

**In plain words:** Tells you the short text name of a method, for example for a menu or a report.

**C#:** `FluidFriction.MethodName(Method method)`. `Method` is an enum of the 34 methods. `FluidFriction.MethodCount()` returns 34, `FluidFriction.Version()` returns the version text of the C library and `FluidFriction.LaminarTransitionPipe()` returns 2040, the Reynolds number below which flow in a round pipe counts as laminar.

**Not in C#:** `rm_friction_status_kind`, `rm_friction_status_input` and `rm_friction_status_name` of the C library have no C# method. The assembly reads a status code and turns it into a `FluidFrictionException`, so that a status code never reaches your code. Read the error kind and the input position from the exception.

**Not in C# either:** `rm_friction_pipe_pressure_drop` (and `rm_friction_pipe_pressure_drop_f32`) of the C library. It gives a record of several results; the single functions that it joins are in this language.

### Version

**In plain words:** Tells you the version text of the C library inside the package.

**C#:** `FluidFriction.Version()` returns a `string`.

### MethodCount

**In plain words:** Tells you how many methods the library has.

**C#:** `FluidFriction.MethodCount()` returns an `int`, 34.

### LaminarTransitionPipe

**In plain words:** Tells you the Reynolds number below which flow in a round pipe counts as laminar.

**C#:** `FluidFriction.LaminarTransitionPipe()` returns a `double`, 2040.

### Laminar


**In plain words:** Tells you the friction factor for slow, smooth flow. You need it when the Reynolds number is below about 2040.

**C#:** `FluidFriction.Laminar(double re)` and `FluidFriction.Laminar(float re)`. Both return a number of the same type as the inputs.

**Inputs:**

- `re`: the Reynolds number. No unit. It must be a finite number greater than 0.

**Result:** The Darcy friction factor, a number with no unit, greater than 0.

**It fails when:** `re` is not a finite number or is 0 or less (`ErrorKind.InvalidInput`). It also fails when the formula gives no positive finite number (`ErrorKind.NoValue`).

**Method:** It divides 64 by the Reynolds number.

### Colebrook


**In plain words:** Tells you the friction factor for swirling flow in a pipe with a rough wall, from the standard Colebrook equation. Use it when you want the exact answer and not an estimate.

**C#:** `FluidFriction.Colebrook(double re, double ed)` and `FluidFriction.Colebrook(float re, float ed)`. Both return a number of the same type as the inputs.

**Inputs:**

- `re`: the Reynolds number. No unit. It must be a finite number greater than 0.
- `ed`: the relative roughness (roughness divided by diameter). No unit. It must be a finite number of 0 or more.

**Result:** The Darcy friction factor, a number with no unit, greater than 0.

**It fails when:** `re` or `ed` is not a finite number, `re` is 0 or less, or `ed` is less than 0 (`ErrorKind.InvalidInput`). It also fails when the formula gives no positive finite number (`ErrorKind.NoValue`).

**Method:** It solves the Colebrook equation with the Lambert W function.

### Clamond


**In plain words:** Tells you the friction factor for swirling flow. It is almost as exact as `colebrook` and it is faster. It is the best choice for most work.

**C#:** `FluidFriction.Clamond(double re, double ed)` and `FluidFriction.Clamond(float re, float ed)`. Both return a number of the same type as the inputs.

**Inputs:**

- `re`: the Reynolds number. No unit. It must be a finite number greater than 0.
- `ed`: the relative roughness (roughness divided by diameter). No unit. It must be a finite number of 0 or more.

**Result:** The Darcy friction factor, a number with no unit, greater than 0.

**It fails when:** `re` or `ed` is not a finite number, `re` is 0 or less, or `ed` is less than 0 (`ErrorKind.InvalidInput`). It also fails when the formula gives no positive finite number (`ErrorKind.NoValue`).

**Method:** It solves the Colebrook equation with a short, fast series of steps (the method of Clamond).

### Blasius


**In plain words:** Tells you the friction factor for swirling flow in a smooth pipe, with a simple formula. Use it when the wall is very smooth.

**C#:** `FluidFriction.Blasius(double re)` and `FluidFriction.Blasius(float re)`. Both return a number of the same type as the inputs.

**Inputs:**

- `re`: the Reynolds number. No unit. It must be a finite number greater than 0. The formula was made for 3000 to 200000.

**Result:** The Darcy friction factor, a number with no unit, greater than 0. It ignores the roughness.

**It fails when:** `re` is not a finite number or is 0 or less (`ErrorKind.InvalidInput`). It also fails when the formula gives no positive finite number (`ErrorKind.NoValue`).

**Method:** It divides 0.3164 by the fourth root of the Reynolds number.

### PrandtlVonKarmanNikuradse


**In plain words:** Tells you the friction factor for swirling flow in a perfectly smooth pipe, from a well known equation. Use it when you need a smooth-pipe value that is more exact than `blasius`.

**C#:** `FluidFriction.PrandtlVonKarmanNikuradse(double re)` and `FluidFriction.PrandtlVonKarmanNikuradse(float re)`. Both return a number of the same type as the inputs.

**Inputs:**

- `re`: the Reynolds number. No unit. It must be a finite number greater than 0.

**Result:** The Darcy friction factor, a number with no unit, greater than 0. It ignores the roughness.

**It fails when:** `re` is not a finite number or is 0 or less (`ErrorKind.InvalidInput`). It also fails when the formula gives no positive finite number (`ErrorKind.NoValue`).

**Method:** It solves the Prandtl-von Karman-Nikuradse equation with the Lambert W function.

### VonKarman


**In plain words:** Tells you the friction factor for a very rough pipe when the flow is extremely fast. At that point only the roughness matters, and the speed does not.

**C#:** `FluidFriction.VonKarman(double ed)` and `FluidFriction.VonKarman(float ed)`. Both return a number of the same type as the inputs.

**Inputs:**

- `ed`: the relative roughness (roughness divided by diameter). No unit. It must be a finite number of 0 or more. The value 0 gives no result.

**Result:** The Darcy friction factor, a number with no unit, greater than 0.

**It fails when:** `ed` is not a finite number or is less than 0 (`ErrorKind.InvalidInput`). It also fails when the formula gives no positive finite number, for example when `ed` is 0 (`ErrorKind.NoValue`).

**Method:** It uses the von Karman equation, which depends only on the relative roughness.

### Moody


**In plain words:** Tells you the friction factor for swirling flow in a rough pipe, with the formula of Moody (1947). You need it when you want to compare this formula with others, or to repeat a published result.

**C#:** `FluidFriction.Moody(double re, double ed)` and `FluidFriction.Moody(float re, float ed)`. Both return a number of the same type as the inputs.

**Inputs:**

- `re`: the Reynolds number. No unit. It must be a finite number greater than 0. Best range: 4000 to 100 million; roughness 0 to below 0.01.
- `ed`: the relative roughness (roughness divided by diameter). No unit. It must be a finite number of 0 or more.

**Result:** The Darcy friction factor, a number with no unit, greater than 0.

**It fails when:** `re` or `ed` is not a finite number, `re` is 0 or less, or `ed` is less than 0 (`ErrorKind.InvalidInput`). It also fails when the formula gives no positive finite number (`ErrorKind.NoValue`).

**Method:** It uses the formula of Moody (1947), written as one expression.

### Alshul1952


**In plain words:** Tells you the friction factor for swirling flow in a rough pipe, with the formula of Alshul (1952). You need it when you want to compare this formula with others, or to repeat a published result.

**C#:** `FluidFriction.Alshul1952(double re, double ed)` and `FluidFriction.Alshul1952(float re, float ed)`. Both return a number of the same type as the inputs.

**Inputs:**

- `re`: the Reynolds number. No unit. It must be a finite number greater than 0. The author gave no range.
- `ed`: the relative roughness (roughness divided by diameter). No unit. It must be a finite number of 0 or more.

**Result:** The Darcy friction factor, a number with no unit, greater than 0.

**It fails when:** `re` or `ed` is not a finite number, `re` is 0 or less, or `ed` is less than 0 (`ErrorKind.InvalidInput`). It also fails when the formula gives no positive finite number (`ErrorKind.NoValue`).

**Method:** It uses the formula of Alshul (1952), written as one expression.

### Wood1966


**In plain words:** Tells you the friction factor for swirling flow in a rough pipe, with the formula of Wood (1966). You need it when you want to compare this formula with others, or to repeat a published result.

**C#:** `FluidFriction.Wood1966(double re, double ed)` and `FluidFriction.Wood1966(float re, float ed)`. Both return a number of the same type as the inputs.

**Inputs:**

- `re`: the Reynolds number. No unit. It must be a finite number greater than 0. Best range: 4000 to 50 million; roughness 0.00001 to 0.04.
- `ed`: the relative roughness (roughness divided by diameter). No unit. It must be a finite number of 0 or more.

**Result:** The Darcy friction factor, a number with no unit, greater than 0.

**It fails when:** `re` or `ed` is not a finite number, `re` is 0 or less, or `ed` is less than 0 (`ErrorKind.InvalidInput`). It also fails when the formula gives no positive finite number (`ErrorKind.NoValue`).

**Method:** It uses the formula of Wood (1966), written as one expression.

### Churchill1973


**In plain words:** Tells you the friction factor for swirling flow in a rough pipe, with the formula of Churchill (1973). You need it when you want to compare this formula with others, or to repeat a published result.

**C#:** `FluidFriction.Churchill1973(double re, double ed)` and `FluidFriction.Churchill1973(float re, float ed)`. Both return a number of the same type as the inputs.

**Inputs:**

- `re`: the Reynolds number. No unit. It must be a finite number greater than 0. The author gave no range.
- `ed`: the relative roughness (roughness divided by diameter). No unit. It must be a finite number of 0 or more.

**Result:** The Darcy friction factor, a number with no unit, greater than 0.

**It fails when:** `re` or `ed` is not a finite number, `re` is 0 or less, or `ed` is less than 0 (`ErrorKind.InvalidInput`). It also fails when the formula gives no positive finite number (`ErrorKind.NoValue`).

**Method:** It uses the formula of Churchill (1973), written as one expression.

### Eck1973


**In plain words:** Tells you the friction factor for swirling flow in a rough pipe, with the formula of Eck (1973). You need it when you want to compare this formula with others, or to repeat a published result.

**C#:** `FluidFriction.Eck1973(double re, double ed)` and `FluidFriction.Eck1973(float re, float ed)`. Both return a number of the same type as the inputs.

**Inputs:**

- `re`: the Reynolds number. No unit. It must be a finite number greater than 0. The author gave no range.
- `ed`: the relative roughness (roughness divided by diameter). No unit. It must be a finite number of 0 or more.

**Result:** The Darcy friction factor, a number with no unit, greater than 0.

**It fails when:** `re` or `ed` is not a finite number, `re` is 0 or less, or `ed` is less than 0 (`ErrorKind.InvalidInput`). It also fails when the formula gives no positive finite number (`ErrorKind.NoValue`).

**Method:** It uses the formula of Eck (1973), written as one expression.

### Jain1976


**In plain words:** Tells you the friction factor for swirling flow in a rough pipe, with the formula of Jain (1976). You need it when you want to compare this formula with others, or to repeat a published result.

**C#:** `FluidFriction.Jain1976(double re, double ed)` and `FluidFriction.Jain1976(float re, float ed)`. Both return a number of the same type as the inputs.

**Inputs:**

- `re`: the Reynolds number. No unit. It must be a finite number greater than 0. Best range: 5000 to 10 million; roughness 0.00004 to 0.05.
- `ed`: the relative roughness (roughness divided by diameter). No unit. It must be a finite number of 0 or more.

**Result:** The Darcy friction factor, a number with no unit, greater than 0.

**It fails when:** `re` or `ed` is not a finite number, `re` is 0 or less, or `ed` is less than 0 (`ErrorKind.InvalidInput`). It also fails when the formula gives no positive finite number (`ErrorKind.NoValue`).

**Method:** It uses the formula of Jain (1976), written as one expression.

### SwameeJain1976


**In plain words:** Tells you the friction factor for swirling flow in a rough pipe, with the formula of Swamee and Jain (1976). You need it when you want to compare this formula with others, or to repeat a published result.

**C#:** `FluidFriction.SwameeJain1976(double re, double ed)` and `FluidFriction.SwameeJain1976(float re, float ed)`. Both return a number of the same type as the inputs.

**Inputs:**

- `re`: the Reynolds number. No unit. It must be a finite number greater than 0. Best range: 5000 to 100 million; roughness 0.000001 to 0.05.
- `ed`: the relative roughness (roughness divided by diameter). No unit. It must be a finite number of 0 or more.

**Result:** The Darcy friction factor, a number with no unit, greater than 0.

**It fails when:** `re` or `ed` is not a finite number, `re` is 0 or less, or `ed` is less than 0 (`ErrorKind.InvalidInput`). It also fails when the formula gives no positive finite number (`ErrorKind.NoValue`).

**Method:** It uses the formula of Swamee and Jain (1976), written as one expression.

### Churchill1977


**In plain words:** Tells you the friction factor for swirling flow in a rough pipe, with the formula of Churchill (1977). You need it when you want to compare this formula with others, or to repeat a published result.

**C#:** `FluidFriction.Churchill1977(double re, double ed)` and `FluidFriction.Churchill1977(float re, float ed)`. Both return a number of the same type as the inputs.

**Inputs:**

- `re`: the Reynolds number. No unit. It must be a finite number greater than 0. The author gave no range.
- `ed`: the relative roughness (roughness divided by diameter). No unit. It must be a finite number of 0 or more.

**Result:** The Darcy friction factor, a number with no unit, greater than 0.

**It fails when:** `re` or `ed` is not a finite number, `re` is 0 or less, or `ed` is less than 0 (`ErrorKind.InvalidInput`). It also fails when the formula gives no positive finite number (`ErrorKind.NoValue`).

**Method:** It uses the formula of Churchill (1977), written as one expression.

### Chen1979


**In plain words:** Tells you the friction factor for swirling flow in a rough pipe, with the formula of Chen (1979). You need it when you want to compare this formula with others, or to repeat a published result.

**C#:** `FluidFriction.Chen1979(double re, double ed)` and `FluidFriction.Chen1979(float re, float ed)`. Both return a number of the same type as the inputs.

**Inputs:**

- `re`: the Reynolds number. No unit. It must be a finite number greater than 0. Best range: 4000 to 400 million; roughness 0.0000001 to 0.05.
- `ed`: the relative roughness (roughness divided by diameter). No unit. It must be a finite number of 0 or more.

**Result:** The Darcy friction factor, a number with no unit, greater than 0.

**It fails when:** `re` or `ed` is not a finite number, `re` is 0 or less, or `ed` is less than 0 (`ErrorKind.InvalidInput`). It also fails when the formula gives no positive finite number (`ErrorKind.NoValue`).

**Method:** It uses the formula of Chen (1979), written as one expression.

### Round1980


**In plain words:** Tells you the friction factor for swirling flow in a rough pipe, with the formula of Round (1980). You need it when you want to compare this formula with others, or to repeat a published result.

**C#:** `FluidFriction.Round1980(double re, double ed)` and `FluidFriction.Round1980(float re, float ed)`. Both return a number of the same type as the inputs.

**Inputs:**

- `re`: the Reynolds number. No unit. It must be a finite number greater than 0. Best range: 4000 to 400 million; roughness 0 to 0.05.
- `ed`: the relative roughness (roughness divided by diameter). No unit. It must be a finite number of 0 or more.

**Result:** The Darcy friction factor, a number with no unit, greater than 0.

**It fails when:** `re` or `ed` is not a finite number, `re` is 0 or less, or `ed` is less than 0 (`ErrorKind.InvalidInput`). It also fails when the formula gives no positive finite number (`ErrorKind.NoValue`).

**Method:** It uses the formula of Round (1980), written as one expression.

### Shacham1980


**In plain words:** Tells you the friction factor for swirling flow in a rough pipe, with the formula of Shacham (1980). You need it when you want to compare this formula with others, or to repeat a published result.

**C#:** `FluidFriction.Shacham1980(double re, double ed)` and `FluidFriction.Shacham1980(float re, float ed)`. Both return a number of the same type as the inputs.

**Inputs:**

- `re`: the Reynolds number. No unit. It must be a finite number greater than 0. Best range: 4000 to 400 million.
- `ed`: the relative roughness (roughness divided by diameter). No unit. It must be a finite number of 0 or more.

**Result:** The Darcy friction factor, a number with no unit, greater than 0.

**It fails when:** `re` or `ed` is not a finite number, `re` is 0 or less, or `ed` is less than 0 (`ErrorKind.InvalidInput`). It also fails when the formula gives no positive finite number (`ErrorKind.NoValue`).

**Method:** It uses the formula of Shacham (1980), written as one expression.

### Barr1981


**In plain words:** Tells you the friction factor for swirling flow in a rough pipe, with the formula of Barr (1981). You need it when you want to compare this formula with others, or to repeat a published result.

**C#:** `FluidFriction.Barr1981(double re, double ed)` and `FluidFriction.Barr1981(float re, float ed)`. Both return a number of the same type as the inputs.

**Inputs:**

- `re`: the Reynolds number. No unit. It must be a finite number greater than 0. The author gave no range.
- `ed`: the relative roughness (roughness divided by diameter). No unit. It must be a finite number of 0 or more.

**Result:** The Darcy friction factor, a number with no unit, greater than 0.

**It fails when:** `re` or `ed` is not a finite number, `re` is 0 or less, or `ed` is less than 0 (`ErrorKind.InvalidInput`). It also fails when the formula gives no positive finite number (`ErrorKind.NoValue`).

**Method:** It uses the formula of Barr (1981), written as one expression.

### ZigrangSylvester1


**In plain words:** Tells you the friction factor for swirling flow in a rough pipe, with the formula of Zigrang and Sylvester (1982), first formula. You need it when you want to compare this formula with others, or to repeat a published result.

**C#:** `FluidFriction.ZigrangSylvester1(double re, double ed)` and `FluidFriction.ZigrangSylvester1(float re, float ed)`. Both return a number of the same type as the inputs.

**Inputs:**

- `re`: the Reynolds number. No unit. It must be a finite number greater than 0. Best range: 4000 to 100 million; roughness 0.00004 to 0.05.
- `ed`: the relative roughness (roughness divided by diameter). No unit. It must be a finite number of 0 or more.

**Result:** The Darcy friction factor, a number with no unit, greater than 0.

**It fails when:** `re` or `ed` is not a finite number, `re` is 0 or less, or `ed` is less than 0 (`ErrorKind.InvalidInput`). It also fails when the formula gives no positive finite number (`ErrorKind.NoValue`).

**Method:** It uses the formula of Zigrang and Sylvester (1982), first formula, written as one expression.

### ZigrangSylvester2


**In plain words:** Tells you the friction factor for swirling flow in a rough pipe, with the formula of Zigrang and Sylvester (1982), second formula. You need it when you want to compare this formula with others, or to repeat a published result.

**C#:** `FluidFriction.ZigrangSylvester2(double re, double ed)` and `FluidFriction.ZigrangSylvester2(float re, float ed)`. Both return a number of the same type as the inputs.

**Inputs:**

- `re`: the Reynolds number. No unit. It must be a finite number greater than 0. Best range: 4000 to 100 million; roughness 0.00004 to 0.05.
- `ed`: the relative roughness (roughness divided by diameter). No unit. It must be a finite number of 0 or more.

**Result:** The Darcy friction factor, a number with no unit, greater than 0.

**It fails when:** `re` or `ed` is not a finite number, `re` is 0 or less, or `ed` is less than 0 (`ErrorKind.InvalidInput`). It also fails when the formula gives no positive finite number (`ErrorKind.NoValue`).

**Method:** It uses the formula of Zigrang and Sylvester (1982), second formula, written as one expression.

### Haaland


**In plain words:** Tells you the friction factor for swirling flow in a rough pipe, with the formula of Haaland (1983). You need it when you want to compare this formula with others, or to repeat a published result.

**C#:** `FluidFriction.Haaland(double re, double ed)` and `FluidFriction.Haaland(float re, float ed)`. Both return a number of the same type as the inputs.

**Inputs:**

- `re`: the Reynolds number. No unit. It must be a finite number greater than 0. Best range: 4000 to 100 million; roughness 0.000001 to 0.05.
- `ed`: the relative roughness (roughness divided by diameter). No unit. It must be a finite number of 0 or more.

**Result:** The Darcy friction factor, a number with no unit, greater than 0.

**It fails when:** `re` or `ed` is not a finite number, `re` is 0 or less, or `ed` is less than 0 (`ErrorKind.InvalidInput`). It also fails when the formula gives no positive finite number (`ErrorKind.NoValue`).

**Method:** It uses the formula of Haaland (1983), written as one expression.

### Serghides1


**In plain words:** Tells you the friction factor for swirling flow in a rough pipe, with the formula of Serghides (1984), first formula. You need it when you want to compare this formula with others, or to repeat a published result.

**C#:** `FluidFriction.Serghides1(double re, double ed)` and `FluidFriction.Serghides1(float re, float ed)`. Both return a number of the same type as the inputs.

**Inputs:**

- `re`: the Reynolds number. No unit. It must be a finite number greater than 0. The author gave no range.
- `ed`: the relative roughness (roughness divided by diameter). No unit. It must be a finite number of 0 or more.

**Result:** The Darcy friction factor, a number with no unit, greater than 0.

**It fails when:** `re` or `ed` is not a finite number, `re` is 0 or less, or `ed` is less than 0 (`ErrorKind.InvalidInput`). It also fails when the formula gives no positive finite number (`ErrorKind.NoValue`).

**Method:** It uses the formula of Serghides (1984), first formula, written as one expression.

### Serghides2


**In plain words:** Tells you the friction factor for swirling flow in a rough pipe, with the formula of Serghides (1984), second formula. You need it when you want to compare this formula with others, or to repeat a published result.

**C#:** `FluidFriction.Serghides2(double re, double ed)` and `FluidFriction.Serghides2(float re, float ed)`. Both return a number of the same type as the inputs.

**Inputs:**

- `re`: the Reynolds number. No unit. It must be a finite number greater than 0. The author gave no range.
- `ed`: the relative roughness (roughness divided by diameter). No unit. It must be a finite number of 0 or more.

**Result:** The Darcy friction factor, a number with no unit, greater than 0.

**It fails when:** `re` or `ed` is not a finite number, `re` is 0 or less, or `ed` is less than 0 (`ErrorKind.InvalidInput`). It also fails when the formula gives no positive finite number (`ErrorKind.NoValue`).

**Method:** It uses the formula of Serghides (1984), second formula, written as one expression.

### Tsal1989


**In plain words:** Tells you the friction factor for swirling flow in a rough pipe, with the formula of Tsal (1989). You need it when you want to compare this formula with others, or to repeat a published result.

**C#:** `FluidFriction.Tsal1989(double re, double ed)` and `FluidFriction.Tsal1989(float re, float ed)`. Both return a number of the same type as the inputs.

**Inputs:**

- `re`: the Reynolds number. No unit. It must be a finite number greater than 0. Best range: 4000 to 100 million; roughness 0 to 0.05.
- `ed`: the relative roughness (roughness divided by diameter). No unit. It must be a finite number of 0 or more.

**Result:** The Darcy friction factor, a number with no unit, greater than 0.

**It fails when:** `re` or `ed` is not a finite number, `re` is 0 or less, or `ed` is less than 0 (`ErrorKind.InvalidInput`). It also fails when the formula gives no positive finite number (`ErrorKind.NoValue`).

**Method:** It uses the formula of Tsal (1989), written as one expression.

### Manadilli1997


**In plain words:** Tells you the friction factor for swirling flow in a rough pipe, with the formula of Manadilli (1997). You need it when you want to compare this formula with others, or to repeat a published result.

**C#:** `FluidFriction.Manadilli1997(double re, double ed)` and `FluidFriction.Manadilli1997(float re, float ed)`. Both return a number of the same type as the inputs.

**Inputs:**

- `re`: the Reynolds number. No unit. It must be a finite number greater than 0. Best range: 5245 to 100 million; roughness 0 to 0.05.
- `ed`: the relative roughness (roughness divided by diameter). No unit. It must be a finite number of 0 or more.

**Result:** The Darcy friction factor, a number with no unit, greater than 0.

**It fails when:** `re` or `ed` is not a finite number, `re` is 0 or less, or `ed` is less than 0 (`ErrorKind.InvalidInput`). It also fails when the formula gives no positive finite number (`ErrorKind.NoValue`).

**Method:** It uses the formula of Manadilli (1997), written as one expression.

### Romeo2002


**In plain words:** Tells you the friction factor for swirling flow in a rough pipe, with the formula of Romeo (2002). You need it when you want to compare this formula with others, or to repeat a published result.

**C#:** `FluidFriction.Romeo2002(double re, double ed)` and `FluidFriction.Romeo2002(float re, float ed)`. Both return a number of the same type as the inputs.

**Inputs:**

- `re`: the Reynolds number. No unit. It must be a finite number greater than 0. Best range: 3000 to 150 million; roughness 0 to 0.05.
- `ed`: the relative roughness (roughness divided by diameter). No unit. It must be a finite number of 0 or more.

**Result:** The Darcy friction factor, a number with no unit, greater than 0.

**It fails when:** `re` or `ed` is not a finite number, `re` is 0 or less, or `ed` is less than 0 (`ErrorKind.InvalidInput`). It also fails when the formula gives no positive finite number (`ErrorKind.NoValue`).

**Method:** It uses the formula of Romeo (2002), written as one expression.

### SonnadGoudar2006


**In plain words:** Tells you the friction factor for swirling flow in a rough pipe, with the formula of Sonnad and Goudar (2006). You need it when you want to compare this formula with others, or to repeat a published result.

**C#:** `FluidFriction.SonnadGoudar2006(double re, double ed)` and `FluidFriction.SonnadGoudar2006(float re, float ed)`. Both return a number of the same type as the inputs.

**Inputs:**

- `re`: the Reynolds number. No unit. It must be a finite number greater than 0. Best range: 4000 to 100 million; roughness 0.000001 to 0.05.
- `ed`: the relative roughness (roughness divided by diameter). No unit. It must be a finite number of 0 or more.

**Result:** The Darcy friction factor, a number with no unit, greater than 0.

**It fails when:** `re` or `ed` is not a finite number, `re` is 0 or less, or `ed` is less than 0 (`ErrorKind.InvalidInput`). It also fails when the formula gives no positive finite number (`ErrorKind.NoValue`).

**Method:** It uses the formula of Sonnad and Goudar (2006), written as one expression.

### RaoKumar2007


**In plain words:** Tells you the friction factor for swirling flow in a rough pipe, with the formula of Rao and Kumar (2007). You need it when you want to compare this formula with others, or to repeat a published result.

**C#:** `FluidFriction.RaoKumar2007(double re, double ed)` and `FluidFriction.RaoKumar2007(float re, float ed)`. Both return a number of the same type as the inputs.

**Inputs:**

- `re`: the Reynolds number. No unit. It must be a finite number greater than 0. The author gave no range.
- `ed`: the relative roughness (roughness divided by diameter). No unit. It must be a finite number of 0 or more.

**Result:** The Darcy friction factor, a number with no unit, greater than 0.

**It fails when:** `re` or `ed` is not a finite number, `re` is 0 or less, or `ed` is less than 0 (`ErrorKind.InvalidInput`). It also fails when the formula gives no positive finite number (`ErrorKind.NoValue`).

**Method:** It uses the formula of Rao and Kumar (2007), written as one expression.

### Buzzelli2008


**In plain words:** Tells you the friction factor for swirling flow in a rough pipe, with the formula of Buzzelli (2008). You need it when you want to compare this formula with others, or to repeat a published result.

**C#:** `FluidFriction.Buzzelli2008(double re, double ed)` and `FluidFriction.Buzzelli2008(float re, float ed)`. Both return a number of the same type as the inputs.

**Inputs:**

- `re`: the Reynolds number. No unit. It must be a finite number greater than 0. The author gave no range.
- `ed`: the relative roughness (roughness divided by diameter). No unit. It must be a finite number of 0 or more.

**Result:** The Darcy friction factor, a number with no unit, greater than 0.

**It fails when:** `re` or `ed` is not a finite number, `re` is 0 or less, or `ed` is less than 0 (`ErrorKind.InvalidInput`). It also fails when the formula gives no positive finite number (`ErrorKind.NoValue`).

**Method:** It uses the formula of Buzzelli (2008), written as one expression.

### AvciKaragoz2009


**In plain words:** Tells you the friction factor for swirling flow in a rough pipe, with the formula of Avci and Karagoz (2009). You need it when you want to compare this formula with others, or to repeat a published result.

**C#:** `FluidFriction.AvciKaragoz2009(double re, double ed)` and `FluidFriction.AvciKaragoz2009(float re, float ed)`. Both return a number of the same type as the inputs.

**Inputs:**

- `re`: the Reynolds number. No unit. It must be a finite number greater than 0. The author gave no range.
- `ed`: the relative roughness (roughness divided by diameter). No unit. It must be a finite number of 0 or more.

**Result:** The Darcy friction factor, a number with no unit, greater than 0.

**It fails when:** `re` or `ed` is not a finite number, `re` is 0 or less, or `ed` is less than 0 (`ErrorKind.InvalidInput`). It also fails when the formula gives no positive finite number (`ErrorKind.NoValue`).

**Method:** It uses the formula of Avci and Karagoz (2009), written as one expression.

### Papaevangelo2010


**In plain words:** Tells you the friction factor for swirling flow in a rough pipe, with the formula of Papaevangelo (2010). You need it when you want to compare this formula with others, or to repeat a published result.

**C#:** `FluidFriction.Papaevangelo2010(double re, double ed)` and `FluidFriction.Papaevangelo2010(float re, float ed)`. Both return a number of the same type as the inputs.

**Inputs:**

- `re`: the Reynolds number. No unit. It must be a finite number greater than 0. Best range: 10000 to 10 million; roughness 0.00001 to 0.001.
- `ed`: the relative roughness (roughness divided by diameter). No unit. It must be a finite number of 0 or more.

**Result:** The Darcy friction factor, a number with no unit, greater than 0.

**It fails when:** `re` or `ed` is not a finite number, `re` is 0 or less, or `ed` is less than 0 (`ErrorKind.InvalidInput`). It also fails when the formula gives no positive finite number (`ErrorKind.NoValue`).

**Method:** It uses the formula of Papaevangelo (2010), written as one expression.

### Brkic2011_1


**In plain words:** Tells you the friction factor for swirling flow in a rough pipe, with the formula of Brkic (2011), first formula. You need it when you want to compare this formula with others, or to repeat a published result.

**C#:** `FluidFriction.Brkic2011_1(double re, double ed)` and `FluidFriction.Brkic2011_1(float re, float ed)`. Both return a number of the same type as the inputs.

**Inputs:**

- `re`: the Reynolds number. No unit. It must be a finite number greater than 0. The author gave no range.
- `ed`: the relative roughness (roughness divided by diameter). No unit. It must be a finite number of 0 or more.

**Result:** The Darcy friction factor, a number with no unit, greater than 0.

**It fails when:** `re` or `ed` is not a finite number, `re` is 0 or less, or `ed` is less than 0 (`ErrorKind.InvalidInput`). It also fails when the formula gives no positive finite number (`ErrorKind.NoValue`).

**Method:** It uses the formula of Brkic (2011), first formula, written as one expression.

### Brkic2011_2


**In plain words:** Tells you the friction factor for swirling flow in a rough pipe, with the formula of Brkic (2011), second formula. You need it when you want to compare this formula with others, or to repeat a published result.

**C#:** `FluidFriction.Brkic2011_2(double re, double ed)` and `FluidFriction.Brkic2011_2(float re, float ed)`. Both return a number of the same type as the inputs.

**Inputs:**

- `re`: the Reynolds number. No unit. It must be a finite number greater than 0. The author gave no range.
- `ed`: the relative roughness (roughness divided by diameter). No unit. It must be a finite number of 0 or more.

**Result:** The Darcy friction factor, a number with no unit, greater than 0.

**It fails when:** `re` or `ed` is not a finite number, `re` is 0 or less, or `ed` is less than 0 (`ErrorKind.InvalidInput`). It also fails when the formula gives no positive finite number (`ErrorKind.NoValue`).

**Method:** It uses the formula of Brkic (2011), second formula, written as one expression.

### Fang2011


**In plain words:** Tells you the friction factor for swirling flow in a rough pipe, with the formula of Fang (2011). You need it when you want to compare this formula with others, or to repeat a published result.

**C#:** `FluidFriction.Fang2011(double re, double ed)` and `FluidFriction.Fang2011(float re, float ed)`. Both return a number of the same type as the inputs.

**Inputs:**

- `re`: the Reynolds number. No unit. It must be a finite number greater than 0. Best range: 3000 to 100 million; roughness 0 to 0.05.
- `ed`: the relative roughness (roughness divided by diameter). No unit. It must be a finite number of 0 or more.

**Result:** The Darcy friction factor, a number with no unit, greater than 0.

**It fails when:** `re` or `ed` is not a finite number, `re` is 0 or less, or `ed` is less than 0 (`ErrorKind.InvalidInput`). It also fails when the formula gives no positive finite number (`ErrorKind.NoValue`).

**Method:** It uses the formula of Fang (2011), written as one expression.

### FrictionFactor


**In plain words:** Tells you the friction factor when you do not care which formula is used. It uses the smooth-flow formula for slow flow and the Clamond solution for fast flow.

**C#:** `FluidFriction.FrictionFactor(double re, double ed)` and `FluidFriction.FrictionFactor(float re, float ed)`. Both return a number of the same type as the inputs.

**Inputs:**

- `re`: the Reynolds number. No unit. It must be a finite number greater than 0.
- `ed`: the relative roughness (roughness divided by diameter). No unit. It must be a finite number of 0 or more.

**Result:** The Darcy friction factor, a number with no unit, greater than 0.

**It fails when:** `re` or `ed` is not a finite number, `re` is 0 or less, or `ed` is less than 0 (`ErrorKind.InvalidInput`). It also fails when the formula gives no positive finite number (`ErrorKind.NoValue`).

**Method:** It calls `friction_factor_with` with the method `Clamond`.

### FrictionFactorWith


**In plain words:** Tells you the friction factor with the method that you pick. Use it when you want to compare methods or to repeat the work of a book.

**C#:** `FluidFriction.FrictionFactorWith(Method method, double re, double ed)` and `FluidFriction.FrictionFactorWith(Method method, float re, float ed)`. Both return a number of the same type as the inputs.

**Inputs:**

- `method`: one value of `Method`, for example `Method::Moody`.
- `re`: the Reynolds number. No unit. It must be a finite number greater than 0.
- `ed`: the relative roughness (roughness divided by diameter). No unit. It must be a finite number of 0 or more. The function checks both inputs, even when the method does not use `ed`.

**Result:** The Darcy friction factor, a number with no unit, greater than 0. Below the Reynolds number 2040 every method gives the laminar value.

**It fails when:** `re` or `ed` is not a finite number, `re` is 0 or less, or `ed` is less than 0 (`ErrorKind.InvalidInput`). It also fails when the formula gives no positive finite number (`ErrorKind.NoValue`).

**Method:** It checks the inputs, uses the laminar formula below 2040, and calls the chosen function above it.

### DarcyWeisbach


**In plain words:** Tells you how much pressure the fluid loses along a pipe, when you already know the friction factor and the speed.

**C#:** `FluidFriction.DarcyWeisbach(double fd, double l, double d, double rho, double v)` and `FluidFriction.DarcyWeisbach(float fd, float l, float d, float rho, float v)`. Both return a number of the same type as the inputs.

**Inputs:**

- `fd`: the Darcy friction factor. No unit. It must be finite and greater than 0.
- `l`: the pipe length in m. It must be finite and greater than 0.
- `d`: the inside diameter in m. It must be finite and greater than 0.
- `rho`: the fluid density in kg/m3. It must be finite and greater than 0.
- `v`: the mean speed in m/s. It must be finite and 0 or more.

**Result:** The pressure drop in Pa, greater than 0.

**It fails when:** `fd`, `l`, `d` or `rho` is not finite or is 0 or less, or `v` is not finite or is less than 0 (`ErrorKind.InvalidInput`). It also fails when the result is not positive and finite, for example when `v` is 0 (`ErrorKind.NoValue`).

**Method:** It multiplies the friction factor, the length divided by the diameter, and half of the density times the speed squared.

### OnePhaseDp


**In plain words:** Tells you how much pressure a single liquid or gas loses along a round pipe, when you know how much flows and what the fluid is.

**C#:** `FluidFriction.OnePhaseDp(double m, double rho, double mu, double d, double roughness, double l)` and `FluidFriction.OnePhaseDp(float m, float rho, float mu, float d, float roughness, float l)`. Both return a number of the same type as the inputs.

**Inputs:**

- `m`: the mass flow in kg/s. It must be finite and greater than 0.
- `rho`: the fluid density in kg/m3. It must be finite and greater than 0.
- `mu`: the dynamic viscosity in Pa s. It must be finite and greater than 0.
- `d`: the inside diameter in m. It must be finite and greater than 0.
- `roughness`: the wall roughness in m (not divided by the diameter). It must be finite and 0 or more. Use 0 for a smooth pipe.
- `l`: the pipe length in m. It must be finite and greater than 0.

**Result:** The pressure drop in Pa, greater than 0.

**It fails when:** An input is outside its range (`ErrorKind.InvalidInput`). It also fails when a value that the function works out, such as the speed, is not finite, or when the result is not positive and finite (`ErrorKind.NoValue`).

**Method:** It works out the speed and the Reynolds number, finds the friction factor with `FrictionFactor`, and then uses `DarcyWeisbach`.

### RectangularLaminarProduct

**In plain words:** Gives the Darcy friction factor times Reynolds number for smooth layers of flow in a rectangular duct.

**C#:** `FluidFriction.RectangularLaminarProduct(double aspectRatio)` and `FluidFriction.RectangularLaminarProduct(float aspectRatio)`. Both return a number of the same type as the inputs.

**Inputs:**

- `aspectRatio`: the smaller side divided by the larger side, from 0 to 1.

**Result:** The friction factor times Reynolds number, no unit.

**Errors:** A bad input throws `FluidFrictionException` with kind `INVALID_INPUT`.

**Example:** `FluidFriction.RectangularLaminarProduct(0.5)` returns `62.192224586431784`.

### AnnularLaminarProduct

**In plain words:** Gives the Darcy friction factor times Reynolds number for smooth layers of flow between concentric round walls.

**C#:** `FluidFriction.AnnularLaminarProduct(double radiusRatio)` and `FluidFriction.AnnularLaminarProduct(float radiusRatio)`. Both return a number of the same type as the inputs.

**Inputs:**

- `radiusRatio`: the inner radius divided by the outer radius, from 0 up to but excluding 1.

**Result:** The friction factor times Reynolds number, no unit.

**Errors:** A bad input throws `FluidFrictionException` with kind `INVALID_INPUT`.

**Example:** `FluidFriction.AnnularLaminarProduct(0.5)` returns `95.25016063645108`.

### RectangularHydraulicDiameter

**In plain words:** Turns the width and height of a rectangular duct into its hydraulic diameter.

**C#:** `FluidFriction.RectangularHydraulicDiameter(double width, double height)` and `FluidFriction.RectangularHydraulicDiameter(float width, float height)`. Both return a number of the same type as the inputs.

**Inputs:**

- `width`: the width in m.
- `height`: the height in m.

**Result:** The hydraulic diameter in m.

**Errors:** A bad input throws `FluidFrictionException` with kind `INVALID_INPUT`.

**Example:** `FluidFriction.RectangularHydraulicDiameter(2.0, 1.0)` returns `1.3333333333333333`.

### AnnularHydraulicDiameter

**In plain words:** Gives the hydraulic diameter of the space between concentric round walls.

**C#:** `FluidFriction.AnnularHydraulicDiameter(double innerRadius, double outerRadius)` and `FluidFriction.AnnularHydraulicDiameter(float innerRadius, float outerRadius)`. Both return a number of the same type as the inputs.

**Inputs:**

- `innerRadius`: the inner radius in m.
- `outerRadius`: the outer radius in m.

**Result:** The hydraulic diameter in m.

**Errors:** A bad input throws `FluidFrictionException` with kind `INVALID_INPUT`.

**Example:** `FluidFriction.AnnularHydraulicDiameter(1.0, 2.0)` returns `2.0`.

## Numbers with an uncertainty

Plain calls do not change. This section is for a reader who has a standard deviation for each input and wants one for the result.

Each method has a second form with the same name. The plain form takes `double` or `float`. The uncertain form takes one `Measured(value, stdDev)` for each real input, in the order of the plain method, and returns an `UncertainResult`. `Measured.Exact(x)` is an input with no uncertainty.

```csharp
using RiceMath.FluidFriction;

double plain = FluidFriction.Colebrook(1e5, 1e-4);
UncertainResult measured = FluidFriction.Colebrook(new Measured(1e5, 1e3), new Measured(1e-4, 1e-5));
Console.WriteLine("plain: " + plain.ToString("R", System.Globalization.CultureInfo.InvariantCulture));
Console.WriteLine("uncertain: " + measured);
```

Output:

```text
plain: 0.018513866077471644
uncertain: 0.018513866077471644 +/- 6.13793877096469E-05
```

- `Value` has the same bits as the plain result. `StdDev` has the unit of the input. `Gradient` holds the partial derivatives, one for each input.
- **Warning:** when an input, plus or minus 2 standard deviations, leaves its range, the result is complete and `Warnings` holds `near_limit: <input>`. `ToString` shows it, for example `... (warning: near_limit: ed)`.
- **Unavailable output:** when an output is not available, reading `Value`, `StdDev` or `Gradient` throws `FluidFrictionException` with kind `Unavailable` and the reason. `IsAvailable` tests it first.
- **Errors:** a negative, infinite or NaN standard deviation throws `FluidFrictionException` with kind `BadStdDev`. A bad correlation matrix gives `BadCorrelation`.
- **Correlated inputs:** `Propagation.ColebrookPropagate(x, stdDev, correlation)` takes spans and an N by N row-major correlation matrix (empty: independent inputs). Each method has a `Propagate` form there.

The uncertain forms exist for the methods that the C library gives a `_propagate` function, not for `AnnularLaminarProduct` and `RectangularLaminarProduct`. They use `double` only.

## Errors

When the C library rejects an input or has no value, the method throws `FluidFrictionException`. It has these fields:

- `Kind`: an `ErrorKind`: `InvalidInput`, `NoValue`, `NullPointer`, `Panic`, `UnknownError`, `UnknownMethod` or `Unknown`.
- `InputIndex`: the zero-based position of the invalid input, or -1 when the library names none. In the example, `Colebrook(-1.0, 0.0)` fails at input 0 because `re` is not greater than 0.
- `KindName`: the text name that the C library gives to the kind, for example `invalid_input`.

A status code of the C library never reaches your code. The process does not stop. Catch the exception and go on.

If the C library is not found, the first call throws a `DllNotFoundException` that names the variable `RICEMATH_FLUID_FRICTION_LIB` and the file name to look for.

## Threads and memory

The methods keep no memory after the call and can run from more than one thread at the same time, because the C functions have no shared state.

## Release notes

Version 0.1.2 is the first C# release. Read the [change log](https://github.com/ricemath/ricemath-fluid-friction/blob/main/CHANGELOG.md) for the changes.

## Documentation

- https://github.com/ricemath/ricemath-fluid-friction/tree/main/csharp

Ask a question or report a fault on the [issues page](https://github.com/ricemath/ricemath-fluid-friction/issues).

Not in this language: alshul_1952_propagate, alshul_1952_u, avci_karagoz_2009_propagate, avci_karagoz_2009_u, barr_1981_propagate, barr_1981_u, blasius_propagate, blasius_u, brkic_2011_1_propagate, brkic_2011_1_u, brkic_2011_2_propagate, brkic_2011_2_u, buzzelli_2008_propagate, buzzelli_2008_u, chen_1979_propagate, chen_1979_u, churchill_1973_propagate, churchill_1973_u, churchill_1977_propagate, churchill_1977_u, clamond_propagate, clamond_u, colebrook_propagate, colebrook_u, darcy_weisbach_propagate, darcy_weisbach_u, eck_1973_propagate, eck_1973_u, fang_2011_propagate, fang_2011_u, friction_factor_propagate, friction_factor_u, friction_factor_with_propagate, friction_factor_with_u, haaland_propagate, haaland_u, jain_1976_propagate, jain_1976_u, laminar_propagate, laminar_u, manadilli_1997_propagate, manadilli_1997_u, moody_propagate, moody_u, one_phase_dp_propagate, one_phase_dp_u, papaevangelo_2010_propagate, papaevangelo_2010_u, prandtl_von_karman_nikuradse_propagate, prandtl_von_karman_nikuradse_u, rao_kumar_2007_propagate, rao_kumar_2007_u, romeo_2002_propagate, romeo_2002_u, round_1980_propagate, round_1980_u, serghides_1_propagate, serghides_1_u, serghides_2_propagate, serghides_2_u, shacham_1980_propagate, shacham_1980_u, sonnad_goudar_2006_propagate, sonnad_goudar_2006_u, swamee_jain_1976_propagate, swamee_jain_1976_u, tsal_1989_propagate, tsal_1989_u, von_karman_propagate, von_karman_u, wood_1966_propagate, wood_1966_u, zigrang_sylvester_1_propagate, zigrang_sylvester_1_u, zigrang_sylvester_2_propagate, zigrang_sylvester_2_u

---
**[justanyone.com](https://justanyone.com)** is the home page of Kevin J. Rice, who makes this library.

Copyright (c) 2026 Kevin J. Rice. Licensed under the [MIT licence](https://github.com/ricemath/ricemath-fluid-friction/blob/main/LICENSE-MIT) or the [Apache Licence 2.0](https://github.com/ricemath/ricemath-fluid-friction/blob/main/LICENSE-APACHE), at your option.

<!-- user-page -->
