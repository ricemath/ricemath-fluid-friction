# Ada library
**Languages:** [Rust](https://github.com/ricemath/ricemath-fluid-friction/blob/main/README.md) | [Go](https://github.com/ricemath/ricemath-fluid-friction/blob/main/go/README.md) | [Python](https://github.com/ricemath/ricemath-fluid-friction/blob/main/python/README.md) | [JavaScript and TypeScript](https://github.com/ricemath/ricemath-fluid-friction/blob/main/wasm/js/README.md) | [C](https://github.com/ricemath/ricemath-fluid-friction/blob/main/docs/c-api.md) | [R](https://github.com/ricemath/ricemath-fluid-friction/blob/main/r/README.md) | [Perl](https://github.com/ricemath/ricemath-fluid-friction/blob/main/docs/perl.md) | [Java](https://github.com/ricemath/ricemath-fluid-friction/blob/main/java/README.md) | [Ada](https://github.com/ricemath/ricemath-fluid-friction/blob/main/docs/ada.md) | [Kotlin](https://github.com/ricemath/ricemath-fluid-friction/blob/main/kotlin/README.md) | [Fortran](https://github.com/ricemath/ricemath-fluid-friction/blob/main/fortran/README.md) | [MATLAB and Octave](https://github.com/ricemath/ricemath-fluid-friction/blob/main/docs/matlab.md) | [C# and .NET](https://github.com/ricemath/ricemath-fluid-friction/blob/main/csharp/README.md) | [Excel](https://github.com/ricemath/ricemath-fluid-friction/blob/main/docs/excel.md) | [PHP](https://github.com/ricemath/ricemath-fluid-friction/blob/main/php/README.md) | [Swift](https://github.com/ricemath/ricemath-fluid-friction/blob/main/swift/README.md) | [Visual Basic](https://github.com/ricemath/ricemath-fluid-friction/blob/main/vb/README.md) | [COBOL](https://github.com/ricemath/ricemath-fluid-friction/blob/main/cobol/README.md)
Find the Darcy friction factor for flow in a round pipe. Use it to calculate the pressure loss of a single liquid or gas. This native Ada 2022 library has 34 friction methods and two pressure functions.
## Install
Use an Ada 2022 compiler with Alire. Run `alr with ricemath_fluid_friction` in your crate. If the registry does not have this version, build it from the source in a copy of this repository: run `alr with ricemath_fluid_friction --use=<path of the copy>/ada` in your crate, or use the project file `ada/ricemath_fluid_friction.gpr` with `gprbuild`. Add `with "ricemath_fluid_friction";` to your GPR project. You can also build the library and its example directly from the clone root:
```sh
gprbuild -p -j2 -P ada/ricemath_fluid_friction.gpr -XRICEMATH_ADA_MODE=example
target/ada/bin/pipe_example
```
All build files go into `target/ada`. The library has no runtime package dependency. Use the copy when the registry does not have this version.
## Types, units and errors
Instantiate `Generic_Values` with `type Real is digits <>`, or use `Float_Values` or `Long_Float_Values`. All formula inputs use its `Number` subtype of `Real`. Each formula returns `V.Result`. Check `R.Success` before reading `R.Value`. If it is false, read `R.Error`. An error is a value; it is not an exception. `Invalid_Input` names the first invalid input. `No_Value` explains why there is no positive finite answer. Read `Errors.Message (R.Error)` for the text.
`Re` is the Reynolds number. `Ed` is wall roughness divided by pipe diameter. They have no units. Unless stated otherwise, `Re` must be finite and positive, and `Ed` must be finite and at least zero. These are input checks, not claims that a correlation is accurate for every such flow. Best ranges are not checked. Use the limits in each section. Math uses Ada elementary functions. Last bits can differ from the Rust library.
`Lam`, `C` and `Lim` instantiate `Generic_Laminar`, `Generic_Colebrook` and `Generic_Limits` with `V`. `E1` to `E6` instantiate the six `Generic_Explicit_*` packages in date order. `Dispatch` instantiates `Generic_Dispatch (V, Evaluate)`. `Pressure` instantiates `Generic_Pressure (V, Dispatch.Friction_Factor)`. All packages are children of `Ricemath_Fluid_Friction`.
`Evaluate (Choice : RFF.Method; Re, Ed : V.Number) return V.Result` is your callback. Map each supported `Method` to its formula. For example, map `RFF.Laminar` to `Lam.Laminar (Re)` and `RFF.Clamond` to `Lim.Clamond (Re, Ed)`. Add cases for each method you use with `Friction_Factor_With`. Each direct formula is independent. `Method` has 34 values, from `Laminar` to `Fang_2011`. `Method_Count` is 34. `Laminar_Transition_Pipe` is 2040. `Version` gives the library version.
## Checked example
<!-- ada-example-source -->
```ada
with Ada.Text_IO;
with Ricemath_Fluid_Friction.Generic_Colebrook;
with Ricemath_Fluid_Friction.Generic_Laminar;
with Ricemath_Fluid_Friction.Generic_Limits;
with Ricemath_Fluid_Friction.Generic_Pressure;

procedure Pipe_Example
with SPARK_Mode => Off  --  The example formats float results as text.
is
   package RFF renames Ricemath_Fluid_Friction;
   package V renames RFF.Long_Float_Values;
   package Lam is new RFF.Generic_Laminar (V);
   package C is new RFF.Generic_Colebrook (V);
   package Lim is new RFF.Generic_Limits (V);
   package Pressure is new RFF.Generic_Pressure (V, Lim.Clamond);
   procedure Show (Label : String; R : V.Result) is
   begin
      Ada.Text_IO.Put_Line
        (Label
         & (if R.Success
            then Long_Float'Image (R.Value)
            else RFF.Errors.Message (R.Error)));
   end Show;
begin
   Show ("Laminar: ", Lam.Laminar (1000.0));
   Show ("Colebrook: ", C.Colebrook (1.0E5, 1.0E-4));
   Show ("Darcy factor: ", Lim.Clamond (1.0E5, 1.0E-4));
   Show
     ("Pressure drop (Pa): ",
      Pressure.Darcy_Weisbach (0.02, 10.0, 0.05, 1000.0, 1.0));
   Show ("", C.Colebrook (-1.0, 1.0E-4));
end Pipe_Example;
```
<!-- ada-example-output -->
```text
Laminar:  6.40000000000000E-02
Colebrook:  1.85138660774716E-02
Darcy factor:  1.85138660774717E-02
Pressure drop (Pa):  2.00000000000000E+03
invalid input re: must be finite and greater than 0
```
## Functions
In the examples below, `R` is a `V.Result`. Read it as shown above.
### Laminar
**In plain words:** Tells you the friction factor for slow, smooth flow. You need it when the Reynolds number is below about 2040.
**Call:** `Lam.Laminar (Re : V.Number) return V.Result`. **Inputs and units:** `Re : V.Number` follows the shared input rules above. **Result:** `V.Result`: positive Darcy factor, with no unit. **Errors:** `Invalid_Input` or `No_Value`, as defined above. **Example:** `R := Lam.Laminar (1000.0);`
### Colebrook
**In plain words:** Tells you the friction factor for swirling flow in a pipe with a rough wall, from the standard Colebrook equation. Use it when you want the exact answer and not an estimate.
**Call:** `C.Colebrook (Re, Ed : V.Number) return V.Result`. **Inputs and units:** `Re : V.Number` follows the shared input rules above. `Ed : V.Number` follows the shared input rules above. **Result:** `V.Result`: positive Darcy factor, with no unit. **Errors:** `Invalid_Input` or `No_Value`, as defined above. This includes `Ed >= 3.7` and overflow of the scaled `Ed * Re`. **Example:** `R := C.Colebrook (1.0E5, 1.0E-4);`
### Clamond
**In plain words:** Tells you the friction factor for swirling flow. It is almost as exact as `colebrook` and it is faster. It is the best choice for most work.
**Call:** `Lim.Clamond (Re, Ed : V.Number) return V.Result`. **Inputs and units:** `Re : V.Number` follows the shared input rules above. `Ed : V.Number` follows the shared input rules above. **Result:** `V.Result`: positive Darcy factor, with no unit. **Errors:** `Invalid_Input` or `No_Value`, as defined above. **Example:** `R := Lim.Clamond (1.0E5, 1.0E-4);`
### Blasius
**In plain words:** Tells you the friction factor for swirling flow in a smooth pipe, with a simple formula. Use it when the wall is very smooth.
**Call:** `Lim.Blasius (Re : V.Number) return V.Result`. **Inputs and units:** `Re : V.Number` follows the shared input rules above. The formula was made for 3000 to 200000. **Result:** `V.Result`: positive Darcy factor, with no unit. **Errors:** `Invalid_Input` or `No_Value`, as defined above. **Example:** `R := Lim.Blasius (1.0E5);`
### Prandtl_Von_Karman_Nikuradse
**In plain words:** Tells you the friction factor for swirling flow in a perfectly smooth pipe, from a well known equation. Use it when you need a smooth-pipe value that is more exact than `blasius`.
**Call:** `Lim.Prandtl_Von_Karman_Nikuradse (Re : V.Number) return V.Result`. **Inputs and units:** `Re : V.Number` follows the shared input rules above. **Result:** `V.Result`: positive Darcy factor, with no unit. **Errors:** `Invalid_Input` or `No_Value`, as defined above. **Example:** `R := Lim.Prandtl_Von_Karman_Nikuradse (1.0E5);`
### Von_Karman
**In plain words:** Tells you the friction factor for a very rough pipe when the flow is extremely fast. At that point only the roughness matters, and the speed does not.
**Call:** `Lim.Von_Karman (Ed : V.Number) return V.Result`. **Inputs and units:** All numeric inputs are `V.Number`. `Ed : V.Number` follows the shared input rules above. The value 0 gives no result. **Result:** `V.Result`: positive Darcy factor, with no unit. **Errors:** `Invalid_Input` or `No_Value`, as defined above. `Ed = 0` and `Ed = Real (3.7)` give `No_Value`. **Example:** `R := Lim.Von_Karman (1.0E-4);`
### Moody
**In plain words:** Tells you the friction factor for swirling flow in a rough pipe, with the formula of Moody (1947). You need it when you want to compare this formula with others, or to repeat a published result.
**Call:** `E1.Moody (Re, Ed : V.Number) return V.Result`. **Inputs and units:** `Re : V.Number` follows the shared input rules above. Best range: 4000 to 100 million; roughness 0 to below 0.01. `Ed : V.Number` follows the shared input rules above. **Result:** `V.Result`: positive Darcy factor, with no unit. **Errors:** `Invalid_Input` or `No_Value`, as defined above. **Example:** `R := E1.Moody (1.0E5, 1.0E-4);`
### Alshul_1952
**In plain words:** Tells you the friction factor for swirling flow in a rough pipe, with the formula of Alshul (1952). You need it when you want to compare this formula with others, or to repeat a published result.
**Call:** `E1.Alshul_1952 (Re, Ed : V.Number) return V.Result`. **Inputs and units:** `Re : V.Number` follows the shared input rules above. The author gave no range. `Ed : V.Number` follows the shared input rules above. **Result:** `V.Result`: positive Darcy factor, with no unit. **Errors:** `Invalid_Input` or `No_Value`, as defined above. **Example:** `R := E1.Alshul_1952 (1.0E5, 1.0E-4);`
### Wood_1966
**In plain words:** Tells you the friction factor for swirling flow in a rough pipe, with the formula of Wood (1966). You need it when you want to compare this formula with others, or to repeat a published result.
**Call:** `E1.Wood_1966 (Re, Ed : V.Number) return V.Result`. **Inputs and units:** `Re : V.Number` follows the shared input rules above. Best range: 4000 to 50 million; roughness 0.00001 to 0.04. `Ed : V.Number` follows the shared input rules above. **Result:** `V.Result`: positive Darcy factor, with no unit. **Errors:** `Invalid_Input` or `No_Value`, as defined above. **Example:** `R := E1.Wood_1966 (1.0E5, 1.0E-4);`
### Churchill_1973
**In plain words:** Tells you the friction factor for swirling flow in a rough pipe, with the formula of Churchill (1973). You need it when you want to compare this formula with others, or to repeat a published result.
**Call:** `E1.Churchill_1973 (Re, Ed : V.Number) return V.Result`. **Inputs and units:** `Re : V.Number` follows the shared input rules above. The author gave no range. `Ed : V.Number` follows the shared input rules above. **Result:** `V.Result`: positive Darcy factor, with no unit. **Errors:** `Invalid_Input` or `No_Value`, as defined above. **Example:** `R := E1.Churchill_1973 (1.0E5, 1.0E-4);`
### Eck_1973
**In plain words:** Tells you the friction factor for swirling flow in a rough pipe, with the formula of Eck (1973). You need it when you want to compare this formula with others, or to repeat a published result.
**Call:** `E1.Eck_1973 (Re, Ed : V.Number) return V.Result`. **Inputs and units:** `Re : V.Number` follows the shared input rules above. The author gave no range. `Ed : V.Number` follows the shared input rules above. **Result:** `V.Result`: positive Darcy factor, with no unit. **Errors:** `Invalid_Input` or `No_Value`, as defined above. **Example:** `R := E1.Eck_1973 (1.0E5, 1.0E-4);`
### Jain_1976
**In plain words:** Tells you the friction factor for swirling flow in a rough pipe, with the formula of Jain (1976). You need it when you want to compare this formula with others, or to repeat a published result.
**Call:** `E2.Jain_1976 (Re, Ed : V.Number) return V.Result`. **Inputs and units:** `Re : V.Number` follows the shared input rules above. Best range: 5000 to 10 million; roughness 0.00004 to 0.05. `Ed : V.Number` follows the shared input rules above. **Result:** `V.Result`: positive Darcy factor, with no unit. **Errors:** `Invalid_Input` or `No_Value`, as defined above. **Example:** `R := E2.Jain_1976 (1.0E5, 1.0E-4);`
### Swamee_Jain_1976
**In plain words:** Tells you the friction factor for swirling flow in a rough pipe, with the formula of Swamee and Jain (1976). You need it when you want to compare this formula with others, or to repeat a published result.
**Call:** `E2.Swamee_Jain_1976 (Re, Ed : V.Number) return V.Result`. **Inputs and units:** `Re : V.Number` follows the shared input rules above. Best range: 5000 to 100 million; roughness 0.000001 to 0.05. `Ed : V.Number` follows the shared input rules above. **Result:** `V.Result`: positive Darcy factor, with no unit. **Errors:** `Invalid_Input` or `No_Value`, as defined above. **Example:** `R := E2.Swamee_Jain_1976 (1.0E5, 1.0E-4);`
### Churchill_1977
**In plain words:** Tells you the friction factor for swirling flow in a rough pipe, with the formula of Churchill (1977). You need it when you want to compare this formula with others, or to repeat a published result.
**Call:** `E2.Churchill_1977 (Re, Ed : V.Number) return V.Result`. **Inputs and units:** `Re : V.Number` follows the shared input rules above. The author gave no range. `Ed : V.Number` follows the shared input rules above. **Result:** `V.Result`: positive Darcy factor, with no unit. **Errors:** `Invalid_Input` or `No_Value`, as defined above. **Example:** `R := E2.Churchill_1977 (1.0E5, 1.0E-4);`
### Chen_1979
**In plain words:** Tells you the friction factor for swirling flow in a rough pipe, with the formula of Chen (1979). You need it when you want to compare this formula with others, or to repeat a published result.
**Call:** `E2.Chen_1979 (Re, Ed : V.Number) return V.Result`. **Inputs and units:** `Re : V.Number` follows the shared input rules above. Best range: 4000 to 400 million; roughness 0.0000001 to 0.05. `Ed : V.Number` follows the shared input rules above. **Result:** `V.Result`: positive Darcy factor, with no unit. **Errors:** `Invalid_Input` or `No_Value`, as defined above. **Example:** `R := E2.Chen_1979 (1.0E5, 1.0E-4);`
### Round_1980
**In plain words:** Tells you the friction factor for swirling flow in a rough pipe, with the formula of Round (1980). You need it when you want to compare this formula with others, or to repeat a published result.
**Call:** `E2.Round_1980 (Re, Ed : V.Number) return V.Result`. **Inputs and units:** `Re : V.Number` follows the shared input rules above. Best range: 4000 to 400 million; roughness 0 to 0.05. `Ed : V.Number` follows the shared input rules above. **Result:** `V.Result`: positive Darcy factor, with no unit. **Errors:** `Invalid_Input` or `No_Value`, as defined above. **Example:** `R := E2.Round_1980 (1.0E5, 1.0E-4);`
### Shacham_1980
**In plain words:** Tells you the friction factor for swirling flow in a rough pipe, with the formula of Shacham (1980). You need it when you want to compare this formula with others, or to repeat a published result.
**Call:** `E3.Shacham_1980 (Re, Ed : V.Number) return V.Result`. **Inputs and units:** `Re : V.Number` follows the shared input rules above. Best range: 4000 to 400 million. `Ed : V.Number` follows the shared input rules above. **Result:** `V.Result`: positive Darcy factor, with no unit. **Errors:** `Invalid_Input` or `No_Value`, as defined above. **Example:** `R := E3.Shacham_1980 (1.0E5, 1.0E-4);`
### Barr_1981
**In plain words:** Tells you the friction factor for swirling flow in a rough pipe, with the formula of Barr (1981). You need it when you want to compare this formula with others, or to repeat a published result.
**Call:** `E3.Barr_1981 (Re, Ed : V.Number) return V.Result`. **Inputs and units:** `Re : V.Number` follows the shared input rules above. The author gave no range. `Ed : V.Number` follows the shared input rules above. **Result:** `V.Result`: positive Darcy factor, with no unit. **Errors:** `Invalid_Input` or `No_Value`, as defined above. **Example:** `R := E3.Barr_1981 (1.0E5, 1.0E-4);`
### Zigrang_Sylvester_1
**In plain words:** Tells you the friction factor for swirling flow in a rough pipe, with the formula of Zigrang and Sylvester (1982), first formula. You need it when you want to compare this formula with others, or to repeat a published result.
**Call:** `E3.Zigrang_Sylvester_1 (Re, Ed : V.Number) return V.Result`. **Inputs and units:** `Re : V.Number` follows the shared input rules above. Best range: 4000 to 100 million; roughness 0.00004 to 0.05. `Ed : V.Number` follows the shared input rules above. **Result:** `V.Result`: positive Darcy factor, with no unit. **Errors:** `Invalid_Input` or `No_Value`, as defined above. **Example:** `R := E3.Zigrang_Sylvester_1 (1.0E5, 1.0E-4);`
### Zigrang_Sylvester_2
**In plain words:** Tells you the friction factor for swirling flow in a rough pipe, with the formula of Zigrang and Sylvester (1982), second formula. You need it when you want to compare this formula with others, or to repeat a published result.
**Call:** `E3.Zigrang_Sylvester_2 (Re, Ed : V.Number) return V.Result`. **Inputs and units:** `Re : V.Number` follows the shared input rules above. Best range: 4000 to 100 million; roughness 0.00004 to 0.05. `Ed : V.Number` follows the shared input rules above. **Result:** `V.Result`: positive Darcy factor, with no unit. **Errors:** `Invalid_Input` or `No_Value`, as defined above. **Example:** `R := E3.Zigrang_Sylvester_2 (1.0E5, 1.0E-4);`
### Haaland
**In plain words:** Tells you the friction factor for swirling flow in a rough pipe, with the formula of Haaland (1983). You need it when you want to compare this formula with others, or to repeat a published result.
**Call:** `E3.Haaland (Re, Ed : V.Number) return V.Result`. **Inputs and units:** `Re : V.Number` follows the shared input rules above. Best range: 4000 to 100 million; roughness 0.000001 to 0.05. `Ed : V.Number` follows the shared input rules above. **Result:** `V.Result`: positive Darcy factor, with no unit. **Errors:** `Invalid_Input` or `No_Value`, as defined above. **Example:** `R := E3.Haaland (1.0E5, 1.0E-4);`
### Serghides_1
**In plain words:** Tells you the friction factor for swirling flow in a rough pipe, with the formula of Serghides (1984), first formula. You need it when you want to compare this formula with others, or to repeat a published result.
**Call:** `E4.Serghides_1 (Re, Ed : V.Number) return V.Result`. **Inputs and units:** `Re : V.Number` follows the shared input rules above. The author gave no range. `Ed : V.Number` follows the shared input rules above. **Result:** `V.Result`: positive Darcy factor, with no unit. **Errors:** `Invalid_Input` or `No_Value`, as defined above. **Example:** `R := E4.Serghides_1 (1.0E5, 1.0E-4);`
### Serghides_2
**In plain words:** Tells you the friction factor for swirling flow in a rough pipe, with the formula of Serghides (1984), second formula. You need it when you want to compare this formula with others, or to repeat a published result.
**Call:** `E4.Serghides_2 (Re, Ed : V.Number) return V.Result`. **Inputs and units:** `Re : V.Number` follows the shared input rules above. The author gave no range. `Ed : V.Number` follows the shared input rules above. **Result:** `V.Result`: positive Darcy factor, with no unit. **Errors:** `Invalid_Input` or `No_Value`, as defined above. **Example:** `R := E4.Serghides_2 (1.0E5, 1.0E-4);`
### Tsal_1989
**In plain words:** Tells you the friction factor for swirling flow in a rough pipe, with the formula of Tsal (1989). You need it when you want to compare this formula with others, or to repeat a published result.
**Call:** `E4.Tsal_1989 (Re, Ed : V.Number) return V.Result`. **Inputs and units:** `Re : V.Number` follows the shared input rules above. Best range: 4000 to 100 million; roughness 0 to 0.05. `Ed : V.Number` follows the shared input rules above. **Result:** `V.Result`: positive Darcy factor, with no unit. **Errors:** `Invalid_Input` or `No_Value`, as defined above. **Example:** `R := E4.Tsal_1989 (1.0E5, 1.0E-4);`
### Manadilli_1997
**In plain words:** Tells you the friction factor for swirling flow in a rough pipe, with the formula of Manadilli (1997). You need it when you want to compare this formula with others, or to repeat a published result.
**Call:** `E4.Manadilli_1997 (Re, Ed : V.Number) return V.Result`. **Inputs and units:** `Re : V.Number` follows the shared input rules above. Best range: 5245 to 100 million; roughness 0 to 0.05. `Ed : V.Number` follows the shared input rules above. **Result:** `V.Result`: positive Darcy factor, with no unit. **Errors:** `Invalid_Input` or `No_Value`, as defined above. **Example:** `R := E4.Manadilli_1997 (1.0E5, 1.0E-4);`
### Romeo_2002
**In plain words:** Tells you the friction factor for swirling flow in a rough pipe, with the formula of Romeo (2002). You need it when you want to compare this formula with others, or to repeat a published result.
**Call:** `E4.Romeo_2002 (Re, Ed : V.Number) return V.Result`. **Inputs and units:** `Re : V.Number` follows the shared input rules above. Best range: 3000 to 150 million; roughness 0 to 0.05. `Ed : V.Number` follows the shared input rules above. **Result:** `V.Result`: positive Darcy factor, with no unit. **Errors:** `Invalid_Input` or `No_Value`, as defined above. **Example:** `R := E4.Romeo_2002 (1.0E5, 1.0E-4);`
### Sonnad_Goudar_2006
**In plain words:** Tells you the friction factor for swirling flow in a rough pipe, with the formula of Sonnad and Goudar (2006). You need it when you want to compare this formula with others, or to repeat a published result.
**Call:** `E5.Sonnad_Goudar_2006 (Re, Ed : V.Number) return V.Result`. **Inputs and units:** `Re : V.Number` follows the shared input rules above. Best range: 4000 to 100 million; roughness 0.000001 to 0.05. `Ed : V.Number` follows the shared input rules above. **Result:** `V.Result`: positive Darcy factor, with no unit. **Errors:** `Invalid_Input` or `No_Value`, as defined above. **Example:** `R := E5.Sonnad_Goudar_2006 (1.0E5, 1.0E-4);`
### Rao_Kumar_2007
**In plain words:** Tells you the friction factor for swirling flow in a rough pipe, with the formula of Rao and Kumar (2007). You need it when you want to compare this formula with others, or to repeat a published result.
**Call:** `E5.Rao_Kumar_2007 (Re, Ed : V.Number) return V.Result`. **Inputs and units:** `Re : V.Number` follows the shared input rules above. The author gave no range. `Ed : V.Number` follows the shared input rules above. **Result:** `V.Result`: positive Darcy factor, with no unit. **Errors:** `Invalid_Input` or `No_Value`, as defined above. `Ed = 0` gives `No_Value`. **Example:** `R := E5.Rao_Kumar_2007 (1.0E5, 1.0E-4);`
### Buzzelli_2008
**In plain words:** Tells you the friction factor for swirling flow in a rough pipe, with the formula of Buzzelli (2008). You need it when you want to compare this formula with others, or to repeat a published result.
**Call:** `E5.Buzzelli_2008 (Re, Ed : V.Number) return V.Result`. **Inputs and units:** `Re : V.Number` follows the shared input rules above. The author gave no range. `Ed : V.Number` follows the shared input rules above. **Result:** `V.Result`: positive Darcy factor, with no unit. **Errors:** `Invalid_Input` or `No_Value`, as defined above. **Example:** `R := E5.Buzzelli_2008 (1.0E5, 1.0E-4);`
### Avci_Karagoz_2009
**In plain words:** Tells you the friction factor for swirling flow in a rough pipe, with the formula of Avci and Karagoz (2009). You need it when you want to compare this formula with others, or to repeat a published result.
**Call:** `E5.Avci_Karagoz_2009 (Re, Ed : V.Number) return V.Result`. **Inputs and units:** `Re : V.Number` follows the shared input rules above. The author gave no range. `Ed : V.Number` follows the shared input rules above. **Result:** `V.Result`: positive Darcy factor, with no unit. **Errors:** `Invalid_Input` or `No_Value`, as defined above. **Example:** `R := E5.Avci_Karagoz_2009 (1.0E5, 1.0E-4);`
### Papaevangelo_2010
**In plain words:** Tells you the friction factor for swirling flow in a rough pipe, with the formula of Papaevangelo (2010). You need it when you want to compare this formula with others, or to repeat a published result.
**Call:** `E6.Papaevangelo_2010 (Re, Ed : V.Number) return V.Result`. **Inputs and units:** `Re : V.Number` follows the shared input rules above. Best range: 10000 to 10 million; roughness 0.00001 to 0.001. `Ed : V.Number` follows the shared input rules above. **Result:** `V.Result`: positive Darcy factor, with no unit. **Errors:** `Invalid_Input` or `No_Value`, as defined above. **Example:** `R := E6.Papaevangelo_2010 (1.0E5, 1.0E-4);`
### Brkic_2011_1
**In plain words:** Tells you the friction factor for swirling flow in a rough pipe, with the formula of Brkic (2011), first formula. You need it when you want to compare this formula with others, or to repeat a published result.
**Call:** `E6.Brkic_2011_1 (Re, Ed : V.Number) return V.Result`. **Inputs and units:** `Re : V.Number` follows the shared input rules above. The author gave no range. `Ed : V.Number` follows the shared input rules above. **Result:** `V.Result`: positive Darcy factor, with no unit. **Errors:** `Invalid_Input` or `No_Value`, as defined above. **Example:** `R := E6.Brkic_2011_1 (1.0E5, 1.0E-4);`
### Brkic_2011_2
**In plain words:** Tells you the friction factor for swirling flow in a rough pipe, with the formula of Brkic (2011), second formula. You need it when you want to compare this formula with others, or to repeat a published result.
**Call:** `E6.Brkic_2011_2 (Re, Ed : V.Number) return V.Result`. **Inputs and units:** `Re : V.Number` follows the shared input rules above. The author gave no range. `Ed : V.Number` follows the shared input rules above. **Result:** `V.Result`: positive Darcy factor, with no unit. **Errors:** `Invalid_Input` or `No_Value`, as defined above. **Example:** `R := E6.Brkic_2011_2 (1.0E5, 1.0E-4);`
### Fang_2011
**In plain words:** Tells you the friction factor for swirling flow in a rough pipe, with the formula of Fang (2011). You need it when you want to compare this formula with others, or to repeat a published result.
**Call:** `E6.Fang_2011 (Re, Ed : V.Number) return V.Result`. **Inputs and units:** `Re : V.Number` follows the shared input rules above. Best range: 3000 to 100 million; roughness 0 to 0.05. `Ed : V.Number` follows the shared input rules above. **Result:** `V.Result`: positive Darcy factor, with no unit. **Errors:** `Invalid_Input` or `No_Value`, as defined above. **Example:** `R := E6.Fang_2011 (1.0E5, 1.0E-4);`
### Friction_Factor_With
**In plain words:** Tells you the friction factor with the method that you pick. Use it when you want to compare methods or to repeat the work of a book.
**Call:** `Dispatch.Friction_Factor_With (Choice : RFF.Method; Re, Ed : V.Number) return V.Result`. **Inputs and units:** All numeric inputs are `V.Number`. `Choice : Method` selects the callback case. `Re`: the Reynolds number. No unit. It must be a finite number greater than 0. `Ed : V.Number` follows the shared input rules above. The function checks both inputs, even when the method does not use `Ed`. **Result:** `V.Result`: positive Darcy factor, with no unit. Below `Re = 2040`, it uses laminar flow; otherwise the selected callback case. **Errors:** `Invalid_Input` or `No_Value`, as defined above. **Example:** `R := Dispatch.Friction_Factor_With (RFF.Clamond, 1.0E5, 1.0E-4);`
### Friction_Factor
**In plain words:** Tells you the friction factor when you do not care which formula is used. It uses the smooth-flow formula for slow flow and the Clamond solution for fast flow.
**Call:** `Dispatch.Friction_Factor (Re, Ed : V.Number) return V.Result`. **Inputs and units:** `Re : V.Number` follows the shared input rules above. `Ed : V.Number` follows the shared input rules above. **Result:** `V.Result`: positive Darcy factor, with no unit. Below `Re = 2040`, it uses laminar flow; otherwise Clamond. **Errors:** `Invalid_Input` or `No_Value`, as defined above. **Example:** `R := Dispatch.Friction_Factor (1.0E5, 1.0E-4);`
### Darcy_Weisbach
**In plain words:** Tells you how much pressure the fluid loses along a pipe, when you already know the friction factor and the speed.
**Call:** `Pressure.Darcy_Weisbach (Fd, L, D, Rho, V : V.Number) return V.Result`. **Inputs and units:** All numeric inputs are `V.Number`. `fd`: the Darcy friction factor. No unit. It must be finite and greater than 0. `l`: the pipe length in m. It must be finite and greater than 0. `d`: the inside diameter in m. It must be finite and greater than 0. `rho`: the fluid density in kg/m3. It must be finite and greater than 0. `v`: the mean speed in m/s. It must be finite and 0 or more. **Result:** `V.Result`. Positive pressure drop in Pa. **Errors:** `Invalid_Input` or `No_Value`, as defined above. Derived-input errors can also propagate. **Example:** `R := Pressure.Darcy_Weisbach (0.02, 10.0, 0.05, 1000.0, 1.0);`
### One_Phase_Dp
**In plain words:** Tells you how much pressure a single liquid or gas loses along a round pipe, when you know how much flows and what the fluid is.
**Call:** `Pressure.One_Phase_Dp (M, Rho, Mu, D, Roughness, L : V.Number) return V.Result`. **Inputs and units:** All numeric inputs are `V.Number`. `m`: the mass flow in kg/s. It must be finite and greater than 0. `rho`: the fluid density in kg/m3. It must be finite and greater than 0. `mu`: the dynamic viscosity in Pa s. It must be finite and greater than 0. `d`: the inside diameter in m. It must be finite and greater than 0. `roughness`: the wall roughness in m (not divided by the diameter). It must be finite and 0 or more. Use 0 for a smooth pipe. `l`: the pipe length in m. It must be finite and greater than 0. **Result:** `V.Result`. Positive pressure drop in Pa. **Errors:** `Invalid_Input` or `No_Value`, as defined above. Derived-input errors can also propagate. **Example:** `R := Pressure.One_Phase_Dp (0.6, 1000.0, 1.0E-3, 0.05, 1.0E-5, 10.0);`
### Rectangular_Laminar_Product
**In plain words:** Gives the Darcy friction factor times Reynolds number for smooth layers of flow in a rectangular duct.
**Call:** `Duct.Rectangular_Laminar_Product (Aspect_Ratio : V.Number) return V.Result`, where `Duct` is an instance of `Ricemath_Fluid_Friction.Generic_Duct_Laminar`. **Inputs and units:** `Aspect_Ratio`: height divided by width, no unit, finite, from 0 to 1. Zero gives the parallel-plate limit, 96. **Result:** `V.Result`: the product, no unit. Divide it by the Reynolds number (based on the hydraulic diameter) to get the Darcy factor. **Errors:** `Invalid_Input` named `aspect_ratio` for a nonfinite ratio or one outside 0 to 1. **Example:** `R := Duct.Rectangular_Laminar_Product (0.0);` gives `96.0`.
### Annular_Laminar_Product
**In plain words:** Gives the Darcy friction factor times Reynolds number for smooth layers of flow between concentric round walls.
**Call:** `Duct.Annular_Laminar_Product (Radius_Ratio : V.Number) return V.Result`. **Inputs and units:** `Radius_Ratio`: inner radius divided by outer radius, no unit, finite, from 0 up to but not including 1. Zero gives a round pipe. **Result:** `V.Result`: the product, no unit. **Errors:** `Invalid_Input` named `radius_ratio` for a nonfinite ratio or one outside 0 up to 1. **Example:** `R := Duct.Annular_Laminar_Product (0.0);` gives `64.0`.
### Rectangular_Hydraulic_Diameter
**In plain words:** Turns the width and height of a rectangular duct into its hydraulic diameter.
**Call:** `Duct.Rectangular_Hydraulic_Diameter (Width, Height : V.Number) return V.Result`. **Inputs and units:** both sides in one length unit (m in SI), finite and greater than 0, in any order. **Result:** `V.Result`: the diameter in that unit. **Errors:** `Invalid_Input` named `width` or `height`; `No_Value` if the result cannot be represented. **Example:** `R := Duct.Rectangular_Hydraulic_Diameter (2.0, 2.0);` gives `2.0`.
### Annular_Hydraulic_Diameter
**In plain words:** Gives the hydraulic diameter of the space between concentric round walls.
**Call:** `Duct.Annular_Hydraulic_Diameter (Inner_Radius, Outer_Radius : V.Number) return V.Result`. **Inputs and units:** radii in one length unit (m in SI); finite, `Inner_Radius` at least 0, `Outer_Radius` greater than `Inner_Radius`. **Result:** `V.Result`: 2 times (outer minus inner) in that unit. **Errors:** `Invalid_Input` named `inner_radius` or `outer_radius`; `No_Value` if the result cannot be represented. **Example:** `R := Duct.Annular_Hydraulic_Diameter (1.0, 2.0);` gives `2.0`.
## Uncertainty
Plain calls do not change. Their signatures, result types, result bits and error texts stay as shown above. The package `RFF.Generic_Uncertain (V)` adds same-name overloads that take a `Measured` (a `Value` and a `Std_Dev`; `Std_Dev` of 0 is an exact input) in place of each real argument. In this release the overloads exist for `Laminar`, `Blasius`, `Von_Karman` and `Prandtl_Von_Karman_Nikuradse` (one input, `Outcome`), and for the `(Re, Ed)` functions `Alshul_1952`, `Avci_Karagoz_2009`, `Barr_1981`, `Brkic_2011_1`, `Brkic_2011_2`, `Buzzelli_2008`, `Chen_1979`, `Churchill_1973`, `Churchill_1977`, `Clamond`, `Colebrook`, `Eck_1973`, `Fang_2011`, `Haaland`, `Jain_1976`, `Manadilli_1997`, `Moody`, `Papaevangelo_2010`, `Rao_Kumar_2007`, `Romeo_2002`, `Round_1980`, `Serghides_1`, `Serghides_2`, `Shacham_1980`, `Sonnad_Goudar_2006`, `Swamee_Jain_1976`, `Tsal_1989`, `Wood_1966`, `Zigrang_Sylvester_1`, `Zigrang_Sylvester_2` (`Outcome_2`, with `Grad (1 .. 2)`). The `(Re, Ed)` form takes `Re, Ed : Measured` and `Rho : Number := 0.0`, the correlation between the two inputs (-1 .. 1; a bad `Rho` is an `Invalid_Input` error named `correlation`). The variance is `(g1 s1)**2 + (g2 s2)**2 + 2 Rho g1 g2 s1 s2`. Limits of this release: the gradient of the `(Re, Ed)` forms comes from Richardson-extrapolated finite differences of the plain call, not from exact derivatives (near `Ed = 0` the one-sided slope is accurate to about 1E-3 in `Long_Float` and is rough in `Float`); a gradient that is not finite gives the note `Unavailable` with the plain value and a deviation of 0; the seam rule is not needed by these functions. The functions of the duct, pressure and dispatch groups have their measured forms in `Generic_Uncertain_Flow`, below. Every function that has a C `_u` or `_propagate` form has an Ada measured form;
The package `RFF.Generic_Uncertain_Flow (V, U, Evaluate)` (`U` an instance of `RFF.Generic_Uncertain (V)`, `Evaluate` as for `Generic_Dispatch`) adds the same-name measured forms of `Rectangular_Hydraulic_Diameter` and `Annular_Hydraulic_Diameter` (`Outcome_2`, optional `Rho`), `Darcy_Weisbach` (`Outcome_5`, inputs `Fd, L, D, Rho, V`), `One_Phase_Dp` (`Outcome_6`, inputs `M, Rho, Mu, D, Roughness, L`) and `Friction_Factor` and `Friction_Factor_With` (`Outcome_2`, optional `Rho`). `Darcy_Weisbach` and `One_Phase_Dp` take an optional `Corr : Matrix` (N by N, diagonal 1, symmetric, values in -1 .. 1, positive semidefinite is not checked; the default `Independent` is independent inputs). The value has the plain bits and the variance uses the full gradient and the matrix. At Re = 2040 (the change from 64/Re to the method) an input within 2 standard deviations gives the note `near_limit` (`m` or `re`) when both sides have the same value, else the note `unavailable` with standard deviation 0. `Rectangular_Hydraulic_Diameter` has the note `near_limit: width` near width = height. `Rectangular_Laminar_Product` (input `Aspect_Ratio`) and `Annular_Laminar_Product` (input `Radius_Ratio`) take one `U.Measured` and give a `U.Outcome` (`Grad (1 .. 1)`). The value has the plain bits. The slope comes from Richardson-extrapolated differences of the plain call (backward near 1). The note `near_limit` names the input within 2 standard deviations of 0 or 1; `Annular_Laminar_Product` also gives it near the seam of its two series at `Radius_Ratio` = 1/3, where both sides have the same slope.

Both calls side by side (`U` is an instance of `RFF.Generic_Uncertain (V)`):

```ada
Plain : constant V.Result := Lam.Laminar (1000.0);
Meas  : constant U.Outcome := U.Laminar ((Value => 1000.0, Std_Dev => 10.0));
```

A plain call and a call with an uncertainty for a duct (`Flow` is an instance of `RFF.Generic_Uncertain_Flow`, `Duct` of `Generic_Duct_Laminar`):

```ada
Plain : constant V.Result := Duct.Annular_Laminar_Product (0.5);
Meas  : constant U.Outcome :=
  Flow.Annular_Laminar_Product ((Value => 0.5, Std_Dev => 0.01));
```

`Meas.Value` has the same bits as `Plain.Value`. `Meas.Std_Dev` is the standard deviation of the output and `Meas.Grad` holds the partial derivatives in argument order. The derivatives are written in Ada. The inputs are independent.

Notes: read `Meas.Output` after every successful call. `U.Image (Meas.Output)` gives an empty text for no note, or `near_limit: re` when the nominal value is within two standard deviations of its limit. A near limit is not an error. A negative, infinite or NaN `Std_Dev` fails with `Invalid_Input` named `std_dev`; a bad nominal input fails with the same error as the plain call.

### Image
**Call:** `U.Image (N : U.Note) return String`. No units or errors. **Example:** `U.Image (Meas.Output)` gives `""` when there is no note.

## Support functions
Text functions have no units.
### Name
**Call:** `Dispatch.Name (Choice : RFF.Method) return String`. **Result:** The lower-case formula name, such as `brkic_2011_1`. No errors. **Example:** `Dispatch.Name (RFF.Clamond)` gives `"clamond"`.
### Message
**Call:** `RFF.Errors.Message (E : RFF.Errors.Error) return String`. It formats a well-formed error value. No error result. Example: the checked program above. `RFF.Message (E : RFF.Batch_Error) return String` formats a length mismatch. Example: `RFF.Message ((RFF.Length_Mismatch, 3, 5))` gives `"length mismatch: expected 3, found 5"`. Neither call changes the error.
### Is_Finite
**Call:** `V.Is_Finite (X : V.Number) return Boolean`. No units or errors. **Example:** `V.Is_Finite (1.0)` gives `True`.
### No_Value
**Call:** `V.No_Value (Reason : RFF.Errors.Text) return V.Result`. It builds a failed result from a reference to static text. No units or input checks. **Example:** `V.No_Value (RFF.Errors.No_Factor'Access)`.
### Invalid
**Call:** `V.Invalid (Name, Reason : RFF.Errors.Text) return V.Result`. It builds an `Invalid_Input` result from references to static text. No units or input checks. **Example:** `V.Invalid (RFF.Errors.Re_Name'Access, RFF.Errors.Positive'Access)`.
### Check_Inputs
**Call:** `V.Check_Inputs (Re, Ed : V.Number) return V.Result`. Both inputs have no units. It checks finite `Re > 0` first, then finite `Ed >= 0`. It returns `Invalid_Input` on failure. Success has `Value = 0.0`, not a friction factor. **Example:** `V.Check_Inputs (1000.0, 0.0)` succeeds.
### Checked_Value
**Call:** `V.Checked_Value (X : V.Number) return V.Result`. It checks a factor with no unit. A finite positive value succeeds; otherwise `No_Value`. **Example:** `V.Checked_Value (0.02)` succeeds.
## Release notes
Version 0.1.1 provides the native Ada 2022 port, all 34 friction methods, method selection and both pressure functions. It includes this checked example.
Not in this language: alshul_1952_propagate, alshul_1952_u, avci_karagoz_2009_propagate, avci_karagoz_2009_u, barr_1981_propagate, barr_1981_u, blasius_propagate, blasius_u, brkic_2011_1_propagate, brkic_2011_1_u, brkic_2011_2_propagate, brkic_2011_2_u, buzzelli_2008_propagate, buzzelli_2008_u, chen_1979_propagate, chen_1979_u, churchill_1973_propagate, churchill_1973_u, churchill_1977_propagate, churchill_1977_u, clamond_propagate, clamond_u, colebrook_propagate, colebrook_u, darcy_weisbach_propagate, darcy_weisbach_u, eck_1973_propagate, eck_1973_u, fang_2011_propagate, fang_2011_u, friction_factor_propagate, friction_factor_u, friction_factor_with_propagate, friction_factor_with_u, haaland_propagate, haaland_u, jain_1976_propagate, jain_1976_u, laminar_propagate, laminar_u, manadilli_1997_propagate, manadilli_1997_u, moody_propagate, moody_u, one_phase_dp_propagate, one_phase_dp_u, papaevangelo_2010_propagate, papaevangelo_2010_u, prandtl_von_karman_nikuradse_propagate, prandtl_von_karman_nikuradse_u, rao_kumar_2007_propagate, rao_kumar_2007_u, romeo_2002_propagate, romeo_2002_u, round_1980_propagate, round_1980_u, serghides_1_propagate, serghides_1_u, serghides_2_propagate, serghides_2_u, shacham_1980_propagate, shacham_1980_u, sonnad_goudar_2006_propagate, sonnad_goudar_2006_u, swamee_jain_1976_propagate, swamee_jain_1976_u, tsal_1989_propagate, tsal_1989_u, von_karman_propagate, von_karman_u, wood_1966_propagate, wood_1966_u, zigrang_sylvester_1_propagate, zigrang_sylvester_1_u, zigrang_sylvester_2_propagate, zigrang_sylvester_2_u
## Technical notes
The script `tools/check_ada_uncertain_coverage.py`, run by the gate, checks that every function that has a C `_u` or `_propagate` form has an Ada measured form.

---
**[justanyone.com](https://justanyone.com)** is the home page of Kevin J. Rice, who makes this library.

Copyright (c) 2026 Kevin J. Rice. Licensed under the [MIT licence](https://github.com/ricemath/ricemath-fluid-friction/blob/main/LICENSE-MIT) or the [Apache Licence 2.0](https://github.com/ricemath/ricemath-fluid-friction/blob/main/LICENSE-APACHE), at your option.

<!-- user-page -->

## Composite pipe result

`Generic_Pressure.Pipe_Pressure_Drop` takes `Volume_Flow`, `Density`, `Viscosity`,
`Diameter`, `Roughness`, `Length`, and `Gravity` in SI units. It returns a
`Pipe_Result` whose `Success` discriminant selects either `Value : Pipe_Output`
or `Error : Errors.Error`. The output fields are `Velocity`, `Reynolds`,
`Relative_Roughness`, `Friction_Factor`, `Pressure_Drop`, `Head_Loss`,
`Pressure_Gradient`, `Pumping_Power`, and `Regime` (`Laminar` or `Turbulent`).
`Generic_Dispatch.Name` provides method names, and `Errors.Error.Name` provides
the name of an invalid input instead of the C packed status index.
