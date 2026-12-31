# fluidfriction for Visual Basic

**Languages:** [Rust](https://github.com/ricemath/ricemath-fluid-friction/blob/main/README.md) | [Go](https://github.com/ricemath/ricemath-fluid-friction/blob/main/go/README.md) | [Python](https://github.com/ricemath/ricemath-fluid-friction/blob/main/python/README.md) | [JavaScript and TypeScript](https://github.com/ricemath/ricemath-fluid-friction/blob/main/wasm/js/README.md) | [C](https://github.com/ricemath/ricemath-fluid-friction/blob/main/docs/c-api.md) | [R](https://github.com/ricemath/ricemath-fluid-friction/blob/main/r/README.md) | [Perl](https://github.com/ricemath/ricemath-fluid-friction/blob/main/docs/perl.md) | [Java](https://github.com/ricemath/ricemath-fluid-friction/blob/main/java/README.md) | [Ada](https://github.com/ricemath/ricemath-fluid-friction/blob/main/docs/ada.md) | [Kotlin](https://github.com/ricemath/ricemath-fluid-friction/blob/main/kotlin/README.md) | [Fortran](https://github.com/ricemath/ricemath-fluid-friction/blob/main/fortran/README.md) | [MATLAB and Octave](https://github.com/ricemath/ricemath-fluid-friction/blob/main/docs/matlab.md) | [C# and .NET](https://github.com/ricemath/ricemath-fluid-friction/blob/main/csharp/README.md) | [Excel](https://github.com/ricemath/ricemath-fluid-friction/blob/main/docs/excel.md) | [PHP](https://github.com/ricemath/ricemath-fluid-friction/blob/main/php/README.md) | [Swift](https://github.com/ricemath/ricemath-fluid-friction/blob/main/swift/README.md) | [Visual Basic](https://github.com/ricemath/ricemath-fluid-friction/blob/main/vb/README.md) | [COBOL](https://github.com/ricemath/ricemath-fluid-friction/blob/main/cobol/README.md)

Water, oil and air rub against the wall of a pipe when they flow. This rubbing wastes some of the push that moves the fluid. This library tells you how strong the rubbing is. It gives you one number, the *friction factor*. It can also turn that number into a *pressure drop*, which is the pressure that the fluid loses along the pipe. For example, you can ask: "Water flows at 10 kg every second in a smooth pipe that is 0.1 m wide and 1 m long. How much pressure does it lose?" The answer is about 63.4 Pa.

This page is for Visual Basic (VB.NET) on .NET 10 or newer. A Visual Basic program calls the assembly `RiceMath.FluidFriction` of the page [C# and .NET](../csharp/README.md). There is no second wrapper: the assembly is the same, and this page shows the Visual Basic form of each call. VBA in Office (Excel macros) is not covered. For Excel, read the page [Excel](../docs/excel.md).

## Install

Install the package with `dotnet add package RiceMath.FluidFriction`. If the registry does not have this version, build it from the source in a copy of this repository:

1. Run `cargo build --release -p ricemath-fluid-friction-capi` to build the C library in `target/release/`.
2. Add a project reference to the assembly in your `.vbproj` file (use the path of the copy):

```xml
<ItemGroup>
  <ProjectReference Include="csharp/src/RiceMath.FluidFriction.csproj" />
</ItemGroup>
```

3. Set `RICEMATH_FLUID_FRICTION_LIB` to the full path of the C library file from step 1 (on Linux, `target/release/libricemath_fluid_friction_capi.so`).
4. Put `Option Strict On` and `Option Explicit On` in your project. The examples use them.

## Example

This program asks for a pressure drop, for one friction factor, and for a friction factor with a standard deviation. Then it makes an error on purpose.

```vb
Imports System.Globalization
Imports RiceMath.FluidFriction

Module Example
    Sub Main()
        Dim dp As Double = FluidFriction.OnePhaseDp(10.0, 1000.0, 0.00001, 0.1, 0.0, 1.0)
        Console.WriteLine("pressure drop: " & dp.ToString("F4", CultureInfo.InvariantCulture) & " Pa")
        Dim f As Double = FluidFriction.Colebrook(100000.0, 0.0001)
        Console.WriteLine("colebrook: " & f.ToString("F10", CultureInfo.InvariantCulture))
        Dim r As UncertainResult = FluidFriction.Colebrook(New Measured(100000.0, 1000.0), New Measured(0.0001, 0.00001))
        Console.WriteLine("with a standard deviation: " & r.Value.ToString("F6", CultureInfo.InvariantCulture) & " +/- " & r.StdDev.ToString("F6", CultureInfo.InvariantCulture))
        Console.WriteLine("warnings: " & r.Warnings.Count)
        Try
            FluidFriction.Colebrook(-1.0, 0.0)
        Catch e As FluidFrictionException
            Console.WriteLine(e.Kind.ToString() & " at input " & e.InputIndex & " (" & e.KindName & ")")
        End Try
    End Sub
End Module
```

Output:

```text
pressure drop: 63.4345 Pa
colebrook: 0.0185138661
with a standard deviation: 0.018514 +/- 0.000061
warnings: 0
InvalidInput at input 0 (invalid_input)
```

## Errors

When the C library rejects an input or has no value, the call throws `FluidFrictionException`. Catch it with `Try` and `Catch e As FluidFrictionException`. It has these fields:

- `Kind`: an `ErrorKind`, for example `InvalidInput`, `NoValue` or `UnknownMethod`.
- `InputIndex`: the zero-based position of the input that is wrong, or -1 when the library names none. In the example, `Colebrook(-1.0, 0.0)` fails at input 0 because `re` is not greater than 0.
- `KindName`: the text name of the kind, for example `invalid_input`.

The program does not stop. Catch the exception and go on.

## Numbers with a standard deviation

Each method has a second form with the same name. It takes one `Measured(value, stdDev)` for each real input, in the order of the plain method, and returns an `UncertainResult`. `Measured.Exact(x)` is an input with no uncertainty.

- `Value` has the same bits as the plain result. `StdDev` has the unit of the result. `Gradient` holds the partial derivatives, one for each input.
- `Warnings` holds a note when an input, plus or minus 2 standard deviations, leaves its range. The result is complete. A note looks like `near_limit: ed`. In the example, `Warnings.Count` is 0.
- When an output is not available, `IsAvailable` is `False`. Reading `Value`, `StdDev` or `Gradient` then throws `FluidFrictionException` with kind `Unavailable`.
- A negative, infinite or NaN standard deviation throws `FluidFrictionException` with kind `BadStdDev`.
- For correlated inputs, call `Propagation.ColebrookPropagate(x, stdDev, correlation)` with arrays. Each method has a `Propagate` form there.

## Functions

Each method has a `Double` form and a `Single` form. They are shared methods of `FluidFriction`. The table has one line for each function. The sections after it tell what each function does. The page [C# and .NET](../csharp/README.md) has the inputs, the results and the failure cases.

| Function | Visual Basic call | What it does |
| --- | --- | --- |
| `MethodName` | `FluidFriction.MethodName(method As Method)` and `FluidFriction.MethodCount()` and `FluidFriction.Version()` and `FluidFriction.LaminarTransitionPipe()` | Tells you the short text name of a method, for example for a menu or a report. |
| `Version` | `FluidFriction.Version()` | Tells you the version text of the C library inside the package. |
| `MethodCount` | `FluidFriction.MethodCount()` | Tells you how many methods the library has. |
| `LaminarTransitionPipe` | `FluidFriction.LaminarTransitionPipe()` | Tells you the Reynolds number below which flow in a round pipe counts as laminar. |
| `Laminar` | `FluidFriction.Laminar(re As Double)` and `FluidFriction.Laminar(re As Single)` | Tells you the friction factor for slow, smooth flow. |
| `Colebrook` | `FluidFriction.Colebrook(re As Double, ed As Double)` and `FluidFriction.Colebrook(re As Single, ed As Single)` | Tells you the friction factor for swirling flow in a pipe with a rough wall, from the standard Colebrook equation. |
| `Clamond` | `FluidFriction.Clamond(re As Double, ed As Double)` and `FluidFriction.Clamond(re As Single, ed As Single)` | Tells you the friction factor for swirling flow. |
| `Blasius` | `FluidFriction.Blasius(re As Double)` and `FluidFriction.Blasius(re As Single)` | Tells you the friction factor for swirling flow in a smooth pipe, with a simple formula. |
| `PrandtlVonKarmanNikuradse` | `FluidFriction.PrandtlVonKarmanNikuradse(re As Double)` and `FluidFriction.PrandtlVonKarmanNikuradse(re As Single)` | Tells you the friction factor for swirling flow in a perfectly smooth pipe, from a well known equation. |
| `VonKarman` | `FluidFriction.VonKarman(ed As Double)` and `FluidFriction.VonKarman(ed As Single)` | Tells you the friction factor for a very rough pipe when the flow is extremely fast. |
| `Moody` | `FluidFriction.Moody(re As Double, ed As Double)` and `FluidFriction.Moody(re As Single, ed As Single)` | Tells you the friction factor for swirling flow in a rough pipe, with the formula of Moody (1947). |
| `Alshul1952` | `FluidFriction.Alshul1952(re As Double, ed As Double)` and `FluidFriction.Alshul1952(re As Single, ed As Single)` | Tells you the friction factor for swirling flow in a rough pipe, with the formula of Alshul (1952). |
| `Wood1966` | `FluidFriction.Wood1966(re As Double, ed As Double)` and `FluidFriction.Wood1966(re As Single, ed As Single)` | Tells you the friction factor for swirling flow in a rough pipe, with the formula of Wood (1966). |
| `Churchill1973` | `FluidFriction.Churchill1973(re As Double, ed As Double)` and `FluidFriction.Churchill1973(re As Single, ed As Single)` | Tells you the friction factor for swirling flow in a rough pipe, with the formula of Churchill (1973). |
| `Eck1973` | `FluidFriction.Eck1973(re As Double, ed As Double)` and `FluidFriction.Eck1973(re As Single, ed As Single)` | Tells you the friction factor for swirling flow in a rough pipe, with the formula of Eck (1973). |
| `Jain1976` | `FluidFriction.Jain1976(re As Double, ed As Double)` and `FluidFriction.Jain1976(re As Single, ed As Single)` | Tells you the friction factor for swirling flow in a rough pipe, with the formula of Jain (1976). |
| `SwameeJain1976` | `FluidFriction.SwameeJain1976(re As Double, ed As Double)` and `FluidFriction.SwameeJain1976(re As Single, ed As Single)` | Tells you the friction factor for swirling flow in a rough pipe, with the formula of Swamee and Jain (1976). |
| `Churchill1977` | `FluidFriction.Churchill1977(re As Double, ed As Double)` and `FluidFriction.Churchill1977(re As Single, ed As Single)` | Tells you the friction factor for swirling flow in a rough pipe, with the formula of Churchill (1977). |
| `Chen1979` | `FluidFriction.Chen1979(re As Double, ed As Double)` and `FluidFriction.Chen1979(re As Single, ed As Single)` | Tells you the friction factor for swirling flow in a rough pipe, with the formula of Chen (1979). |
| `Round1980` | `FluidFriction.Round1980(re As Double, ed As Double)` and `FluidFriction.Round1980(re As Single, ed As Single)` | Tells you the friction factor for swirling flow in a rough pipe, with the formula of Round (1980). |
| `Shacham1980` | `FluidFriction.Shacham1980(re As Double, ed As Double)` and `FluidFriction.Shacham1980(re As Single, ed As Single)` | Tells you the friction factor for swirling flow in a rough pipe, with the formula of Shacham (1980). |
| `Barr1981` | `FluidFriction.Barr1981(re As Double, ed As Double)` and `FluidFriction.Barr1981(re As Single, ed As Single)` | Tells you the friction factor for swirling flow in a rough pipe, with the formula of Barr (1981). |
| `ZigrangSylvester1` | `FluidFriction.ZigrangSylvester1(re As Double, ed As Double)` and `FluidFriction.ZigrangSylvester1(re As Single, ed As Single)` | Tells you the friction factor for swirling flow in a rough pipe, with the formula of Zigrang and Sylvester (1982), first formula. |
| `ZigrangSylvester2` | `FluidFriction.ZigrangSylvester2(re As Double, ed As Double)` and `FluidFriction.ZigrangSylvester2(re As Single, ed As Single)` | Tells you the friction factor for swirling flow in a rough pipe, with the formula of Zigrang and Sylvester (1982), second formula. |
| `Haaland` | `FluidFriction.Haaland(re As Double, ed As Double)` and `FluidFriction.Haaland(re As Single, ed As Single)` | Tells you the friction factor for swirling flow in a rough pipe, with the formula of Haaland (1983). |
| `Serghides1` | `FluidFriction.Serghides1(re As Double, ed As Double)` and `FluidFriction.Serghides1(re As Single, ed As Single)` | Tells you the friction factor for swirling flow in a rough pipe, with the formula of Serghides (1984), first formula. |
| `Serghides2` | `FluidFriction.Serghides2(re As Double, ed As Double)` and `FluidFriction.Serghides2(re As Single, ed As Single)` | Tells you the friction factor for swirling flow in a rough pipe, with the formula of Serghides (1984), second formula. |
| `Tsal1989` | `FluidFriction.Tsal1989(re As Double, ed As Double)` and `FluidFriction.Tsal1989(re As Single, ed As Single)` | Tells you the friction factor for swirling flow in a rough pipe, with the formula of Tsal (1989). |
| `Manadilli1997` | `FluidFriction.Manadilli1997(re As Double, ed As Double)` and `FluidFriction.Manadilli1997(re As Single, ed As Single)` | Tells you the friction factor for swirling flow in a rough pipe, with the formula of Manadilli (1997). |
| `Romeo2002` | `FluidFriction.Romeo2002(re As Double, ed As Double)` and `FluidFriction.Romeo2002(re As Single, ed As Single)` | Tells you the friction factor for swirling flow in a rough pipe, with the formula of Romeo (2002). |
| `SonnadGoudar2006` | `FluidFriction.SonnadGoudar2006(re As Double, ed As Double)` and `FluidFriction.SonnadGoudar2006(re As Single, ed As Single)` | Tells you the friction factor for swirling flow in a rough pipe, with the formula of Sonnad and Goudar (2006). |
| `RaoKumar2007` | `FluidFriction.RaoKumar2007(re As Double, ed As Double)` and `FluidFriction.RaoKumar2007(re As Single, ed As Single)` | Tells you the friction factor for swirling flow in a rough pipe, with the formula of Rao and Kumar (2007). |
| `Buzzelli2008` | `FluidFriction.Buzzelli2008(re As Double, ed As Double)` and `FluidFriction.Buzzelli2008(re As Single, ed As Single)` | Tells you the friction factor for swirling flow in a rough pipe, with the formula of Buzzelli (2008). |
| `AvciKaragoz2009` | `FluidFriction.AvciKaragoz2009(re As Double, ed As Double)` and `FluidFriction.AvciKaragoz2009(re As Single, ed As Single)` | Tells you the friction factor for swirling flow in a rough pipe, with the formula of Avci and Karagoz (2009). |
| `Papaevangelo2010` | `FluidFriction.Papaevangelo2010(re As Double, ed As Double)` and `FluidFriction.Papaevangelo2010(re As Single, ed As Single)` | Tells you the friction factor for swirling flow in a rough pipe, with the formula of Papaevangelo (2010). |
| `Brkic2011_1` | `FluidFriction.Brkic2011_1(re As Double, ed As Double)` and `FluidFriction.Brkic2011_1(re As Single, ed As Single)` | Tells you the friction factor for swirling flow in a rough pipe, with the formula of Brkic (2011), first formula. |
| `Brkic2011_2` | `FluidFriction.Brkic2011_2(re As Double, ed As Double)` and `FluidFriction.Brkic2011_2(re As Single, ed As Single)` | Tells you the friction factor for swirling flow in a rough pipe, with the formula of Brkic (2011), second formula. |
| `Fang2011` | `FluidFriction.Fang2011(re As Double, ed As Double)` and `FluidFriction.Fang2011(re As Single, ed As Single)` | Tells you the friction factor for swirling flow in a rough pipe, with the formula of Fang (2011). |
| `FrictionFactor` | `FluidFriction.FrictionFactor(re As Double, ed As Double)` and `FluidFriction.FrictionFactor(re As Single, ed As Single)` | Tells you the friction factor when you do not care which formula is used. |
| `FrictionFactorWith` | `FluidFriction.FrictionFactorWith(method As Method, re As Double, ed As Double)` and `FluidFriction.FrictionFactorWith(method As Method, re As Single, ed As Single)` | Tells you the friction factor with the method that you pick. |
| `DarcyWeisbach` | `FluidFriction.DarcyWeisbach(fd As Double, l As Double, d As Double, rho As Double, v As Double)` and `FluidFriction.DarcyWeisbach(fd As Single, l As Single, d As Single, rho As Single, v As Single)` | Tells you how much pressure the fluid loses along a pipe, when you already know the friction factor and the speed. |
| `OnePhaseDp` | `FluidFriction.OnePhaseDp(m As Double, rho As Double, mu As Double, d As Double, roughness As Double, l As Double)` and `FluidFriction.OnePhaseDp(m As Single, rho As Single, mu As Single, d As Single, roughness As Single, l As Single)` | Tells you how much pressure a single liquid or gas loses along a round pipe, when you know how much flows and what the fluid is. |
| `RectangularLaminarProduct` | `FluidFriction.RectangularLaminarProduct(aspectRatio As Double)` and `FluidFriction.RectangularLaminarProduct(aspectRatio As Single)` | Gives the Darcy friction factor times Reynolds number for smooth layers of flow in a rectangular duct. |
| `AnnularLaminarProduct` | `FluidFriction.AnnularLaminarProduct(radiusRatio As Double)` and `FluidFriction.AnnularLaminarProduct(radiusRatio As Single)` | Gives the Darcy friction factor times Reynolds number for smooth layers of flow between concentric round walls. |
| `RectangularHydraulicDiameter` | `FluidFriction.RectangularHydraulicDiameter(width As Double, height As Double)` and `FluidFriction.RectangularHydraulicDiameter(width As Single, height As Single)` | Turns the width and height of a rectangular duct into its hydraulic diameter. |
| `AnnularHydraulicDiameter` | `FluidFriction.AnnularHydraulicDiameter(innerRadius As Double, outerRadius As Double)` and `FluidFriction.AnnularHydraulicDiameter(innerRadius As Single, outerRadius As Single)` | Gives the hydraulic diameter of the space between concentric round walls. |

### MethodName

**In plain words:** Tells you the short text name of a method, for example for a menu or a report.

**Visual Basic:** `FluidFriction.MethodName(method As Method)` and `FluidFriction.MethodCount()` and `FluidFriction.Version()` and `FluidFriction.LaminarTransitionPipe()`. `Method` is an enum of the 34 methods. `FluidFriction.MethodCount()` returns 34.

### Version

**In plain words:** Tells you the version text of the C library inside the package.

**Visual Basic:** `FluidFriction.Version()`.

### MethodCount

**In plain words:** Tells you how many methods the library has.

**Visual Basic:** `FluidFriction.MethodCount()`.

### LaminarTransitionPipe

**In plain words:** Tells you the Reynolds number below which flow in a round pipe counts as laminar.

**Visual Basic:** `FluidFriction.LaminarTransitionPipe()`.

### Laminar

**In plain words:** Tells you the friction factor for slow, smooth flow. You need it when the Reynolds number is below about 2040.

**Visual Basic:** `FluidFriction.Laminar(re As Double)` and `FluidFriction.Laminar(re As Single)`.

### Colebrook

**In plain words:** Tells you the friction factor for swirling flow in a pipe with a rough wall, from the standard Colebrook equation. Use it when you want the exact answer and not an estimate.

**Visual Basic:** `FluidFriction.Colebrook(re As Double, ed As Double)` and `FluidFriction.Colebrook(re As Single, ed As Single)`.

### Clamond

**In plain words:** Tells you the friction factor for swirling flow. It is almost as exact as `colebrook` and it is faster. It is the best choice for most work.

**Visual Basic:** `FluidFriction.Clamond(re As Double, ed As Double)` and `FluidFriction.Clamond(re As Single, ed As Single)`.

### Blasius

**In plain words:** Tells you the friction factor for swirling flow in a smooth pipe, with a simple formula. Use it when the wall is very smooth.

**Visual Basic:** `FluidFriction.Blasius(re As Double)` and `FluidFriction.Blasius(re As Single)`.

### PrandtlVonKarmanNikuradse

**In plain words:** Tells you the friction factor for swirling flow in a perfectly smooth pipe, from a well known equation. Use it when you need a smooth-pipe value that is more exact than `blasius`.

**Visual Basic:** `FluidFriction.PrandtlVonKarmanNikuradse(re As Double)` and `FluidFriction.PrandtlVonKarmanNikuradse(re As Single)`.

### VonKarman

**In plain words:** Tells you the friction factor for a very rough pipe when the flow is extremely fast. At that point only the roughness matters, and the speed does not.

**Visual Basic:** `FluidFriction.VonKarman(ed As Double)` and `FluidFriction.VonKarman(ed As Single)`.

### Moody

**In plain words:** Tells you the friction factor for swirling flow in a rough pipe, with the formula of Moody (1947). You need it when you want to compare this formula with others, or to repeat a published result.

**Visual Basic:** `FluidFriction.Moody(re As Double, ed As Double)` and `FluidFriction.Moody(re As Single, ed As Single)`.

### Alshul1952

**In plain words:** Tells you the friction factor for swirling flow in a rough pipe, with the formula of Alshul (1952). You need it when you want to compare this formula with others, or to repeat a published result.

**Visual Basic:** `FluidFriction.Alshul1952(re As Double, ed As Double)` and `FluidFriction.Alshul1952(re As Single, ed As Single)`.

### Wood1966

**In plain words:** Tells you the friction factor for swirling flow in a rough pipe, with the formula of Wood (1966). You need it when you want to compare this formula with others, or to repeat a published result.

**Visual Basic:** `FluidFriction.Wood1966(re As Double, ed As Double)` and `FluidFriction.Wood1966(re As Single, ed As Single)`.

### Churchill1973

**In plain words:** Tells you the friction factor for swirling flow in a rough pipe, with the formula of Churchill (1973). You need it when you want to compare this formula with others, or to repeat a published result.

**Visual Basic:** `FluidFriction.Churchill1973(re As Double, ed As Double)` and `FluidFriction.Churchill1973(re As Single, ed As Single)`.

### Eck1973

**In plain words:** Tells you the friction factor for swirling flow in a rough pipe, with the formula of Eck (1973). You need it when you want to compare this formula with others, or to repeat a published result.

**Visual Basic:** `FluidFriction.Eck1973(re As Double, ed As Double)` and `FluidFriction.Eck1973(re As Single, ed As Single)`.

### Jain1976

**In plain words:** Tells you the friction factor for swirling flow in a rough pipe, with the formula of Jain (1976). You need it when you want to compare this formula with others, or to repeat a published result.

**Visual Basic:** `FluidFriction.Jain1976(re As Double, ed As Double)` and `FluidFriction.Jain1976(re As Single, ed As Single)`.

### SwameeJain1976

**In plain words:** Tells you the friction factor for swirling flow in a rough pipe, with the formula of Swamee and Jain (1976). You need it when you want to compare this formula with others, or to repeat a published result.

**Visual Basic:** `FluidFriction.SwameeJain1976(re As Double, ed As Double)` and `FluidFriction.SwameeJain1976(re As Single, ed As Single)`.

### Churchill1977

**In plain words:** Tells you the friction factor for swirling flow in a rough pipe, with the formula of Churchill (1977). You need it when you want to compare this formula with others, or to repeat a published result.

**Visual Basic:** `FluidFriction.Churchill1977(re As Double, ed As Double)` and `FluidFriction.Churchill1977(re As Single, ed As Single)`.

### Chen1979

**In plain words:** Tells you the friction factor for swirling flow in a rough pipe, with the formula of Chen (1979). You need it when you want to compare this formula with others, or to repeat a published result.

**Visual Basic:** `FluidFriction.Chen1979(re As Double, ed As Double)` and `FluidFriction.Chen1979(re As Single, ed As Single)`.

### Round1980

**In plain words:** Tells you the friction factor for swirling flow in a rough pipe, with the formula of Round (1980). You need it when you want to compare this formula with others, or to repeat a published result.

**Visual Basic:** `FluidFriction.Round1980(re As Double, ed As Double)` and `FluidFriction.Round1980(re As Single, ed As Single)`.

### Shacham1980

**In plain words:** Tells you the friction factor for swirling flow in a rough pipe, with the formula of Shacham (1980). You need it when you want to compare this formula with others, or to repeat a published result.

**Visual Basic:** `FluidFriction.Shacham1980(re As Double, ed As Double)` and `FluidFriction.Shacham1980(re As Single, ed As Single)`.

### Barr1981

**In plain words:** Tells you the friction factor for swirling flow in a rough pipe, with the formula of Barr (1981). You need it when you want to compare this formula with others, or to repeat a published result.

**Visual Basic:** `FluidFriction.Barr1981(re As Double, ed As Double)` and `FluidFriction.Barr1981(re As Single, ed As Single)`.

### ZigrangSylvester1

**In plain words:** Tells you the friction factor for swirling flow in a rough pipe, with the formula of Zigrang and Sylvester (1982), first formula. You need it when you want to compare this formula with others, or to repeat a published result.

**Visual Basic:** `FluidFriction.ZigrangSylvester1(re As Double, ed As Double)` and `FluidFriction.ZigrangSylvester1(re As Single, ed As Single)`.

### ZigrangSylvester2

**In plain words:** Tells you the friction factor for swirling flow in a rough pipe, with the formula of Zigrang and Sylvester (1982), second formula. You need it when you want to compare this formula with others, or to repeat a published result.

**Visual Basic:** `FluidFriction.ZigrangSylvester2(re As Double, ed As Double)` and `FluidFriction.ZigrangSylvester2(re As Single, ed As Single)`.

### Haaland

**In plain words:** Tells you the friction factor for swirling flow in a rough pipe, with the formula of Haaland (1983). You need it when you want to compare this formula with others, or to repeat a published result.

**Visual Basic:** `FluidFriction.Haaland(re As Double, ed As Double)` and `FluidFriction.Haaland(re As Single, ed As Single)`.

### Serghides1

**In plain words:** Tells you the friction factor for swirling flow in a rough pipe, with the formula of Serghides (1984), first formula. You need it when you want to compare this formula with others, or to repeat a published result.

**Visual Basic:** `FluidFriction.Serghides1(re As Double, ed As Double)` and `FluidFriction.Serghides1(re As Single, ed As Single)`.

### Serghides2

**In plain words:** Tells you the friction factor for swirling flow in a rough pipe, with the formula of Serghides (1984), second formula. You need it when you want to compare this formula with others, or to repeat a published result.

**Visual Basic:** `FluidFriction.Serghides2(re As Double, ed As Double)` and `FluidFriction.Serghides2(re As Single, ed As Single)`.

### Tsal1989

**In plain words:** Tells you the friction factor for swirling flow in a rough pipe, with the formula of Tsal (1989). You need it when you want to compare this formula with others, or to repeat a published result.

**Visual Basic:** `FluidFriction.Tsal1989(re As Double, ed As Double)` and `FluidFriction.Tsal1989(re As Single, ed As Single)`.

### Manadilli1997

**In plain words:** Tells you the friction factor for swirling flow in a rough pipe, with the formula of Manadilli (1997). You need it when you want to compare this formula with others, or to repeat a published result.

**Visual Basic:** `FluidFriction.Manadilli1997(re As Double, ed As Double)` and `FluidFriction.Manadilli1997(re As Single, ed As Single)`.

### Romeo2002

**In plain words:** Tells you the friction factor for swirling flow in a rough pipe, with the formula of Romeo (2002). You need it when you want to compare this formula with others, or to repeat a published result.

**Visual Basic:** `FluidFriction.Romeo2002(re As Double, ed As Double)` and `FluidFriction.Romeo2002(re As Single, ed As Single)`.

### SonnadGoudar2006

**In plain words:** Tells you the friction factor for swirling flow in a rough pipe, with the formula of Sonnad and Goudar (2006). You need it when you want to compare this formula with others, or to repeat a published result.

**Visual Basic:** `FluidFriction.SonnadGoudar2006(re As Double, ed As Double)` and `FluidFriction.SonnadGoudar2006(re As Single, ed As Single)`.

### RaoKumar2007

**In plain words:** Tells you the friction factor for swirling flow in a rough pipe, with the formula of Rao and Kumar (2007). You need it when you want to compare this formula with others, or to repeat a published result.

**Visual Basic:** `FluidFriction.RaoKumar2007(re As Double, ed As Double)` and `FluidFriction.RaoKumar2007(re As Single, ed As Single)`.

### Buzzelli2008

**In plain words:** Tells you the friction factor for swirling flow in a rough pipe, with the formula of Buzzelli (2008). You need it when you want to compare this formula with others, or to repeat a published result.

**Visual Basic:** `FluidFriction.Buzzelli2008(re As Double, ed As Double)` and `FluidFriction.Buzzelli2008(re As Single, ed As Single)`.

### AvciKaragoz2009

**In plain words:** Tells you the friction factor for swirling flow in a rough pipe, with the formula of Avci and Karagoz (2009). You need it when you want to compare this formula with others, or to repeat a published result.

**Visual Basic:** `FluidFriction.AvciKaragoz2009(re As Double, ed As Double)` and `FluidFriction.AvciKaragoz2009(re As Single, ed As Single)`.

### Papaevangelo2010

**In plain words:** Tells you the friction factor for swirling flow in a rough pipe, with the formula of Papaevangelo (2010). You need it when you want to compare this formula with others, or to repeat a published result.

**Visual Basic:** `FluidFriction.Papaevangelo2010(re As Double, ed As Double)` and `FluidFriction.Papaevangelo2010(re As Single, ed As Single)`.

### Brkic2011_1

**In plain words:** Tells you the friction factor for swirling flow in a rough pipe, with the formula of Brkic (2011), first formula. You need it when you want to compare this formula with others, or to repeat a published result.

**Visual Basic:** `FluidFriction.Brkic2011_1(re As Double, ed As Double)` and `FluidFriction.Brkic2011_1(re As Single, ed As Single)`.

### Brkic2011_2

**In plain words:** Tells you the friction factor for swirling flow in a rough pipe, with the formula of Brkic (2011), second formula. You need it when you want to compare this formula with others, or to repeat a published result.

**Visual Basic:** `FluidFriction.Brkic2011_2(re As Double, ed As Double)` and `FluidFriction.Brkic2011_2(re As Single, ed As Single)`.

### Fang2011

**In plain words:** Tells you the friction factor for swirling flow in a rough pipe, with the formula of Fang (2011). You need it when you want to compare this formula with others, or to repeat a published result.

**Visual Basic:** `FluidFriction.Fang2011(re As Double, ed As Double)` and `FluidFriction.Fang2011(re As Single, ed As Single)`.

### FrictionFactor

**In plain words:** Tells you the friction factor when you do not care which formula is used. It uses the smooth-flow formula for slow flow and the Clamond solution for fast flow.

**Visual Basic:** `FluidFriction.FrictionFactor(re As Double, ed As Double)` and `FluidFriction.FrictionFactor(re As Single, ed As Single)`.

### FrictionFactorWith

**In plain words:** Tells you the friction factor with the method that you pick. Use it when you want to compare methods or to repeat the work of a book.

**Visual Basic:** `FluidFriction.FrictionFactorWith(method As Method, re As Double, ed As Double)` and `FluidFriction.FrictionFactorWith(method As Method, re As Single, ed As Single)`.

### DarcyWeisbach

**In plain words:** Tells you how much pressure the fluid loses along a pipe, when you already know the friction factor and the speed.

**Visual Basic:** `FluidFriction.DarcyWeisbach(fd As Double, l As Double, d As Double, rho As Double, v As Double)` and `FluidFriction.DarcyWeisbach(fd As Single, l As Single, d As Single, rho As Single, v As Single)`.

### OnePhaseDp

**In plain words:** Tells you how much pressure a single liquid or gas loses along a round pipe, when you know how much flows and what the fluid is.

**Visual Basic:** `FluidFriction.OnePhaseDp(m As Double, rho As Double, mu As Double, d As Double, roughness As Double, l As Double)` and `FluidFriction.OnePhaseDp(m As Single, rho As Single, mu As Single, d As Single, roughness As Single, l As Single)`.

### RectangularLaminarProduct

**In plain words:** Gives the Darcy friction factor times Reynolds number for smooth layers of flow in a rectangular duct.

**Visual Basic:** `FluidFriction.RectangularLaminarProduct(aspectRatio As Double)` and `FluidFriction.RectangularLaminarProduct(aspectRatio As Single)`.

### AnnularLaminarProduct

**In plain words:** Gives the Darcy friction factor times Reynolds number for smooth layers of flow between concentric round walls.

**Visual Basic:** `FluidFriction.AnnularLaminarProduct(radiusRatio As Double)` and `FluidFriction.AnnularLaminarProduct(radiusRatio As Single)`.

### RectangularHydraulicDiameter

**In plain words:** Turns the width and height of a rectangular duct into its hydraulic diameter.

**Visual Basic:** `FluidFriction.RectangularHydraulicDiameter(width As Double, height As Double)` and `FluidFriction.RectangularHydraulicDiameter(width As Single, height As Single)`.

### AnnularHydraulicDiameter

**In plain words:** Gives the hydraulic diameter of the space between concentric round walls.

**Visual Basic:** `FluidFriction.AnnularHydraulicDiameter(innerRadius As Double, outerRadius As Double)` and `FluidFriction.AnnularHydraulicDiameter(innerRadius As Single, outerRadius As Single)`.

## Release notes

No release yet. Build the package from the source, as the Install section says.

Not in this language: alshul_1952_propagate, alshul_1952_u, avci_karagoz_2009_propagate, avci_karagoz_2009_u, barr_1981_propagate, barr_1981_u, blasius_propagate, blasius_u, brkic_2011_1_propagate, brkic_2011_1_u, brkic_2011_2_propagate, brkic_2011_2_u, buzzelli_2008_propagate, buzzelli_2008_u, chen_1979_propagate, chen_1979_u, churchill_1973_propagate, churchill_1973_u, churchill_1977_propagate, churchill_1977_u, clamond_propagate, clamond_u, colebrook_propagate, colebrook_u, darcy_weisbach_propagate, darcy_weisbach_u, eck_1973_propagate, eck_1973_u, fang_2011_propagate, fang_2011_u, friction_factor_propagate, friction_factor_u, friction_factor_with_propagate, friction_factor_with_u, haaland_propagate, haaland_u, jain_1976_propagate, jain_1976_u, laminar_propagate, laminar_u, manadilli_1997_propagate, manadilli_1997_u, moody_propagate, moody_u, one_phase_dp_propagate, one_phase_dp_u, papaevangelo_2010_propagate, papaevangelo_2010_u, prandtl_von_karman_nikuradse_propagate, prandtl_von_karman_nikuradse_u, rao_kumar_2007_propagate, rao_kumar_2007_u, romeo_2002_propagate, romeo_2002_u, round_1980_propagate, round_1980_u, serghides_1_propagate, serghides_1_u, serghides_2_propagate, serghides_2_u, shacham_1980_propagate, shacham_1980_u, sonnad_goudar_2006_propagate, sonnad_goudar_2006_u, swamee_jain_1976_propagate, swamee_jain_1976_u, tsal_1989_propagate, tsal_1989_u, von_karman_propagate, von_karman_u, wood_1966_propagate, wood_1966_u, zigrang_sylvester_1_propagate, zigrang_sylvester_1_u, zigrang_sylvester_2_propagate, zigrang_sylvester_2_u

---
**[justanyone.com](https://justanyone.com)** is the home page of Kevin J. Rice, who makes this library.

Copyright (c) 2026 Kevin J. Rice. Licensed under the [MIT licence](https://github.com/ricemath/ricemath-fluid-friction/blob/main/LICENSE-MIT) or the [Apache Licence 2.0](https://github.com/ricemath/ricemath-fluid-friction/blob/main/LICENSE-APACHE), at your option.

<!-- user-page -->
