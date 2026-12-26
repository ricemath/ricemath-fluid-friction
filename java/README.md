# fluidfriction for Java

**Languages:** [Rust](https://github.com/ricemath/ricemath-fluid-friction/blob/main/README.md) | [Go](https://github.com/ricemath/ricemath-fluid-friction/blob/main/go/README.md) | [Python](https://github.com/ricemath/ricemath-fluid-friction/blob/main/python/README.md) | [JavaScript and TypeScript](https://github.com/ricemath/ricemath-fluid-friction/blob/main/wasm/js/README.md) | [C](https://github.com/ricemath/ricemath-fluid-friction/blob/main/docs/c-api.md) | [R](https://github.com/ricemath/ricemath-fluid-friction/blob/main/r/README.md) | [Perl](https://github.com/ricemath/ricemath-fluid-friction/blob/main/docs/perl.md) | [Java](https://github.com/ricemath/ricemath-fluid-friction/blob/main/java/README.md) | [Ada](https://github.com/ricemath/ricemath-fluid-friction/blob/main/docs/ada.md) | [Kotlin (under construction)](https://github.com/ricemath/ricemath-fluid-friction/blob/main/docs/pages/under-construction.md#kotlin) | [Fortran](https://github.com/ricemath/ricemath-fluid-friction/blob/main/fortran/README.md) | [MATLAB and Octave](https://github.com/ricemath/ricemath-fluid-friction/blob/main/docs/matlab.md) | [C# and .NET](https://github.com/ricemath/ricemath-fluid-friction/blob/main/csharp/README.md) | [Excel](https://github.com/ricemath/ricemath-fluid-friction/blob/main/docs/excel.md) | [PHP (under construction)](https://github.com/ricemath/ricemath-fluid-friction/blob/main/docs/pages/under-construction.md#php) | [Swift (under construction)](https://github.com/ricemath/ricemath-fluid-friction/blob/main/docs/pages/under-construction.md#swift) | [Visual Basic (under construction)](https://github.com/ricemath/ricemath-fluid-friction/blob/main/docs/pages/under-construction.md#vb) | [COBOL](https://github.com/ricemath/ricemath-fluid-friction/blob/main/cobol/README.md)

Water, oil and air rub against the wall of a pipe when they flow. This rubbing wastes some of the push that moves the fluid. This library tells you how strong the rubbing is. It gives you one number, the *friction factor*. It can also turn that number into a *pressure drop*, which is the pressure that the fluid loses along the pipe. An engineer who sizes a pump, a plumber who picks a pipe size, and a student who does homework can all use it. For example, you can ask: "Water flows at 10 kg every second in a smooth pipe that is 0.1 m wide and 1 m long. How much pressure does it lose?" The answer is about 63.4 Pa.

The Java package `com.ricemath.fluidfriction` calls the C library of this project. It uses the Foreign Function and Memory API of Java. It needs no JNI and no other package.

## Install

- **Java version:** Java 22 or newer. The Foreign Function and Memory API is final from Java 22.
- **The C library:** the package calls the library `ricemath_fluid_friction_capi`. Build it with `cargo build --release -p ricemath-fluid-friction-capi`. The file is `libricemath_fluid_friction_capi.so` on Linux, `libricemath_fluid_friction_capi.dylib` on macOS and `ricemath_fluid_friction_capi.dll` on Windows.
- **How the package finds the library:** it uses the first of these that works. (1) The file named by the system property `ricemath.fluid-friction.lib`. (2) The file named by the environment variable `RICEMATH_FLUID_FRICTION_LIB`. (3) A library packed in the jar. (4) The system library path. When none works, the error message names the property, the variable and the file name to look for.
- **Run with** `--enable-native-access=ALL-UNNAMED`, so that Java does not warn about native access.

**Build it from the source.** Until then, build it from the source. Do these steps in a copy of this repository:

1. Run `cargo build --release -p ricemath-fluid-friction-capi` to build the C library.
2. Run `javac --release 22 -d out java/src/main/java/com/ricemath/fluidfriction/*.java`.
3. Run `jar --create --file ricemath-fluid-friction.jar -C out .`.
4. Put the jar on your class path. Run your program with `-Dricemath.fluid-friction.lib=<full path of the C library file in target/release/>`. You can set the environment variable `RICEMATH_FLUID_FRICTION_LIB` instead.

**Maven (later).** When the package is on Maven Central, this command installs it. The jar then holds the C library for each platform, so no C library is needed on the system.

```xml
<dependency>
  <groupId>com.ricemath</groupId>
  <artifactId>ricemath-fluid-friction</artifactId>
  <version>0.1.2</version>
</dependency>
```

**Gradle (later).** When the package is on Maven Central, use this line:

```groovy
implementation 'com.ricemath:ricemath-fluid-friction:0.1.2'
```

**Platforms in the jar:** linux-x86_64, linux-aarch64, macos-x86_64, macos-aarch64, windows-x86_64. On another platform the loader stops with an error that names the platform and the property `ricemath.fluid-friction.lib`.

## Example

This program asks for a pressure drop, for one friction factor, and then makes an error on purpose.

```java
import com.ricemath.fluidfriction.FluidFriction;
import com.ricemath.fluidfriction.FluidFrictionException;

public final class Example {
    public static void main(String[] args) {
        double dp = FluidFriction.onePhaseDp(10.0, 1000.0, 1e-5, 0.1, 0.0, 1.0);
        System.out.printf("pressure drop: %.4f Pa%n", dp);
        System.out.printf("colebrook: %.10f%n", FluidFriction.colebrook(1e5, 1e-4));
        try {
            FluidFriction.colebrook(-1.0, 0.0);
        } catch (FluidFrictionException e) {
            System.out.println(e.kind() + " at input " + e.inputIndex() + " (" + e.kindName() + ")");
        }
    }
}
```

Output:

```text
pressure drop: 63.4345 Pa
colebrook: 0.0185138661
INVALID_INPUT at input 0 (invalid_input)
```

## Measured inputs

The [guide to numbers with an uncertainty](https://github.com/ricemath/ricemath-fluid-friction/blob/main/docs/guide/numbers-with-an-uncertainty.md) shows the plain and the uncertain call side by side.

Plain calls do not change. A call with `double` or `float` numbers takes the same path and gives the same bits as before. Each of the 40 methods that have a measured form has two more calls: an overload that takes `Measured` values (a value and its standard deviation), and a `Propagate` method that takes arrays and an optional correlation matrix. They return an `UncertainResult` with `value()`, `stdDev()`, `gradient()` and `warnings()`. The nominal `value()` has the same bits as the plain result.

```java
import com.ricemath.fluidfriction.FluidFriction;
import com.ricemath.fluidfriction.Measured;
import com.ricemath.fluidfriction.UncertainResult;

public final class MeasuredExample {
    public static void main(String[] args) {
        double plain = FluidFriction.colebrook(1e5, 1e-4);
        UncertainResult measured = FluidFriction.colebrook(new Measured(1e5, 1e3), new Measured(1e-4, 1e-5));
        System.out.printf("plain:    %.10f%n", plain);
        System.out.printf("measured: %.10f +/- %.10f%n", measured.value(), measured.stdDev());
        System.out.println("same nominal bits: " + (Double.doubleToRawLongBits(plain)
            == Double.doubleToRawLongBits(measured.value())));
    }
}
```

Output:

```text
plain:    0.0185138661
measured: 0.0185138661 +/- 0.0000613794
same nominal bits: true
```

An input interval that leaves the range of a method gives a result with a `near_limit` warning. An input that is out of range, or a correlation matrix that is not valid, throws a `FluidFrictionException` that names the reason and the input or output.

## Functions

Every function has a `double` form and a `float` form. They are static methods of `FluidFriction`. A method takes plain numbers and returns a plain number. No function takes an array or a callback, and no function returns a structure, so no method needs a record, a slice or a functional interface. The Java methods are named in lowerCamelCase: `alshul1952`, `zigrangSylvester1` and `brkic2011_1`.

Also in `FluidFriction`:

### methodName

**In plain words:** Tells you the short text name of a method, for example for a menu or a report.

**Java:** `FluidFriction.methodName(Method method)`. `Method` is an enum of the 34 methods. `FluidFriction.methodCount()` returns 34, `FluidFriction.version()` returns the version text of the C library and `FluidFriction.laminarTransitionPipe()` returns 2040, the Reynolds number below which flow in a round pipe counts as laminar.

**Not in Java:** `rm_friction_status_kind`, `rm_friction_status_input` and `rm_friction_status_name` of the C library have no Java method. The package reads a status code and turns it into an exception, so that a status code never reaches your code. Read the error kind and the input position from the exception.

### pipePressureDrop

**In plain words:** Gives you the whole answer for a full straight round pipe in one call: speed, Reynolds number, friction factor, pressure drop, head loss and pumping power. This function is in Rust, C, WebAssembly and Python now.

**Not in Java:** `rm_friction_pipe_pressure_drop` and `rm_friction_pipe_pressure_drop_f32` of the C library have no Java method. It gives a record of several results; the single functions that it joins are in this language. Use `onePhaseDp`, `frictionFactor` and `darcyWeisbach`.

### laminar


**In plain words:** Tells you the friction factor for slow, smooth flow. You need it when the Reynolds number is below about 2040.

**Java:** `FluidFriction.laminar(double re)` and `FluidFriction.laminar(float re)`. Both return a primitive of the same type as the inputs.

**Inputs:**

- `re`: the Reynolds number. No unit. It must be a finite number greater than 0.

**Result:** The Darcy friction factor, a number with no unit, greater than 0.

**It fails when:** `re` is not a finite number or is 0 or less (`ErrorKind.INVALID_INPUT`). It also fails when the formula gives no positive finite number (`ErrorKind.NO_VALUE`).

**Method:** It divides 64 by the Reynolds number.

### colebrook


**In plain words:** Tells you the friction factor for swirling flow in a pipe with a rough wall, from the standard Colebrook equation. Use it when you want the exact answer and not an estimate.

**Java:** `FluidFriction.colebrook(double re, double ed)` and `FluidFriction.colebrook(float re, float ed)`. Both return a primitive of the same type as the inputs.

**Inputs:**

- `re`: the Reynolds number. No unit. It must be a finite number greater than 0.
- `ed`: the relative roughness (roughness divided by diameter). No unit. It must be a finite number of 0 or more.

**Result:** The Darcy friction factor, a number with no unit, greater than 0.

**It fails when:** `re` or `ed` is not a finite number, `re` is 0 or less, or `ed` is less than 0 (`ErrorKind.INVALID_INPUT`). It also fails when the formula gives no positive finite number (`ErrorKind.NO_VALUE`).

**Method:** It solves the Colebrook equation with the Lambert W function.

### clamond


**In plain words:** Tells you the friction factor for swirling flow. It is almost as exact as `colebrook` and it is faster. It is the best choice for most work.

**Java:** `FluidFriction.clamond(double re, double ed)` and `FluidFriction.clamond(float re, float ed)`. Both return a primitive of the same type as the inputs.

**Inputs:**

- `re`: the Reynolds number. No unit. It must be a finite number greater than 0.
- `ed`: the relative roughness (roughness divided by diameter). No unit. It must be a finite number of 0 or more.

**Result:** The Darcy friction factor, a number with no unit, greater than 0.

**It fails when:** `re` or `ed` is not a finite number, `re` is 0 or less, or `ed` is less than 0 (`ErrorKind.INVALID_INPUT`). It also fails when the formula gives no positive finite number (`ErrorKind.NO_VALUE`).

**Method:** It solves the Colebrook equation with a short, fast series of steps (the method of Clamond).

### blasius


**In plain words:** Tells you the friction factor for swirling flow in a smooth pipe, with a simple formula. Use it when the wall is very smooth.

**Java:** `FluidFriction.blasius(double re)` and `FluidFriction.blasius(float re)`. Both return a primitive of the same type as the inputs.

**Inputs:**

- `re`: the Reynolds number. No unit. It must be a finite number greater than 0. The formula was made for 3000 to 200000.

**Result:** The Darcy friction factor, a number with no unit, greater than 0. It ignores the roughness.

**It fails when:** `re` is not a finite number or is 0 or less (`ErrorKind.INVALID_INPUT`). It also fails when the formula gives no positive finite number (`ErrorKind.NO_VALUE`).

**Method:** It divides 0.3164 by the fourth root of the Reynolds number.

### prandtlVonKarmanNikuradse


**In plain words:** Tells you the friction factor for swirling flow in a perfectly smooth pipe, from a well known equation. Use it when you need a smooth-pipe value that is more exact than `blasius`.

**Java:** `FluidFriction.prandtlVonKarmanNikuradse(double re)` and `FluidFriction.prandtlVonKarmanNikuradse(float re)`. Both return a primitive of the same type as the inputs.

**Inputs:**

- `re`: the Reynolds number. No unit. It must be a finite number greater than 0.

**Result:** The Darcy friction factor, a number with no unit, greater than 0. It ignores the roughness.

**It fails when:** `re` is not a finite number or is 0 or less (`ErrorKind.INVALID_INPUT`). It also fails when the formula gives no positive finite number (`ErrorKind.NO_VALUE`).

**Method:** It solves the Prandtl-von Karman-Nikuradse equation with the Lambert W function.

### vonKarman


**In plain words:** Tells you the friction factor for a very rough pipe when the flow is extremely fast. At that point only the roughness matters, and the speed does not.

**Java:** `FluidFriction.vonKarman(double ed)` and `FluidFriction.vonKarman(float ed)`. Both return a primitive of the same type as the inputs.

**Inputs:**

- `ed`: the relative roughness (roughness divided by diameter). No unit. It must be a finite number of 0 or more. The value 0 gives no result.

**Result:** The Darcy friction factor, a number with no unit, greater than 0.

**It fails when:** `ed` is not a finite number or is less than 0 (`ErrorKind.INVALID_INPUT`). It also fails when the formula gives no positive finite number, for example when `ed` is 0 (`ErrorKind.NO_VALUE`).

**Method:** It uses the von Karman equation, which depends only on the relative roughness.

### moody


**In plain words:** Tells you the friction factor for swirling flow in a rough pipe, with the formula of Moody (1947). You need it when you want to compare this formula with others, or to repeat a published result.

**Java:** `FluidFriction.moody(double re, double ed)` and `FluidFriction.moody(float re, float ed)`. Both return a primitive of the same type as the inputs.

**Inputs:**

- `re`: the Reynolds number. No unit. It must be a finite number greater than 0. Best range: 4000 to 100 million; roughness 0 to below 0.01.
- `ed`: the relative roughness (roughness divided by diameter). No unit. It must be a finite number of 0 or more.

**Result:** The Darcy friction factor, a number with no unit, greater than 0.

**It fails when:** `re` or `ed` is not a finite number, `re` is 0 or less, or `ed` is less than 0 (`ErrorKind.INVALID_INPUT`). It also fails when the formula gives no positive finite number (`ErrorKind.NO_VALUE`).

**Method:** It uses the formula of Moody (1947), written as one expression.

### alshul1952


**In plain words:** Tells you the friction factor for swirling flow in a rough pipe, with the formula of Alshul (1952). You need it when you want to compare this formula with others, or to repeat a published result.

**Java:** `FluidFriction.alshul1952(double re, double ed)` and `FluidFriction.alshul1952(float re, float ed)`. Both return a primitive of the same type as the inputs.

**Inputs:**

- `re`: the Reynolds number. No unit. It must be a finite number greater than 0. The author gave no range.
- `ed`: the relative roughness (roughness divided by diameter). No unit. It must be a finite number of 0 or more.

**Result:** The Darcy friction factor, a number with no unit, greater than 0.

**It fails when:** `re` or `ed` is not a finite number, `re` is 0 or less, or `ed` is less than 0 (`ErrorKind.INVALID_INPUT`). It also fails when the formula gives no positive finite number (`ErrorKind.NO_VALUE`).

**Method:** It uses the formula of Alshul (1952), written as one expression.

### wood1966


**In plain words:** Tells you the friction factor for swirling flow in a rough pipe, with the formula of Wood (1966). You need it when you want to compare this formula with others, or to repeat a published result.

**Java:** `FluidFriction.wood1966(double re, double ed)` and `FluidFriction.wood1966(float re, float ed)`. Both return a primitive of the same type as the inputs.

**Inputs:**

- `re`: the Reynolds number. No unit. It must be a finite number greater than 0. Best range: 4000 to 50 million; roughness 0.00001 to 0.04.
- `ed`: the relative roughness (roughness divided by diameter). No unit. It must be a finite number of 0 or more.

**Result:** The Darcy friction factor, a number with no unit, greater than 0.

**It fails when:** `re` or `ed` is not a finite number, `re` is 0 or less, or `ed` is less than 0 (`ErrorKind.INVALID_INPUT`). It also fails when the formula gives no positive finite number (`ErrorKind.NO_VALUE`).

**Method:** It uses the formula of Wood (1966), written as one expression.

### churchill1973


**In plain words:** Tells you the friction factor for swirling flow in a rough pipe, with the formula of Churchill (1973). You need it when you want to compare this formula with others, or to repeat a published result.

**Java:** `FluidFriction.churchill1973(double re, double ed)` and `FluidFriction.churchill1973(float re, float ed)`. Both return a primitive of the same type as the inputs.

**Inputs:**

- `re`: the Reynolds number. No unit. It must be a finite number greater than 0. The author gave no range.
- `ed`: the relative roughness (roughness divided by diameter). No unit. It must be a finite number of 0 or more.

**Result:** The Darcy friction factor, a number with no unit, greater than 0.

**It fails when:** `re` or `ed` is not a finite number, `re` is 0 or less, or `ed` is less than 0 (`ErrorKind.INVALID_INPUT`). It also fails when the formula gives no positive finite number (`ErrorKind.NO_VALUE`).

**Method:** It uses the formula of Churchill (1973), written as one expression.

### eck1973


**In plain words:** Tells you the friction factor for swirling flow in a rough pipe, with the formula of Eck (1973). You need it when you want to compare this formula with others, or to repeat a published result.

**Java:** `FluidFriction.eck1973(double re, double ed)` and `FluidFriction.eck1973(float re, float ed)`. Both return a primitive of the same type as the inputs.

**Inputs:**

- `re`: the Reynolds number. No unit. It must be a finite number greater than 0. The author gave no range.
- `ed`: the relative roughness (roughness divided by diameter). No unit. It must be a finite number of 0 or more.

**Result:** The Darcy friction factor, a number with no unit, greater than 0.

**It fails when:** `re` or `ed` is not a finite number, `re` is 0 or less, or `ed` is less than 0 (`ErrorKind.INVALID_INPUT`). It also fails when the formula gives no positive finite number (`ErrorKind.NO_VALUE`).

**Method:** It uses the formula of Eck (1973), written as one expression.

### jain1976


**In plain words:** Tells you the friction factor for swirling flow in a rough pipe, with the formula of Jain (1976). You need it when you want to compare this formula with others, or to repeat a published result.

**Java:** `FluidFriction.jain1976(double re, double ed)` and `FluidFriction.jain1976(float re, float ed)`. Both return a primitive of the same type as the inputs.

**Inputs:**

- `re`: the Reynolds number. No unit. It must be a finite number greater than 0. Best range: 5000 to 10 million; roughness 0.00004 to 0.05.
- `ed`: the relative roughness (roughness divided by diameter). No unit. It must be a finite number of 0 or more.

**Result:** The Darcy friction factor, a number with no unit, greater than 0.

**It fails when:** `re` or `ed` is not a finite number, `re` is 0 or less, or `ed` is less than 0 (`ErrorKind.INVALID_INPUT`). It also fails when the formula gives no positive finite number (`ErrorKind.NO_VALUE`).

**Method:** It uses the formula of Jain (1976), written as one expression.

### swameeJain1976


**In plain words:** Tells you the friction factor for swirling flow in a rough pipe, with the formula of Swamee and Jain (1976). You need it when you want to compare this formula with others, or to repeat a published result.

**Java:** `FluidFriction.swameeJain1976(double re, double ed)` and `FluidFriction.swameeJain1976(float re, float ed)`. Both return a primitive of the same type as the inputs.

**Inputs:**

- `re`: the Reynolds number. No unit. It must be a finite number greater than 0. Best range: 5000 to 100 million; roughness 0.000001 to 0.05.
- `ed`: the relative roughness (roughness divided by diameter). No unit. It must be a finite number of 0 or more.

**Result:** The Darcy friction factor, a number with no unit, greater than 0.

**It fails when:** `re` or `ed` is not a finite number, `re` is 0 or less, or `ed` is less than 0 (`ErrorKind.INVALID_INPUT`). It also fails when the formula gives no positive finite number (`ErrorKind.NO_VALUE`).

**Method:** It uses the formula of Swamee and Jain (1976), written as one expression.

### churchill1977


**In plain words:** Tells you the friction factor for swirling flow in a rough pipe, with the formula of Churchill (1977). You need it when you want to compare this formula with others, or to repeat a published result.

**Java:** `FluidFriction.churchill1977(double re, double ed)` and `FluidFriction.churchill1977(float re, float ed)`. Both return a primitive of the same type as the inputs.

**Inputs:**

- `re`: the Reynolds number. No unit. It must be a finite number greater than 0. The author gave no range.
- `ed`: the relative roughness (roughness divided by diameter). No unit. It must be a finite number of 0 or more.

**Result:** The Darcy friction factor, a number with no unit, greater than 0.

**It fails when:** `re` or `ed` is not a finite number, `re` is 0 or less, or `ed` is less than 0 (`ErrorKind.INVALID_INPUT`). It also fails when the formula gives no positive finite number (`ErrorKind.NO_VALUE`).

**Method:** It uses the formula of Churchill (1977), written as one expression.

### chen1979


**In plain words:** Tells you the friction factor for swirling flow in a rough pipe, with the formula of Chen (1979). You need it when you want to compare this formula with others, or to repeat a published result.

**Java:** `FluidFriction.chen1979(double re, double ed)` and `FluidFriction.chen1979(float re, float ed)`. Both return a primitive of the same type as the inputs.

**Inputs:**

- `re`: the Reynolds number. No unit. It must be a finite number greater than 0. Best range: 4000 to 400 million; roughness 0.0000001 to 0.05.
- `ed`: the relative roughness (roughness divided by diameter). No unit. It must be a finite number of 0 or more.

**Result:** The Darcy friction factor, a number with no unit, greater than 0.

**It fails when:** `re` or `ed` is not a finite number, `re` is 0 or less, or `ed` is less than 0 (`ErrorKind.INVALID_INPUT`). It also fails when the formula gives no positive finite number (`ErrorKind.NO_VALUE`).

**Method:** It uses the formula of Chen (1979), written as one expression.

### round1980


**In plain words:** Tells you the friction factor for swirling flow in a rough pipe, with the formula of Round (1980). You need it when you want to compare this formula with others, or to repeat a published result.

**Java:** `FluidFriction.round1980(double re, double ed)` and `FluidFriction.round1980(float re, float ed)`. Both return a primitive of the same type as the inputs.

**Inputs:**

- `re`: the Reynolds number. No unit. It must be a finite number greater than 0. Best range: 4000 to 400 million; roughness 0 to 0.05.
- `ed`: the relative roughness (roughness divided by diameter). No unit. It must be a finite number of 0 or more.

**Result:** The Darcy friction factor, a number with no unit, greater than 0.

**It fails when:** `re` or `ed` is not a finite number, `re` is 0 or less, or `ed` is less than 0 (`ErrorKind.INVALID_INPUT`). It also fails when the formula gives no positive finite number (`ErrorKind.NO_VALUE`).

**Method:** It uses the formula of Round (1980), written as one expression.

### shacham1980


**In plain words:** Tells you the friction factor for swirling flow in a rough pipe, with the formula of Shacham (1980). You need it when you want to compare this formula with others, or to repeat a published result.

**Java:** `FluidFriction.shacham1980(double re, double ed)` and `FluidFriction.shacham1980(float re, float ed)`. Both return a primitive of the same type as the inputs.

**Inputs:**

- `re`: the Reynolds number. No unit. It must be a finite number greater than 0. Best range: 4000 to 400 million.
- `ed`: the relative roughness (roughness divided by diameter). No unit. It must be a finite number of 0 or more.

**Result:** The Darcy friction factor, a number with no unit, greater than 0.

**It fails when:** `re` or `ed` is not a finite number, `re` is 0 or less, or `ed` is less than 0 (`ErrorKind.INVALID_INPUT`). It also fails when the formula gives no positive finite number (`ErrorKind.NO_VALUE`).

**Method:** It uses the formula of Shacham (1980), written as one expression.

### barr1981


**In plain words:** Tells you the friction factor for swirling flow in a rough pipe, with the formula of Barr (1981). You need it when you want to compare this formula with others, or to repeat a published result.

**Java:** `FluidFriction.barr1981(double re, double ed)` and `FluidFriction.barr1981(float re, float ed)`. Both return a primitive of the same type as the inputs.

**Inputs:**

- `re`: the Reynolds number. No unit. It must be a finite number greater than 0. The author gave no range.
- `ed`: the relative roughness (roughness divided by diameter). No unit. It must be a finite number of 0 or more.

**Result:** The Darcy friction factor, a number with no unit, greater than 0.

**It fails when:** `re` or `ed` is not a finite number, `re` is 0 or less, or `ed` is less than 0 (`ErrorKind.INVALID_INPUT`). It also fails when the formula gives no positive finite number (`ErrorKind.NO_VALUE`).

**Method:** It uses the formula of Barr (1981), written as one expression.

### zigrangSylvester1


**In plain words:** Tells you the friction factor for swirling flow in a rough pipe, with the formula of Zigrang and Sylvester (1982), first formula. You need it when you want to compare this formula with others, or to repeat a published result.

**Java:** `FluidFriction.zigrangSylvester1(double re, double ed)` and `FluidFriction.zigrangSylvester1(float re, float ed)`. Both return a primitive of the same type as the inputs.

**Inputs:**

- `re`: the Reynolds number. No unit. It must be a finite number greater than 0. Best range: 4000 to 100 million; roughness 0.00004 to 0.05.
- `ed`: the relative roughness (roughness divided by diameter). No unit. It must be a finite number of 0 or more.

**Result:** The Darcy friction factor, a number with no unit, greater than 0.

**It fails when:** `re` or `ed` is not a finite number, `re` is 0 or less, or `ed` is less than 0 (`ErrorKind.INVALID_INPUT`). It also fails when the formula gives no positive finite number (`ErrorKind.NO_VALUE`).

**Method:** It uses the formula of Zigrang and Sylvester (1982), first formula, written as one expression.

### zigrangSylvester2


**In plain words:** Tells you the friction factor for swirling flow in a rough pipe, with the formula of Zigrang and Sylvester (1982), second formula. You need it when you want to compare this formula with others, or to repeat a published result.

**Java:** `FluidFriction.zigrangSylvester2(double re, double ed)` and `FluidFriction.zigrangSylvester2(float re, float ed)`. Both return a primitive of the same type as the inputs.

**Inputs:**

- `re`: the Reynolds number. No unit. It must be a finite number greater than 0. Best range: 4000 to 100 million; roughness 0.00004 to 0.05.
- `ed`: the relative roughness (roughness divided by diameter). No unit. It must be a finite number of 0 or more.

**Result:** The Darcy friction factor, a number with no unit, greater than 0.

**It fails when:** `re` or `ed` is not a finite number, `re` is 0 or less, or `ed` is less than 0 (`ErrorKind.INVALID_INPUT`). It also fails when the formula gives no positive finite number (`ErrorKind.NO_VALUE`).

**Method:** It uses the formula of Zigrang and Sylvester (1982), second formula, written as one expression.

### haaland


**In plain words:** Tells you the friction factor for swirling flow in a rough pipe, with the formula of Haaland (1983). You need it when you want to compare this formula with others, or to repeat a published result.

**Java:** `FluidFriction.haaland(double re, double ed)` and `FluidFriction.haaland(float re, float ed)`. Both return a primitive of the same type as the inputs.

**Inputs:**

- `re`: the Reynolds number. No unit. It must be a finite number greater than 0. Best range: 4000 to 100 million; roughness 0.000001 to 0.05.
- `ed`: the relative roughness (roughness divided by diameter). No unit. It must be a finite number of 0 or more.

**Result:** The Darcy friction factor, a number with no unit, greater than 0.

**It fails when:** `re` or `ed` is not a finite number, `re` is 0 or less, or `ed` is less than 0 (`ErrorKind.INVALID_INPUT`). It also fails when the formula gives no positive finite number (`ErrorKind.NO_VALUE`).

**Method:** It uses the formula of Haaland (1983), written as one expression.

### serghides1


**In plain words:** Tells you the friction factor for swirling flow in a rough pipe, with the formula of Serghides (1984), first formula. You need it when you want to compare this formula with others, or to repeat a published result.

**Java:** `FluidFriction.serghides1(double re, double ed)` and `FluidFriction.serghides1(float re, float ed)`. Both return a primitive of the same type as the inputs.

**Inputs:**

- `re`: the Reynolds number. No unit. It must be a finite number greater than 0. The author gave no range.
- `ed`: the relative roughness (roughness divided by diameter). No unit. It must be a finite number of 0 or more.

**Result:** The Darcy friction factor, a number with no unit, greater than 0.

**It fails when:** `re` or `ed` is not a finite number, `re` is 0 or less, or `ed` is less than 0 (`ErrorKind.INVALID_INPUT`). It also fails when the formula gives no positive finite number (`ErrorKind.NO_VALUE`).

**Method:** It uses the formula of Serghides (1984), first formula, written as one expression.

### serghides2


**In plain words:** Tells you the friction factor for swirling flow in a rough pipe, with the formula of Serghides (1984), second formula. You need it when you want to compare this formula with others, or to repeat a published result.

**Java:** `FluidFriction.serghides2(double re, double ed)` and `FluidFriction.serghides2(float re, float ed)`. Both return a primitive of the same type as the inputs.

**Inputs:**

- `re`: the Reynolds number. No unit. It must be a finite number greater than 0. The author gave no range.
- `ed`: the relative roughness (roughness divided by diameter). No unit. It must be a finite number of 0 or more.

**Result:** The Darcy friction factor, a number with no unit, greater than 0.

**It fails when:** `re` or `ed` is not a finite number, `re` is 0 or less, or `ed` is less than 0 (`ErrorKind.INVALID_INPUT`). It also fails when the formula gives no positive finite number (`ErrorKind.NO_VALUE`).

**Method:** It uses the formula of Serghides (1984), second formula, written as one expression.

### tsal1989


**In plain words:** Tells you the friction factor for swirling flow in a rough pipe, with the formula of Tsal (1989). You need it when you want to compare this formula with others, or to repeat a published result.

**Java:** `FluidFriction.tsal1989(double re, double ed)` and `FluidFriction.tsal1989(float re, float ed)`. Both return a primitive of the same type as the inputs.

**Inputs:**

- `re`: the Reynolds number. No unit. It must be a finite number greater than 0. Best range: 4000 to 100 million; roughness 0 to 0.05.
- `ed`: the relative roughness (roughness divided by diameter). No unit. It must be a finite number of 0 or more.

**Result:** The Darcy friction factor, a number with no unit, greater than 0.

**It fails when:** `re` or `ed` is not a finite number, `re` is 0 or less, or `ed` is less than 0 (`ErrorKind.INVALID_INPUT`). It also fails when the formula gives no positive finite number (`ErrorKind.NO_VALUE`).

**Method:** It uses the formula of Tsal (1989), written as one expression.

### manadilli1997


**In plain words:** Tells you the friction factor for swirling flow in a rough pipe, with the formula of Manadilli (1997). You need it when you want to compare this formula with others, or to repeat a published result.

**Java:** `FluidFriction.manadilli1997(double re, double ed)` and `FluidFriction.manadilli1997(float re, float ed)`. Both return a primitive of the same type as the inputs.

**Inputs:**

- `re`: the Reynolds number. No unit. It must be a finite number greater than 0. Best range: 5245 to 100 million; roughness 0 to 0.05.
- `ed`: the relative roughness (roughness divided by diameter). No unit. It must be a finite number of 0 or more.

**Result:** The Darcy friction factor, a number with no unit, greater than 0.

**It fails when:** `re` or `ed` is not a finite number, `re` is 0 or less, or `ed` is less than 0 (`ErrorKind.INVALID_INPUT`). It also fails when the formula gives no positive finite number (`ErrorKind.NO_VALUE`).

**Method:** It uses the formula of Manadilli (1997), written as one expression.

### romeo2002


**In plain words:** Tells you the friction factor for swirling flow in a rough pipe, with the formula of Romeo (2002). You need it when you want to compare this formula with others, or to repeat a published result.

**Java:** `FluidFriction.romeo2002(double re, double ed)` and `FluidFriction.romeo2002(float re, float ed)`. Both return a primitive of the same type as the inputs.

**Inputs:**

- `re`: the Reynolds number. No unit. It must be a finite number greater than 0. Best range: 3000 to 150 million; roughness 0 to 0.05.
- `ed`: the relative roughness (roughness divided by diameter). No unit. It must be a finite number of 0 or more.

**Result:** The Darcy friction factor, a number with no unit, greater than 0.

**It fails when:** `re` or `ed` is not a finite number, `re` is 0 or less, or `ed` is less than 0 (`ErrorKind.INVALID_INPUT`). It also fails when the formula gives no positive finite number (`ErrorKind.NO_VALUE`).

**Method:** It uses the formula of Romeo (2002), written as one expression.

### sonnadGoudar2006


**In plain words:** Tells you the friction factor for swirling flow in a rough pipe, with the formula of Sonnad and Goudar (2006). You need it when you want to compare this formula with others, or to repeat a published result.

**Java:** `FluidFriction.sonnadGoudar2006(double re, double ed)` and `FluidFriction.sonnadGoudar2006(float re, float ed)`. Both return a primitive of the same type as the inputs.

**Inputs:**

- `re`: the Reynolds number. No unit. It must be a finite number greater than 0. Best range: 4000 to 100 million; roughness 0.000001 to 0.05.
- `ed`: the relative roughness (roughness divided by diameter). No unit. It must be a finite number of 0 or more.

**Result:** The Darcy friction factor, a number with no unit, greater than 0.

**It fails when:** `re` or `ed` is not a finite number, `re` is 0 or less, or `ed` is less than 0 (`ErrorKind.INVALID_INPUT`). It also fails when the formula gives no positive finite number (`ErrorKind.NO_VALUE`).

**Method:** It uses the formula of Sonnad and Goudar (2006), written as one expression.

### raoKumar2007


**In plain words:** Tells you the friction factor for swirling flow in a rough pipe, with the formula of Rao and Kumar (2007). You need it when you want to compare this formula with others, or to repeat a published result.

**Java:** `FluidFriction.raoKumar2007(double re, double ed)` and `FluidFriction.raoKumar2007(float re, float ed)`. Both return a primitive of the same type as the inputs.

**Inputs:**

- `re`: the Reynolds number. No unit. It must be a finite number greater than 0. The author gave no range.
- `ed`: the relative roughness (roughness divided by diameter). No unit. It must be a finite number of 0 or more.

**Result:** The Darcy friction factor, a number with no unit, greater than 0.

**It fails when:** `re` or `ed` is not a finite number, `re` is 0 or less, or `ed` is less than 0 (`ErrorKind.INVALID_INPUT`). It also fails when the formula gives no positive finite number (`ErrorKind.NO_VALUE`).

**Method:** It uses the formula of Rao and Kumar (2007), written as one expression.

### buzzelli2008


**In plain words:** Tells you the friction factor for swirling flow in a rough pipe, with the formula of Buzzelli (2008). You need it when you want to compare this formula with others, or to repeat a published result.

**Java:** `FluidFriction.buzzelli2008(double re, double ed)` and `FluidFriction.buzzelli2008(float re, float ed)`. Both return a primitive of the same type as the inputs.

**Inputs:**

- `re`: the Reynolds number. No unit. It must be a finite number greater than 0. The author gave no range.
- `ed`: the relative roughness (roughness divided by diameter). No unit. It must be a finite number of 0 or more.

**Result:** The Darcy friction factor, a number with no unit, greater than 0.

**It fails when:** `re` or `ed` is not a finite number, `re` is 0 or less, or `ed` is less than 0 (`ErrorKind.INVALID_INPUT`). It also fails when the formula gives no positive finite number (`ErrorKind.NO_VALUE`).

**Method:** It uses the formula of Buzzelli (2008), written as one expression.

### avciKaragoz2009


**In plain words:** Tells you the friction factor for swirling flow in a rough pipe, with the formula of Avci and Karagoz (2009). You need it when you want to compare this formula with others, or to repeat a published result.

**Java:** `FluidFriction.avciKaragoz2009(double re, double ed)` and `FluidFriction.avciKaragoz2009(float re, float ed)`. Both return a primitive of the same type as the inputs.

**Inputs:**

- `re`: the Reynolds number. No unit. It must be a finite number greater than 0. The author gave no range.
- `ed`: the relative roughness (roughness divided by diameter). No unit. It must be a finite number of 0 or more.

**Result:** The Darcy friction factor, a number with no unit, greater than 0.

**It fails when:** `re` or `ed` is not a finite number, `re` is 0 or less, or `ed` is less than 0 (`ErrorKind.INVALID_INPUT`). It also fails when the formula gives no positive finite number (`ErrorKind.NO_VALUE`).

**Method:** It uses the formula of Avci and Karagoz (2009), written as one expression.

### papaevangelo2010


**In plain words:** Tells you the friction factor for swirling flow in a rough pipe, with the formula of Papaevangelo (2010). You need it when you want to compare this formula with others, or to repeat a published result.

**Java:** `FluidFriction.papaevangelo2010(double re, double ed)` and `FluidFriction.papaevangelo2010(float re, float ed)`. Both return a primitive of the same type as the inputs.

**Inputs:**

- `re`: the Reynolds number. No unit. It must be a finite number greater than 0. Best range: 10000 to 10 million; roughness 0.00001 to 0.001.
- `ed`: the relative roughness (roughness divided by diameter). No unit. It must be a finite number of 0 or more.

**Result:** The Darcy friction factor, a number with no unit, greater than 0.

**It fails when:** `re` or `ed` is not a finite number, `re` is 0 or less, or `ed` is less than 0 (`ErrorKind.INVALID_INPUT`). It also fails when the formula gives no positive finite number (`ErrorKind.NO_VALUE`).

**Method:** It uses the formula of Papaevangelo (2010), written as one expression.

### brkic2011_1


**In plain words:** Tells you the friction factor for swirling flow in a rough pipe, with the formula of Brkic (2011), first formula. You need it when you want to compare this formula with others, or to repeat a published result.

**Java:** `FluidFriction.brkic2011_1(double re, double ed)` and `FluidFriction.brkic2011_1(float re, float ed)`. Both return a primitive of the same type as the inputs.

**Inputs:**

- `re`: the Reynolds number. No unit. It must be a finite number greater than 0. The author gave no range.
- `ed`: the relative roughness (roughness divided by diameter). No unit. It must be a finite number of 0 or more.

**Result:** The Darcy friction factor, a number with no unit, greater than 0.

**It fails when:** `re` or `ed` is not a finite number, `re` is 0 or less, or `ed` is less than 0 (`ErrorKind.INVALID_INPUT`). It also fails when the formula gives no positive finite number (`ErrorKind.NO_VALUE`).

**Method:** It uses the formula of Brkic (2011), first formula, written as one expression.

### brkic2011_2


**In plain words:** Tells you the friction factor for swirling flow in a rough pipe, with the formula of Brkic (2011), second formula. You need it when you want to compare this formula with others, or to repeat a published result.

**Java:** `FluidFriction.brkic2011_2(double re, double ed)` and `FluidFriction.brkic2011_2(float re, float ed)`. Both return a primitive of the same type as the inputs.

**Inputs:**

- `re`: the Reynolds number. No unit. It must be a finite number greater than 0. The author gave no range.
- `ed`: the relative roughness (roughness divided by diameter). No unit. It must be a finite number of 0 or more.

**Result:** The Darcy friction factor, a number with no unit, greater than 0.

**It fails when:** `re` or `ed` is not a finite number, `re` is 0 or less, or `ed` is less than 0 (`ErrorKind.INVALID_INPUT`). It also fails when the formula gives no positive finite number (`ErrorKind.NO_VALUE`).

**Method:** It uses the formula of Brkic (2011), second formula, written as one expression.

### fang2011


**In plain words:** Tells you the friction factor for swirling flow in a rough pipe, with the formula of Fang (2011). You need it when you want to compare this formula with others, or to repeat a published result.

**Java:** `FluidFriction.fang2011(double re, double ed)` and `FluidFriction.fang2011(float re, float ed)`. Both return a primitive of the same type as the inputs.

**Inputs:**

- `re`: the Reynolds number. No unit. It must be a finite number greater than 0. Best range: 3000 to 100 million; roughness 0 to 0.05.
- `ed`: the relative roughness (roughness divided by diameter). No unit. It must be a finite number of 0 or more.

**Result:** The Darcy friction factor, a number with no unit, greater than 0.

**It fails when:** `re` or `ed` is not a finite number, `re` is 0 or less, or `ed` is less than 0 (`ErrorKind.INVALID_INPUT`). It also fails when the formula gives no positive finite number (`ErrorKind.NO_VALUE`).

**Method:** It uses the formula of Fang (2011), written as one expression.

### frictionFactor


**In plain words:** Tells you the friction factor when you do not care which formula is used. It uses the smooth-flow formula for slow flow and the Clamond solution for fast flow.

**Java:** `FluidFriction.frictionFactor(double re, double ed)` and `FluidFriction.frictionFactor(float re, float ed)`. Both return a primitive of the same type as the inputs.

**Inputs:**

- `re`: the Reynolds number. No unit. It must be a finite number greater than 0.
- `ed`: the relative roughness (roughness divided by diameter). No unit. It must be a finite number of 0 or more.

**Result:** The Darcy friction factor, a number with no unit, greater than 0.

**It fails when:** `re` or `ed` is not a finite number, `re` is 0 or less, or `ed` is less than 0 (`ErrorKind.INVALID_INPUT`). It also fails when the formula gives no positive finite number (`ErrorKind.NO_VALUE`).

**Method:** It calls `friction_factor_with` with the method `Clamond`.

### frictionFactorWith


**In plain words:** Tells you the friction factor with the method that you pick. Use it when you want to compare methods or to repeat the work of a book.

**Java:** `FluidFriction.frictionFactorWith(Method method, double re, double ed)` and `FluidFriction.frictionFactorWith(Method method, float re, float ed)`. Both return a primitive of the same type as the inputs.

**Inputs:**

- `method`: one value of `Method`, for example `Method::Moody`.
- `re`: the Reynolds number. No unit. It must be a finite number greater than 0.
- `ed`: the relative roughness (roughness divided by diameter). No unit. It must be a finite number of 0 or more. The function checks both inputs, even when the method does not use `ed`.

**Result:** The Darcy friction factor, a number with no unit, greater than 0. Below the Reynolds number 2040 every method gives the laminar value.

**It fails when:** `re` or `ed` is not a finite number, `re` is 0 or less, or `ed` is less than 0 (`ErrorKind.INVALID_INPUT`). It also fails when the formula gives no positive finite number (`ErrorKind.NO_VALUE`).

**Method:** It checks the inputs, uses the laminar formula below 2040, and calls the chosen function above it.

### darcyWeisbach


**In plain words:** Tells you how much pressure the fluid loses along a pipe, when you already know the friction factor and the speed.

**Java:** `FluidFriction.darcyWeisbach(double fd, double l, double d, double rho, double v)` and `FluidFriction.darcyWeisbach(float fd, float l, float d, float rho, float v)`. Both return a primitive of the same type as the inputs.

**Inputs:**

- `fd`: the Darcy friction factor. No unit. It must be finite and greater than 0.
- `l`: the pipe length in m. It must be finite and greater than 0.
- `d`: the inside diameter in m. It must be finite and greater than 0.
- `rho`: the fluid density in kg/m3. It must be finite and greater than 0.
- `v`: the mean speed in m/s. It must be finite and 0 or more.

**Result:** The pressure drop in Pa, greater than 0.

**It fails when:** `fd`, `l`, `d` or `rho` is not finite or is 0 or less, or `v` is not finite or is less than 0 (`ErrorKind.INVALID_INPUT`). It also fails when the result is not positive and finite, for example when `v` is 0 (`ErrorKind.NO_VALUE`).

**Method:** It multiplies the friction factor, the length divided by the diameter, and half of the density times the speed squared.

### onePhaseDp


**In plain words:** Tells you how much pressure a single liquid or gas loses along a round pipe, when you know how much flows and what the fluid is.

**Java:** `FluidFriction.onePhaseDp(double m, double rho, double mu, double d, double roughness, double l)` and `FluidFriction.onePhaseDp(float m, float rho, float mu, float d, float roughness, float l)`. Both return a primitive of the same type as the inputs.

**Inputs:**

- `m`: the mass flow in kg/s. It must be finite and greater than 0.
- `rho`: the fluid density in kg/m3. It must be finite and greater than 0.
- `mu`: the dynamic viscosity in Pa s. It must be finite and greater than 0.
- `d`: the inside diameter in m. It must be finite and greater than 0.
- `roughness`: the wall roughness in m (not divided by the diameter). It must be finite and 0 or more. Use 0 for a smooth pipe.
- `l`: the pipe length in m. It must be finite and greater than 0.

**Result:** The pressure drop in Pa, greater than 0.

**It fails when:** An input is outside its range (`ErrorKind.INVALID_INPUT`). It also fails when a value that the function works out, such as the speed, is not finite, or when the result is not positive and finite (`ErrorKind.NO_VALUE`).

**Method:** It works out the speed and the Reynolds number, finds the friction factor with `frictionFactor`, and then uses `darcyWeisbach`.

### rectangularLaminarProduct

**In plain words:** Gives the Darcy friction factor times Reynolds number for smooth layers of flow in a rectangular duct.

**Java:** `FluidFriction.rectangularLaminarProduct(double aspectRatio)` and `FluidFriction.rectangularLaminarProduct(float aspectRatio)`. Both return a primitive of the same type as the inputs.

**Inputs:**

- `aspectRatio`: the smaller side divided by the larger side, from 0 to 1.

**Result:** The friction factor times Reynolds number, no unit.

**Errors:** A bad input throws `FluidFrictionException` with kind `INVALID_INPUT`.

**Example:** `FluidFriction.rectangularLaminarProduct(0.5)` returns `62.192224586431784`.

### annularLaminarProduct

**In plain words:** Gives the Darcy friction factor times Reynolds number for smooth layers of flow between concentric round walls.

**Java:** `FluidFriction.annularLaminarProduct(double radiusRatio)` and `FluidFriction.annularLaminarProduct(float radiusRatio)`. Both return a primitive of the same type as the inputs.

**Inputs:**

- `radiusRatio`: the inner radius divided by the outer radius, from 0 up to but excluding 1.

**Result:** The friction factor times Reynolds number, no unit.

**Errors:** A bad input throws `FluidFrictionException` with kind `INVALID_INPUT`.

**Example:** `FluidFriction.annularLaminarProduct(0.5)` returns `95.25016063645108`.

### rectangularHydraulicDiameter

**In plain words:** Turns the width and height of a rectangular duct into its hydraulic diameter.

**Java:** `FluidFriction.rectangularHydraulicDiameter(double width, double height)` and `FluidFriction.rectangularHydraulicDiameter(float width, float height)`. Both return a primitive of the same type as the inputs.

**Inputs:**

- `width`: the width in m.
- `height`: the height in m.

**Result:** The hydraulic diameter in m.

**Errors:** A bad input throws `FluidFrictionException` with kind `INVALID_INPUT`.

**Example:** `FluidFriction.rectangularHydraulicDiameter(2.0, 1.0)` returns `1.3333333333333333`.

### annularHydraulicDiameter

**In plain words:** Gives the hydraulic diameter of the space between concentric round walls.

**Java:** `FluidFriction.annularHydraulicDiameter(double innerRadius, double outerRadius)` and `FluidFriction.annularHydraulicDiameter(float innerRadius, float outerRadius)`. Both return a primitive of the same type as the inputs.

**Inputs:**

- `innerRadius`: the inner radius in m.
- `outerRadius`: the outer radius in m.

**Result:** The hydraulic diameter in m.

**Errors:** A bad input throws `FluidFrictionException` with kind `INVALID_INPUT`.

**Example:** `FluidFriction.annularHydraulicDiameter(1.0, 2.0)` returns `2.0`.

## Errors

When the C library rejects an input or has no value, the method throws `FluidFrictionException`. It is an unchecked exception. It has these fields:

- `kind()`: an `ErrorKind`: `INVALID_INPUT`, `NO_VALUE`, `NULL_POINTER`, `PANIC`, `UNKNOWN_ERROR`, `UNKNOWN_METHOD` or `UNKNOWN`.
- `inputIndex()`: the zero-based position of the invalid input, or -1 when the library names none. In the example, `colebrook(-1.0, 0.0)` fails at input 0 because `re` is not greater than 0.
- `kindName()`: the text name that the C library gives to the kind, for example `invalid_input`.

The process does not stop. Catch the exception and go on.

## Threads and memory

Every call uses its own confined arena and keeps no memory after the call. The methods can run from more than one thread at the same time, because the C functions have no shared state.

## Release notes

Version 0.1.2 is the first Java release. Read the [change log](https://github.com/ricemath/ricemath-fluid-friction/blob/main/CHANGELOG.md) for the changes.

## Documentation

- https://github.com/ricemath/ricemath-fluid-friction/tree/main/java

Ask a question or report a fault on the [issues page](https://github.com/ricemath/ricemath-fluid-friction/issues).

Not in this language: alshul_1952_propagate, alshul_1952_u, avci_karagoz_2009_propagate, avci_karagoz_2009_u, barr_1981_propagate, barr_1981_u, blasius_propagate, blasius_u, brkic_2011_1_propagate, brkic_2011_1_u, brkic_2011_2_propagate, brkic_2011_2_u, buzzelli_2008_propagate, buzzelli_2008_u, chen_1979_propagate, chen_1979_u, churchill_1973_propagate, churchill_1973_u, churchill_1977_propagate, churchill_1977_u, clamond_propagate, clamond_u, colebrook_propagate, colebrook_u, darcy_weisbach_propagate, darcy_weisbach_u, eck_1973_propagate, eck_1973_u, fang_2011_propagate, fang_2011_u, friction_factor_propagate, friction_factor_u, friction_factor_with_propagate, friction_factor_with_u, haaland_propagate, haaland_u, jain_1976_propagate, jain_1976_u, laminar_propagate, laminar_u, manadilli_1997_propagate, manadilli_1997_u, moody_propagate, moody_u, one_phase_dp_propagate, one_phase_dp_u, papaevangelo_2010_propagate, papaevangelo_2010_u, prandtl_von_karman_nikuradse_propagate, prandtl_von_karman_nikuradse_u, rao_kumar_2007_propagate, rao_kumar_2007_u, romeo_2002_propagate, romeo_2002_u, round_1980_propagate, round_1980_u, serghides_1_propagate, serghides_1_u, serghides_2_propagate, serghides_2_u, shacham_1980_propagate, shacham_1980_u, sonnad_goudar_2006_propagate, sonnad_goudar_2006_u, swamee_jain_1976_propagate, swamee_jain_1976_u, tsal_1989_propagate, tsal_1989_u, von_karman_propagate, von_karman_u, wood_1966_propagate, wood_1966_u, zigrang_sylvester_1_propagate, zigrang_sylvester_1_u, zigrang_sylvester_2_propagate, zigrang_sylvester_2_u

---
**[justanyone.com](https://justanyone.com)** is the home page of Kevin J. Rice, who makes this library.

Copyright (c) 2026 Kevin J. Rice. Licensed under the [MIT licence](https://github.com/ricemath/ricemath-fluid-friction/blob/main/LICENSE-MIT) or the [Apache Licence 2.0](https://github.com/ricemath/ricemath-fluid-friction/blob/main/LICENSE-APACHE), at your option.

<!-- user-page -->
