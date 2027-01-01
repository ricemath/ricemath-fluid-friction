# ricemath-fluid-friction

**Languages:** [Rust](https://github.com/ricemath/ricemath-fluid-friction/blob/main/README.md) | [Go](https://github.com/ricemath/ricemath-fluid-friction/blob/main/go/README.md) | [Python](https://github.com/ricemath/ricemath-fluid-friction/blob/main/python/README.md) | [JavaScript and TypeScript](https://github.com/ricemath/ricemath-fluid-friction/blob/main/wasm/js/README.md) | [C](https://github.com/ricemath/ricemath-fluid-friction/blob/main/docs/c-api.md) | [R](https://github.com/ricemath/ricemath-fluid-friction/blob/main/r/README.md) | [Perl](https://github.com/ricemath/ricemath-fluid-friction/blob/main/docs/perl.md) | [Java](https://github.com/ricemath/ricemath-fluid-friction/blob/main/java/README.md) | [Ada](https://github.com/ricemath/ricemath-fluid-friction/blob/main/docs/ada.md) | [Kotlin](https://github.com/ricemath/ricemath-fluid-friction/blob/main/kotlin/README.md) | [Fortran](https://github.com/ricemath/ricemath-fluid-friction/blob/main/fortran/README.md) | [MATLAB and Octave](https://github.com/ricemath/ricemath-fluid-friction/blob/main/docs/matlab.md) | [C# and .NET](https://github.com/ricemath/ricemath-fluid-friction/blob/main/csharp/README.md) | [Excel](https://github.com/ricemath/ricemath-fluid-friction/blob/main/docs/excel.md) | [PHP](https://github.com/ricemath/ricemath-fluid-friction/blob/main/php/README.md) | [Swift](https://github.com/ricemath/ricemath-fluid-friction/blob/main/swift/README.md) | [Visual Basic](https://github.com/ricemath/ricemath-fluid-friction/blob/main/vb/README.md) | [COBOL](https://github.com/ricemath/ricemath-fluid-friction/blob/main/cobol/README.md)

Water, oil and air rub against the wall of a pipe when they flow. This rubbing wastes some of the push that moves the fluid. This library tells you how strong the rubbing is. It gives you one number, the *friction factor*. It can also turn that number into a *pressure drop*, which is the pressure that the fluid loses along the pipe. An engineer who sizes a pump, a plumber who picks a pipe size, and a student who does homework can all use it. For example, you can ask: "Water flows at 10 kg every second in a smooth pipe that is 0.1 m wide and 1 m long. How much pressure does it lose?" The answer is about 63.4 Pa.

This crate is for engineers and scientists who model single-phase flow in round pipes. It has laminar flow, Colebrook, Clamond, Blasius, the smooth-pipe and rough-pipe laws, and the 28 explicit correlations of fluids.

- Each function accepts `f32` and `f64`.
- The crate works without `std`: disable the default `std` feature.
- It allocates no memory.
- The default build has no unsafe code.
- Results have the same bits on every platform, because all transcendental math uses `libm`.
- It has two dependencies: `libm` and the shared number crate `ricemath-core` (alias `num_core`). The measured-value type (`Measured`) comes from that crate, so one value can go into any ricemath library.

## Install

Add the crate with Cargo:

```sh
cargo add ricemath-fluid-friction
```

Or add this line to the `[dependencies]` section of your Cargo.toml:

```toml
ricemath-fluid-friction = "0.1"
```

- The crate is on crates.io. Read CHANGELOG.md in the repository for the changes in each release.
- The crate needs Rust 1.85 or later (edition 2024).
- It builds on every platform that Rust supports. For `no_std`, add `default-features = false` to the dependency entry.
- For the SIMD batch kernels, use `cargo add ricemath-fluid-friction --features simd`.

Import the functions from the crate root:

```rust
use ricemath_fluid_friction::{friction_factor, one_phase_dp};
```

The same library is also in other languages. The Languages line at the top links to each page.

- Python: `pip install pyrmathfluidfriction` (PyPI).
- JavaScript and TypeScript: `npm install @ricemath/fluid-friction` (npm). It needs Node 22 or later.
- Ada: native Ada 2022 port. If the registry does not have this version, build it from the source; the steps are on the Ada page. See [the Ada page](https://github.com/ricemath/ricemath-fluid-friction/blob/main/docs/ada.md).
- Go: install with `go get ricemath.com/fluid-friction@latest`. The package page is https://pkg.go.dev/ricemath.com/fluid-friction. See [the Go page](https://github.com/ricemath/ricemath-fluid-friction/blob/main/docs/go.md).
- Perl: install with `cpanm Math::RiceMath::FluidFriction`. See [the Perl page](https://github.com/ricemath/ricemath-fluid-friction/blob/main/docs/perl.md#install-from-cpan). You can also build it from a checkout.
- C, MATLAB and Octave, Excel: build them from a checkout, as their pages show.

Worked examples from daily pipe work: [docs/pages/examples.md](https://github.com/ricemath/ricemath-fluid-friction/blob/main/docs/pages/examples.md).

## Quick start

This program gets a result. It finds the Darcy friction factor for Reynolds number 100000 and relative roughness 0.0001.

```rust
use ricemath_fluid_friction::{Error, friction_factor};

fn main() -> Result<(), Error> {
    let fd = friction_factor(1e5_f64, 1e-4)?;
    println!("{fd:.6}");
    Ok(())
}
```

```text
0.018514
```

This program shows an error. The Reynolds number is not positive, so the function gives `Error::InvalidInput`.

```rust
use ricemath_fluid_friction::{Error, friction_factor};

fn main() {
    let result: Result<f64, Error> = friction_factor(-1.0, 1e-4);
    match result {
        Ok(fd) => println!("{fd:.6}"),
        Err(error) => println!("{error}"),
    }
}
```

```text
invalid input re: must be finite and greater than 0
```

### Guides

Use the [guide index and “Which function do I need?” map](https://github.com/ricemath/ricemath-fluid-friction/blob/main/docs/guide/index.md) to find a task and its runnable example.

- [Calculate pipe friction factors from Reynolds number and relative roughness](https://github.com/ricemath/ricemath-fluid-friction/blob/main/docs/guide/pipe-friction-factor-from-reynolds-number.md): default method, laminar flow and Colebrook.
- [Select a pipe friction correlation](https://github.com/ricemath/ricemath-fluid-friction/blob/main/docs/guide/choose-pipe-friction-correlation.md): Clamond, Haaland, Swamee-Jain and the other explicit methods.
- [Calculate the Darcy-Weisbach pipe pressure drop](https://github.com/ricemath/ricemath-fluid-friction/blob/main/docs/guide/darcy-weisbach-pipe-pressure-drop.md): from a known friction factor, or from mass flow and fluid properties.

## Functions

- [`rectangular_laminar_product`](#rectangular_laminar_product): returns a laminar duct product or hydraulic diameter; inputs `aspect_ratio`. [Spec](https://github.com/ricemath/ricemath-fluid-friction/blob/main/spec/rectangular_laminar_product.yaml)
- [`annular_laminar_product`](#annular_laminar_product): returns a laminar duct product or hydraulic diameter; inputs `radius_ratio`. [Spec](https://github.com/ricemath/ricemath-fluid-friction/blob/main/spec/annular_laminar_product.yaml)
- [`rectangular_hydraulic_diameter`](#rectangular_hydraulic_diameter): returns a laminar duct product or hydraulic diameter; inputs `width, height`. [Spec](https://github.com/ricemath/ricemath-fluid-friction/blob/main/spec/rectangular_hydraulic_diameter.yaml)
- [`annular_hydraulic_diameter`](#annular_hydraulic_diameter): returns a laminar duct product or hydraulic diameter; inputs `inner_radius, outer_radius`. [Spec](https://github.com/ricemath/ricemath-fluid-friction/blob/main/spec/annular_hydraulic_diameter.yaml)

`re` is the Reynolds number. `ed` is the absolute roughness divided by the pipe diameter. Both have no unit. The friction factor is the Darcy factor. All functions return `Result<T, Error>`. `T` is `f32` or `f64`. Each name in the table links to its section. The note column links to the spec of the function, with its formula, stated range and citations.

- [`laminar`](#laminar): returns Darcy factor (dimensionless); inputs re (dimensionless). [Laminar round-pipe law, 64 / Re.](https://github.com/ricemath/ricemath-fluid-friction/blob/main/spec/laminar.yaml)
- [`colebrook`](#colebrook): returns Darcy factor (dimensionless); inputs re, ed (dimensionless). [Colebrook (1939), Lambert W solution.](https://github.com/ricemath/ricemath-fluid-friction/blob/main/spec/colebrook.yaml)
- [`clamond`](#clamond): returns Darcy factor (dimensionless); inputs re, ed (dimensionless). [Clamond (2009) solution of Colebrook.](https://github.com/ricemath/ricemath-fluid-friction/blob/main/spec/clamond.yaml)
- [`blasius`](#blasius): returns Darcy factor (dimensionless); inputs re (dimensionless). [Blasius smooth-pipe correlation.](https://github.com/ricemath/ricemath-fluid-friction/blob/main/spec/blasius.yaml)
- [`prandtl_von_karman_nikuradse`](#prandtl_von_karman_nikuradse): returns Darcy factor (dimensionless); inputs re (dimensionless). [Prandtl-von Karman-Nikuradse smooth-pipe law.](https://github.com/ricemath/ricemath-fluid-friction/blob/main/spec/prandtl_von_karman_nikuradse.yaml)
- [`von_karman`](#von_karman): returns Darcy factor (dimensionless); inputs ed (dimensionless). [von Karman fully rough limit; no Reynolds input.](https://github.com/ricemath/ricemath-fluid-friction/blob/main/spec/von_karman.yaml)
- [`moody`](#moody): returns Darcy factor (dimensionless); inputs re, ed (dimensionless). [Moody (1947) explicit correlation.](https://github.com/ricemath/ricemath-fluid-friction/blob/main/spec/moody.yaml)
- [`alshul_1952`](#alshul_1952): returns Darcy factor (dimensionless); inputs re, ed (dimensionless). [Alshul (1952) explicit correlation.](https://github.com/ricemath/ricemath-fluid-friction/blob/main/spec/alshul_1952.yaml)
- [`wood_1966`](#wood_1966): returns Darcy factor (dimensionless); inputs re, ed (dimensionless). [Wood (1966) explicit correlation.](https://github.com/ricemath/ricemath-fluid-friction/blob/main/spec/wood_1966.yaml)
- [`churchill_1973`](#churchill_1973): returns Darcy factor (dimensionless); inputs re, ed (dimensionless). [Churchill (1973) explicit correlation.](https://github.com/ricemath/ricemath-fluid-friction/blob/main/spec/churchill_1973.yaml)
- [`eck_1973`](#eck_1973): returns Darcy factor (dimensionless); inputs re, ed (dimensionless). [Eck (1973) explicit correlation.](https://github.com/ricemath/ricemath-fluid-friction/blob/main/spec/eck_1973.yaml)
- [`jain_1976`](#jain_1976): returns Darcy factor (dimensionless); inputs re, ed (dimensionless). [Jain (1976) explicit correlation.](https://github.com/ricemath/ricemath-fluid-friction/blob/main/spec/jain_1976.yaml)
- [`swamee_jain_1976`](#swamee_jain_1976): returns Darcy factor (dimensionless); inputs re, ed (dimensionless). [Swamee-Jain (1976) explicit correlation.](https://github.com/ricemath/ricemath-fluid-friction/blob/main/spec/swamee_jain_1976.yaml)
- [`churchill_1977`](#churchill_1977): returns Darcy factor (dimensionless); inputs re, ed (dimensionless). [Churchill (1977) explicit correlation.](https://github.com/ricemath/ricemath-fluid-friction/blob/main/spec/churchill_1977.yaml)
- [`chen_1979`](#chen_1979): returns Darcy factor (dimensionless); inputs re, ed (dimensionless). [Chen (1979) explicit correlation.](https://github.com/ricemath/ricemath-fluid-friction/blob/main/spec/chen_1979.yaml)
- [`round_1980`](#round_1980): returns Darcy factor (dimensionless); inputs re, ed (dimensionless). [Round (1980) explicit correlation.](https://github.com/ricemath/ricemath-fluid-friction/blob/main/spec/round_1980.yaml)
- [`shacham_1980`](#shacham_1980): returns Darcy factor (dimensionless); inputs re, ed (dimensionless). [Shacham (1980) explicit correlation.](https://github.com/ricemath/ricemath-fluid-friction/blob/main/spec/shacham_1980.yaml)
- [`barr_1981`](#barr_1981): returns Darcy factor (dimensionless); inputs re, ed (dimensionless). [Barr (1981) explicit correlation.](https://github.com/ricemath/ricemath-fluid-friction/blob/main/spec/barr_1981.yaml)
- [`zigrang_sylvester_1`](#zigrang_sylvester_1): returns Darcy factor (dimensionless); inputs re, ed (dimensionless). [Zigrang-Sylvester (1982), first approximation.](https://github.com/ricemath/ricemath-fluid-friction/blob/main/spec/zigrang_sylvester_1.yaml)
- [`zigrang_sylvester_2`](#zigrang_sylvester_2): returns Darcy factor (dimensionless); inputs re, ed (dimensionless). [Zigrang-Sylvester (1982), second approximation.](https://github.com/ricemath/ricemath-fluid-friction/blob/main/spec/zigrang_sylvester_2.yaml)
- [`haaland`](#haaland): returns Darcy factor (dimensionless); inputs re, ed (dimensionless). [Haaland (1983) explicit correlation.](https://github.com/ricemath/ricemath-fluid-friction/blob/main/spec/haaland.yaml)
- [`serghides_1`](#serghides_1): returns Darcy factor (dimensionless); inputs re, ed (dimensionless). [Serghides (1984), first approximation.](https://github.com/ricemath/ricemath-fluid-friction/blob/main/spec/serghides_1.yaml)
- [`serghides_2`](#serghides_2): returns Darcy factor (dimensionless); inputs re, ed (dimensionless). [Serghides (1984), second approximation.](https://github.com/ricemath/ricemath-fluid-friction/blob/main/spec/serghides_2.yaml)
- [`tsal_1989`](#tsal_1989): returns Darcy factor (dimensionless); inputs re, ed (dimensionless). [Tsal (1989) explicit correlation.](https://github.com/ricemath/ricemath-fluid-friction/blob/main/spec/tsal_1989.yaml)
- [`manadilli_1997`](#manadilli_1997): returns Darcy factor (dimensionless); inputs re, ed (dimensionless). [Manadilli (1997) explicit correlation.](https://github.com/ricemath/ricemath-fluid-friction/blob/main/spec/manadilli_1997.yaml)
- [`romeo_2002`](#romeo_2002): returns Darcy factor (dimensionless); inputs re, ed (dimensionless). [Romeo (2002) explicit correlation.](https://github.com/ricemath/ricemath-fluid-friction/blob/main/spec/romeo_2002.yaml)
- [`sonnad_goudar_2006`](#sonnad_goudar_2006): returns Darcy factor (dimensionless); inputs re, ed (dimensionless). [Sonnad-Goudar (2006) explicit correlation.](https://github.com/ricemath/ricemath-fluid-friction/blob/main/spec/sonnad_goudar_2006.yaml)
- [`rao_kumar_2007`](#rao_kumar_2007): returns Darcy factor (dimensionless); inputs re, ed (dimensionless). [Rao-Kumar (2007) explicit correlation.](https://github.com/ricemath/ricemath-fluid-friction/blob/main/spec/rao_kumar_2007.yaml)
- [`buzzelli_2008`](#buzzelli_2008): returns Darcy factor (dimensionless); inputs re, ed (dimensionless). [Buzzelli (2008) explicit correlation.](https://github.com/ricemath/ricemath-fluid-friction/blob/main/spec/buzzelli_2008.yaml)
- [`avci_karagoz_2009`](#avci_karagoz_2009): returns Darcy factor (dimensionless); inputs re, ed (dimensionless). [Avci-Karagoz (2009) explicit correlation.](https://github.com/ricemath/ricemath-fluid-friction/blob/main/spec/avci_karagoz_2009.yaml)
- [`papaevangelo_2010`](#papaevangelo_2010): returns Darcy factor (dimensionless); inputs re, ed (dimensionless). [Papaevangelo (2010) explicit correlation.](https://github.com/ricemath/ricemath-fluid-friction/blob/main/spec/papaevangelo_2010.yaml)
- [`brkic_2011_1`](#brkic_2011_1): returns Darcy factor (dimensionless); inputs re, ed (dimensionless). [Brkic (2011), first approximation.](https://github.com/ricemath/ricemath-fluid-friction/blob/main/spec/brkic_2011_1.yaml)
- [`brkic_2011_2`](#brkic_2011_2): returns Darcy factor (dimensionless); inputs re, ed (dimensionless). [Brkic (2011), second approximation.](https://github.com/ricemath/ricemath-fluid-friction/blob/main/spec/brkic_2011_2.yaml)
- [`fang_2011`](#fang_2011): returns Darcy factor (dimensionless); inputs re, ed (dimensionless). [Fang (2011) explicit correlation.](https://github.com/ricemath/ricemath-fluid-friction/blob/main/spec/fang_2011.yaml)
- [`friction_factor`](#friction_factor): returns Darcy factor (dimensionless); inputs re, ed (dimensionless). [Laminar below Re = 2040; otherwise Clamond.](https://github.com/ricemath/ricemath-fluid-friction/blob/main/spec/friction_factor.yaml)
- [`friction_factor_with`](#friction_factor_with): returns Darcy factor (dimensionless); inputs `Method`, re, ed (dimensionless). [Selected `Method`; laminar below Re = 2040.](https://github.com/ricemath/ricemath-fluid-friction/blob/main/spec/friction_factor_with.yaml)
- [`darcy_weisbach`](#darcy_weisbach): returns Pressure drop (Pa); inputs fd (dimensionless), l, d (m), rho (kg/m³), v (m/s). [Darcy-Weisbach equation with a supplied Darcy factor.](https://github.com/ricemath/ricemath-fluid-friction/blob/main/spec/darcy_weisbach.yaml)
- [`one_phase_dp`](#one_phase_dp): returns Pressure drop (Pa); inputs m (kg/s), rho (kg/m³), mu (Pa·s), d, roughness, l (m). [Computes Reynolds number and uses the default friction factor.](https://github.com/ricemath/ricemath-fluid-friction/blob/main/spec/one_phase_dp.yaml)

The [batch functions](#batch-functions-and-simd) are in the module `ricemath_fluid_friction::batch`.

### `laminar`

- **In plain words:** Tells you the friction factor for slow, smooth flow. You need it when the Reynolds number is below about 2040.
- **Call:**

  ```rust
  pub fn laminar<T: Float>(re: T) -> Result<T, Error>
  ```

- **Inputs:**

  - `re` (`T`, no unit): The Reynolds number. Limits: Must be a finite number greater than 0.

- **Result:** Type `T` (`f32` or `f64`). The Darcy friction factor, a number with no unit, greater than 0.
- **Errors:** It fails when `re` is not a finite number or is 0 or less (error `InvalidInput`). It also fails when the formula gives no positive finite number (error `NoValue`). To fix `InvalidInput`, give a finite input inside the limits. `NoValue` means that the formula has no value there.
- **Example:**

  ```rust
  use ricemath_fluid_friction::laminar;
  let fd = laminar(1000.0_f64)?;
  println!("{fd:.6}");
  ```

  ```text
  0.064000
  ```

- **Method:** It divides 64 by the Reynolds number.
- **Type `Error`:** Every function gives `Result<T, Error>`. `Error` is a non-exhaustive enum with two variants.

  | Variant | Fields | Meaning |
  |---|---|---|
  | `InvalidInput` | `name: &'static str`, `reason: &'static str` | An input is not finite, or it is outside its limits. `name` is the input. `reason` tells what is wrong. |
  | `NoValue` | `reason: &'static str` | The inputs are valid, but the formula gives no positive finite value. |

  `Error` has `Debug`, `Clone`, `Copy`, `PartialEq`, `Eq` and `Display`.

### `colebrook`

- **In plain words:** Tells you the friction factor for swirling flow in a pipe with a rough wall, from the standard Colebrook equation. Use it when you want the exact answer and not an estimate.
- **Call:**

  ```rust
  pub fn colebrook<T: Float>(re: T, ed: T) -> Result<T, Error>
  ```

- **Inputs:**

  - `re` (`T`, no unit): The Reynolds number. Limits: Must be a finite number greater than 0.
  - `ed` (`T`, no unit): The relative roughness (roughness divided by diameter). Limits: Must be a finite number of 0 or more.

- **Result:** Type `T` (`f32` or `f64`). The Darcy friction factor, a number with no unit, greater than 0.
- **Errors:** It fails when `re` or `ed` is not a finite number, `re` is 0 or less, or `ed` is less than 0 (error `InvalidInput`). It also fails when the formula gives no positive finite number (error `NoValue`). To fix `InvalidInput`, give a finite input inside the limits. `NoValue` means that the formula has no value there.
- **Example:**

  ```rust
  use ricemath_fluid_friction::colebrook;
  let fd = colebrook(1e5_f64, 1e-4)?;
  println!("{fd:.6}");
  ```

  ```text
  0.018514
  ```

- **Method:** It solves the Colebrook equation with the Lambert W function.

### `clamond`

- **In plain words:** Tells you the friction factor for swirling flow. It is almost as exact as `colebrook` and it is faster. It is the best choice for most work.
- **Call:**

  ```rust
  pub fn clamond<T: Float>(re: T, ed: T) -> Result<T, Error>
  ```

- **Inputs:**

  - `re` (`T`, no unit): The Reynolds number. Limits: Must be a finite number greater than 0.
  - `ed` (`T`, no unit): The relative roughness (roughness divided by diameter). Limits: Must be a finite number of 0 or more.

- **Result:** Type `T` (`f32` or `f64`). The Darcy friction factor, a number with no unit, greater than 0.
- **Errors:** It fails when `re` or `ed` is not a finite number, `re` is 0 or less, or `ed` is less than 0 (error `InvalidInput`). It also fails when the formula gives no positive finite number (error `NoValue`). To fix `InvalidInput`, give a finite input inside the limits. `NoValue` means that the formula has no value there.
- **Example:**

  ```rust
  use ricemath_fluid_friction::clamond;
  let fd = clamond(1e5_f64, 1e-4)?;
  println!("{fd:.6}");
  ```

  ```text
  0.018514
  ```

- **Method:** It solves the Colebrook equation with a short, fast series of steps (the method of Clamond).

### `blasius`

- **In plain words:** Tells you the friction factor for swirling flow in a smooth pipe, with a simple formula. Use it when the wall is very smooth.
- **Call:**

  ```rust
  pub fn blasius<T: Float>(re: T) -> Result<T, Error>
  ```

- **Inputs:**

  - `re` (`T`, no unit): The Reynolds number. The formula was made for 3000 to 200000. Limits: Must be a finite number greater than 0.

- **Result:** Type `T` (`f32` or `f64`). The Darcy friction factor, a number with no unit, greater than 0. It ignores the roughness.
- **Errors:** It fails when `re` is not a finite number or is 0 or less (error `InvalidInput`). It also fails when the formula gives no positive finite number (error `NoValue`). To fix `InvalidInput`, give a finite input inside the limits. `NoValue` means that the formula has no value there.
- **Example:**

  ```rust
  use ricemath_fluid_friction::blasius;
  let fd = blasius(1e5_f64)?;
  println!("{fd:.6}");
  ```

  ```text
  0.017792
  ```

- **Method:** It divides 0.3164 by the fourth root of the Reynolds number.

### `prandtl_von_karman_nikuradse`

- **In plain words:** Tells you the friction factor for swirling flow in a perfectly smooth pipe, from a well known equation. Use it when you need a smooth-pipe value that is more exact than `blasius`.
- **Call:**

  ```rust
  pub fn prandtl_von_karman_nikuradse<T: Float>(
      re: T,
  ) -> Result<T, Error>
  ```

- **Inputs:**

  - `re` (`T`, no unit): The Reynolds number. Limits: Must be a finite number greater than 0.

- **Result:** Type `T` (`f32` or `f64`). The Darcy friction factor, a number with no unit, greater than 0. It ignores the roughness.
- **Errors:** It fails when `re` is not a finite number or is 0 or less (error `InvalidInput`). It also fails when the formula gives no positive finite number (error `NoValue`). To fix `InvalidInput`, give a finite input inside the limits. `NoValue` means that the formula has no value there.
- **Example:**

  ```rust
  use ricemath_fluid_friction::prandtl_von_karman_nikuradse;
  let fd = prandtl_von_karman_nikuradse(1e5_f64)?;
  println!("{fd:.6}");
  ```

  ```text
  0.017990
  ```

- **Method:** It solves the Prandtl-von Karman-Nikuradse equation with the Lambert W function.

### `von_karman`

- **In plain words:** Tells you the friction factor for a very rough pipe when the flow is extremely fast. At that point only the roughness matters, and the speed does not.
- **Call:**

  ```rust
  pub fn von_karman<T: Float>(ed: T) -> Result<T, Error>
  ```

- **Inputs:**

  - `ed` (`T`, no unit): The relative roughness (roughness divided by diameter). The value 0 gives no result. Limits: Must be a finite number of 0 or more.

- **Result:** Type `T` (`f32` or `f64`). The Darcy friction factor, a number with no unit, greater than 0.
- **Errors:** It fails when `ed` is not a finite number or is less than 0 (error `InvalidInput`). It also fails when the formula gives no positive finite number, for example when `ed` is 0 (error `NoValue`). To fix `InvalidInput`, give a finite input inside the limits. `NoValue` means that the formula has no value there.
- **Example:**

  ```rust
  use ricemath_fluid_friction::von_karman;
  let fd = von_karman(1e-4_f64)?;
  println!("{fd:.6}");
  ```

  ```text
  0.011980
  ```

- **Method:** It uses the von Karman equation, which depends only on the relative roughness.

### `moody`

- **In plain words:** Tells you the friction factor for swirling flow in a rough pipe, with the formula of Moody (1947). You need it when you want to compare this formula with others, or to repeat a published result.
- **Call:**

  ```rust
  pub fn moody<T: Float>(re: T, ed: T) -> Result<T, Error>
  ```

- **Inputs:**

  - `re` (`T`, no unit): The Reynolds number. Best range: 4000 to 100 million; roughness 0 to below 0.01. Limits: Must be a finite number greater than 0.
  - `ed` (`T`, no unit): The relative roughness (roughness divided by diameter). Limits: Must be a finite number of 0 or more.

- **Result:** Type `T` (`f32` or `f64`). The Darcy friction factor, a number with no unit, greater than 0.
- **Errors:** It fails when `re` or `ed` is not a finite number, `re` is 0 or less, or `ed` is less than 0 (error `InvalidInput`). It also fails when the formula gives no positive finite number (error `NoValue`). To fix `InvalidInput`, give a finite input inside the limits. `NoValue` means that the formula has no value there.
- **Example:**

  ```rust
  use ricemath_fluid_friction::moody;
  let fd = moody(1e5_f64, 1e-4)?;
  println!("{fd:.6}");
  ```

  ```text
  0.018092
  ```

- **Method:** It uses the formula of Moody (1947), written as one expression.

### `alshul_1952`

- **In plain words:** Tells you the friction factor for swirling flow in a rough pipe, with the formula of Alshul (1952). You need it when you want to compare this formula with others, or to repeat a published result.
- **Call:**

  ```rust
  pub fn alshul_1952<T: Float>(re: T, ed: T) -> Result<T, Error>
  ```

- **Inputs:**

  - `re` (`T`, no unit): The Reynolds number. The author gave no range. Limits: Must be a finite number greater than 0.
  - `ed` (`T`, no unit): The relative roughness (roughness divided by diameter). Limits: Must be a finite number of 0 or more.

- **Result:** Type `T` (`f32` or `f64`). The Darcy friction factor, a number with no unit, greater than 0.
- **Errors:** It fails when `re` or `ed` is not a finite number, `re` is 0 or less, or `ed` is less than 0 (error `InvalidInput`). It also fails when the formula gives no positive finite number (error `NoValue`). To fix `InvalidInput`, give a finite input inside the limits. `NoValue` means that the formula has no value there.
- **Example:**

  ```rust
  use ricemath_fluid_friction::alshul_1952;
  let fd = alshul_1952(1e5_f64, 1e-4)?;
  println!("{fd:.6}");
  ```

  ```text
  0.018383
  ```

- **Method:** It uses the formula of Alshul (1952), written as one expression.

### `wood_1966`

- **In plain words:** Tells you the friction factor for swirling flow in a rough pipe, with the formula of Wood (1966). You need it when you want to compare this formula with others, or to repeat a published result.
- **Call:**

  ```rust
  pub fn wood_1966<T: Float>(re: T, ed: T) -> Result<T, Error>
  ```

- **Inputs:**

  - `re` (`T`, no unit): The Reynolds number. Best range: 4000 to 50 million; roughness 0.00001 to 0.04. Limits: Must be a finite number greater than 0.
  - `ed` (`T`, no unit): The relative roughness (roughness divided by diameter). Limits: Must be a finite number of 0 or more.

- **Result:** Type `T` (`f32` or `f64`). The Darcy friction factor, a number with no unit, greater than 0.
- **Errors:** It fails when `re` or `ed` is not a finite number, `re` is 0 or less, or `ed` is less than 0 (error `InvalidInput`). It also fails when the formula gives no positive finite number (error `NoValue`). To fix `InvalidInput`, give a finite input inside the limits. `NoValue` means that the formula has no value there.
- **Example:**

  ```rust
  use ricemath_fluid_friction::wood_1966;
  let fd = wood_1966(1e5_f64, 1e-4)?;
  println!("{fd:.6}");
  ```

  ```text
  0.021588
  ```

- **Method:** It uses the formula of Wood (1966), written as one expression.

### `churchill_1973`

- **In plain words:** Tells you the friction factor for swirling flow in a rough pipe, with the formula of Churchill (1973). You need it when you want to compare this formula with others, or to repeat a published result.
- **Call:**

  ```rust
  pub fn churchill_1973<T: Float>(re: T, ed: T) -> Result<T, Error>
  ```

- **Inputs:**

  - `re` (`T`, no unit): The Reynolds number. The author gave no range. Limits: Must be a finite number greater than 0.
  - `ed` (`T`, no unit): The relative roughness (roughness divided by diameter). Limits: Must be a finite number of 0 or more.

- **Result:** Type `T` (`f32` or `f64`). The Darcy friction factor, a number with no unit, greater than 0.
- **Errors:** It fails when `re` or `ed` is not a finite number, `re` is 0 or less, or `ed` is less than 0 (error `InvalidInput`). It also fails when the formula gives no positive finite number (error `NoValue`). To fix `InvalidInput`, give a finite input inside the limits. `NoValue` means that the formula has no value there.
- **Example:**

  ```rust
  use ricemath_fluid_friction::churchill_1973;
  let fd = churchill_1973(1e5_f64, 1e-4)?;
  println!("{fd:.6}");
  ```

  ```text
  0.018467
  ```

- **Method:** It uses the formula of Churchill (1973), written as one expression.

### `eck_1973`

- **In plain words:** Tells you the friction factor for swirling flow in a rough pipe, with the formula of Eck (1973). You need it when you want to compare this formula with others, or to repeat a published result.
- **Call:**

  ```rust
  pub fn eck_1973<T: Float>(re: T, ed: T) -> Result<T, Error>
  ```

- **Inputs:**

  - `re` (`T`, no unit): The Reynolds number. The author gave no range. Limits: Must be a finite number greater than 0.
  - `ed` (`T`, no unit): The relative roughness (roughness divided by diameter). Limits: Must be a finite number of 0 or more.

- **Result:** Type `T` (`f32` or `f64`). The Darcy friction factor, a number with no unit, greater than 0.
- **Errors:** It fails when `re` or `ed` is not a finite number, `re` is 0 or less, or `ed` is less than 0 (error `InvalidInput`). It also fails when the formula gives no positive finite number (error `NoValue`). To fix `InvalidInput`, give a finite input inside the limits. `NoValue` means that the formula has no value there.
- **Example:**

  ```rust
  use ricemath_fluid_friction::eck_1973;
  let fd = eck_1973(1e5_f64, 1e-4)?;
  println!("{fd:.6}");
  ```

  ```text
  0.017757
  ```

- **Method:** It uses the formula of Eck (1973), written as one expression.

### `jain_1976`

- **In plain words:** Tells you the friction factor for swirling flow in a rough pipe, with the formula of Jain (1976). You need it when you want to compare this formula with others, or to repeat a published result.
- **Call:**

  ```rust
  pub fn jain_1976<T: Float>(re: T, ed: T) -> Result<T, Error>
  ```

- **Inputs:**

  - `re` (`T`, no unit): The Reynolds number. Best range: 5000 to 10 million; roughness 0.00004 to 0.05. Limits: Must be a finite number greater than 0.
  - `ed` (`T`, no unit): The relative roughness (roughness divided by diameter). Limits: Must be a finite number of 0 or more.

- **Result:** Type `T` (`f32` or `f64`). The Darcy friction factor, a number with no unit, greater than 0.
- **Errors:** It fails when `re` or `ed` is not a finite number, `re` is 0 or less, or `ed` is less than 0 (error `InvalidInput`). It also fails when the formula gives no positive finite number (error `NoValue`). To fix `InvalidInput`, give a finite input inside the limits. `NoValue` means that the formula has no value there.
- **Example:**

  ```rust
  use ricemath_fluid_friction::jain_1976;
  let fd = jain_1976(1e5_f64, 1e-4)?;
  println!("{fd:.6}");
  ```

  ```text
  0.018437
  ```

- **Method:** It uses the formula of Jain (1976), written as one expression.

### `swamee_jain_1976`

- **In plain words:** Tells you the friction factor for swirling flow in a rough pipe, with the formula of Swamee and Jain (1976). You need it when you want to compare this formula with others, or to repeat a published result.
- **Call:**

  ```rust
  pub fn swamee_jain_1976<T: Float>(re: T, ed: T) -> Result<T, Error>
  ```

- **Inputs:**

  - `re` (`T`, no unit): The Reynolds number. Best range: 5000 to 100 million; roughness 0.000001 to 0.05. Limits: Must be a finite number greater than 0.
  - `ed` (`T`, no unit): The relative roughness (roughness divided by diameter). Limits: Must be a finite number of 0 or more.

- **Result:** Type `T` (`f32` or `f64`). The Darcy friction factor, a number with no unit, greater than 0.
- **Errors:** It fails when `re` or `ed` is not a finite number, `re` is 0 or less, or `ed` is less than 0 (error `InvalidInput`). It also fails when the formula gives no positive finite number (error `NoValue`). To fix `InvalidInput`, give a finite input inside the limits. `NoValue` means that the formula has no value there.
- **Example:**

  ```rust
  use ricemath_fluid_friction::swamee_jain_1976;
  let fd = swamee_jain_1976(1e5_f64, 1e-4)?;
  println!("{fd:.6}");
  ```

  ```text
  0.018452
  ```

- **Method:** It uses the formula of Swamee and Jain (1976), written as one expression.

### `churchill_1977`

- **In plain words:** Tells you the friction factor for swirling flow in a rough pipe, with the formula of Churchill (1977). You need it when you want to compare this formula with others, or to repeat a published result.
- **Call:**

  ```rust
  pub fn churchill_1977<T: Float>(re: T, ed: T) -> Result<T, Error>
  ```

- **Inputs:**

  - `re` (`T`, no unit): The Reynolds number. The author gave no range. Limits: Must be a finite number greater than 0.
  - `ed` (`T`, no unit): The relative roughness (roughness divided by diameter). Limits: Must be a finite number of 0 or more.

- **Result:** Type `T` (`f32` or `f64`). The Darcy friction factor, a number with no unit, greater than 0.
- **Errors:** It fails when `re` or `ed` is not a finite number, `re` is 0 or less, or `ed` is less than 0 (error `InvalidInput`). It also fails when the formula gives no positive finite number (error `NoValue`). To fix `InvalidInput`, give a finite input inside the limits. `NoValue` means that the formula has no value there.
- **Example:**

  ```rust
  use ricemath_fluid_friction::churchill_1977;
  let fd = churchill_1977(1e5_f64, 1e-4)?;
  println!("{fd:.6}");
  ```

  ```text
  0.018463
  ```

- **Method:** It uses the formula of Churchill (1977), written as one expression.

### `chen_1979`

- **In plain words:** Tells you the friction factor for swirling flow in a rough pipe, with the formula of Chen (1979). You need it when you want to compare this formula with others, or to repeat a published result.
- **Call:**

  ```rust
  pub fn chen_1979<T: Float>(re: T, ed: T) -> Result<T, Error>
  ```

- **Inputs:**

  - `re` (`T`, no unit): The Reynolds number. Best range: 4000 to 400 million; roughness 0.0000001 to 0.05. Limits: Must be a finite number greater than 0.
  - `ed` (`T`, no unit): The relative roughness (roughness divided by diameter). Limits: Must be a finite number of 0 or more.

- **Result:** Type `T` (`f32` or `f64`). The Darcy friction factor, a number with no unit, greater than 0.
- **Errors:** It fails when `re` or `ed` is not a finite number, `re` is 0 or less, or `ed` is less than 0 (error `InvalidInput`). It also fails when the formula gives no positive finite number (error `NoValue`). To fix `InvalidInput`, give a finite input inside the limits. `NoValue` means that the formula has no value there.
- **Example:**

  ```rust
  use ricemath_fluid_friction::chen_1979;
  let fd = chen_1979(1e5_f64, 1e-4)?;
  println!("{fd:.6}");
  ```

  ```text
  0.018553
  ```

- **Method:** It uses the formula of Chen (1979), written as one expression.

### `round_1980`

- **In plain words:** Tells you the friction factor for swirling flow in a rough pipe, with the formula of Round (1980). You need it when you want to compare this formula with others, or to repeat a published result.
- **Call:**

  ```rust
  pub fn round_1980<T: Float>(re: T, ed: T) -> Result<T, Error>
  ```

- **Inputs:**

  - `re` (`T`, no unit): The Reynolds number. Best range: 4000 to 400 million; roughness 0 to 0.05. Limits: Must be a finite number greater than 0.
  - `ed` (`T`, no unit): The relative roughness (roughness divided by diameter). Limits: Must be a finite number of 0 or more.

- **Result:** Type `T` (`f32` or `f64`). The Darcy friction factor, a number with no unit, greater than 0.
- **Errors:** It fails when `re` or `ed` is not a finite number, `re` is 0 or less, or `ed` is less than 0 (error `InvalidInput`). It also fails when the formula gives no positive finite number (error `NoValue`). To fix `InvalidInput`, give a finite input inside the limits. `NoValue` means that the formula has no value there.
- **Example:**

  ```rust
  use ricemath_fluid_friction::round_1980;
  let fd = round_1980(1e5_f64, 1e-4)?;
  println!("{fd:.6}");
  ```

  ```text
  0.018315
  ```

- **Method:** It uses the formula of Round (1980), written as one expression.

### `shacham_1980`

- **In plain words:** Tells you the friction factor for swirling flow in a rough pipe, with the formula of Shacham (1980). You need it when you want to compare this formula with others, or to repeat a published result.
- **Call:**

  ```rust
  pub fn shacham_1980<T: Float>(re: T, ed: T) -> Result<T, Error>
  ```

- **Inputs:**

  - `re` (`T`, no unit): The Reynolds number. Best range: 4000 to 400 million. Limits: Must be a finite number greater than 0.
  - `ed` (`T`, no unit): The relative roughness (roughness divided by diameter). Limits: Must be a finite number of 0 or more.

- **Result:** Type `T` (`f32` or `f64`). The Darcy friction factor, a number with no unit, greater than 0.
- **Errors:** It fails when `re` or `ed` is not a finite number, `re` is 0 or less, or `ed` is less than 0 (error `InvalidInput`). It also fails when the formula gives no positive finite number (error `NoValue`). To fix `InvalidInput`, give a finite input inside the limits. `NoValue` means that the formula has no value there.
- **Example:**

  ```rust
  use ricemath_fluid_friction::shacham_1980;
  let fd = shacham_1980(1e5_f64, 1e-4)?;
  println!("{fd:.6}");
  ```

  ```text
  0.018606
  ```

- **Method:** It uses the formula of Shacham (1980), written as one expression.

### `barr_1981`

- **In plain words:** Tells you the friction factor for swirling flow in a rough pipe, with the formula of Barr (1981). You need it when you want to compare this formula with others, or to repeat a published result.
- **Call:**

  ```rust
  pub fn barr_1981<T: Float>(re: T, ed: T) -> Result<T, Error>
  ```

- **Inputs:**

  - `re` (`T`, no unit): The Reynolds number. The author gave no range. Limits: Must be a finite number greater than 0.
  - `ed` (`T`, no unit): The relative roughness (roughness divided by diameter). Limits: Must be a finite number of 0 or more.

- **Result:** Type `T` (`f32` or `f64`). The Darcy friction factor, a number with no unit, greater than 0.
- **Errors:** It fails when `re` or `ed` is not a finite number, `re` is 0 or less, or `ed` is less than 0 (error `InvalidInput`). It also fails when the formula gives no positive finite number (error `NoValue`). To fix `InvalidInput`, give a finite input inside the limits. `NoValue` means that the formula has no value there.
- **Example:**

  ```rust
  use ricemath_fluid_friction::barr_1981;
  let fd = barr_1981(1e5_f64, 1e-4)?;
  println!("{fd:.6}");
  ```

  ```text
  0.018498
  ```

- **Method:** It uses the formula of Barr (1981), written as one expression.

### `zigrang_sylvester_1`

- **In plain words:** Tells you the friction factor for swirling flow in a rough pipe, with the formula of Zigrang and Sylvester (1982), first formula. You need it when you want to compare this formula with others, or to repeat a published result.
- **Call:**

  ```rust
  pub fn zigrang_sylvester_1<T: Float>(re: T, ed: T) -> Result<T, Error>
  ```

- **Inputs:**

  - `re` (`T`, no unit): The Reynolds number. Best range: 4000 to 100 million; roughness 0.00004 to 0.05. Limits: Must be a finite number greater than 0.
  - `ed` (`T`, no unit): The relative roughness (roughness divided by diameter). Limits: Must be a finite number of 0 or more.

- **Result:** Type `T` (`f32` or `f64`). The Darcy friction factor, a number with no unit, greater than 0.
- **Errors:** It fails when `re` or `ed` is not a finite number, `re` is 0 or less, or `ed` is less than 0 (error `InvalidInput`). It also fails when the formula gives no positive finite number (error `NoValue`). To fix `InvalidInput`, give a finite input inside the limits. `NoValue` means that the formula has no value there.
- **Example:**

  ```rust
  use ricemath_fluid_friction::zigrang_sylvester_1;
  let fd = zigrang_sylvester_1(1e5_f64, 1e-4)?;
  println!("{fd:.6}");
  ```

  ```text
  0.018647
  ```

- **Method:** It uses the formula of Zigrang and Sylvester (1982), first formula, written as one expression.

### `zigrang_sylvester_2`

- **In plain words:** Tells you the friction factor for swirling flow in a rough pipe, with the formula of Zigrang and Sylvester (1982), second formula. You need it when you want to compare this formula with others, or to repeat a published result.
- **Call:**

  ```rust
  pub fn zigrang_sylvester_2<T: Float>(re: T, ed: T) -> Result<T, Error>
  ```

- **Inputs:**

  - `re` (`T`, no unit): The Reynolds number. Best range: 4000 to 100 million; roughness 0.00004 to 0.05. Limits: Must be a finite number greater than 0.
  - `ed` (`T`, no unit): The relative roughness (roughness divided by diameter). Limits: Must be a finite number of 0 or more.

- **Result:** Type `T` (`f32` or `f64`). The Darcy friction factor, a number with no unit, greater than 0.
- **Errors:** It fails when `re` or `ed` is not a finite number, `re` is 0 or less, or `ed` is less than 0 (error `InvalidInput`). It also fails when the formula gives no positive finite number (error `NoValue`). To fix `InvalidInput`, give a finite input inside the limits. `NoValue` means that the formula has no value there.
- **Example:**

  ```rust
  use ricemath_fluid_friction::zigrang_sylvester_2;
  let fd = zigrang_sylvester_2(1e5_f64, 1e-4)?;
  println!("{fd:.6}");
  ```

  ```text
  0.018500
  ```

- **Method:** It uses the formula of Zigrang and Sylvester (1982), second formula, written as one expression.

### `haaland`

- **In plain words:** Tells you the friction factor for swirling flow in a rough pipe, with the formula of Haaland (1983). You need it when you want to compare this formula with others, or to repeat a published result.
- **Call:**

  ```rust
  pub fn haaland<T: Float>(re: T, ed: T) -> Result<T, Error>
  ```

- **Inputs:**

  - `re` (`T`, no unit): The Reynolds number. Best range: 4000 to 100 million; roughness 0.000001 to 0.05. Limits: Must be a finite number greater than 0.
  - `ed` (`T`, no unit): The relative roughness (roughness divided by diameter). Limits: Must be a finite number of 0 or more.

- **Result:** Type `T` (`f32` or `f64`). The Darcy friction factor, a number with no unit, greater than 0.
- **Errors:** It fails when `re` or `ed` is not a finite number, `re` is 0 or less, or `ed` is less than 0 (error `InvalidInput`). It also fails when the formula gives no positive finite number (error `NoValue`). To fix `InvalidInput`, give a finite input inside the limits. `NoValue` means that the formula has no value there.
- **Example:**

  ```rust
  use ricemath_fluid_friction::haaland;
  let fd = haaland(1e5_f64, 1e-4)?;
  println!("{fd:.6}");
  ```

  ```text
  0.018265
  ```

- **Method:** It uses the formula of Haaland (1983), written as one expression.

### `serghides_1`

- **In plain words:** Tells you the friction factor for swirling flow in a rough pipe, with the formula of Serghides (1984), first formula. You need it when you want to compare this formula with others, or to repeat a published result.
- **Call:**

  ```rust
  pub fn serghides_1<T: Float>(re: T, ed: T) -> Result<T, Error>
  ```

- **Inputs:**

  - `re` (`T`, no unit): The Reynolds number. The author gave no range. Limits: Must be a finite number greater than 0.
  - `ed` (`T`, no unit): The relative roughness (roughness divided by diameter). Limits: Must be a finite number of 0 or more.

- **Result:** Type `T` (`f32` or `f64`). The Darcy friction factor, a number with no unit, greater than 0.
- **Errors:** It fails when `re` or `ed` is not a finite number, `re` is 0 or less, or `ed` is less than 0 (error `InvalidInput`). It also fails when the formula gives no positive finite number (error `NoValue`). To fix `InvalidInput`, give a finite input inside the limits. `NoValue` means that the formula has no value there.
- **Example:**

  ```rust
  use ricemath_fluid_friction::serghides_1;
  let fd = serghides_1(1e5_f64, 1e-4)?;
  println!("{fd:.6}");
  ```

  ```text
  0.018514
  ```

- **Method:** It uses the formula of Serghides (1984), first formula, written as one expression.

### `serghides_2`

- **In plain words:** Tells you the friction factor for swirling flow in a rough pipe, with the formula of Serghides (1984), second formula. You need it when you want to compare this formula with others, or to repeat a published result.
- **Call:**

  ```rust
  pub fn serghides_2<T: Float>(re: T, ed: T) -> Result<T, Error>
  ```

- **Inputs:**

  - `re` (`T`, no unit): The Reynolds number. The author gave no range. Limits: Must be a finite number greater than 0.
  - `ed` (`T`, no unit): The relative roughness (roughness divided by diameter). Limits: Must be a finite number of 0 or more.

- **Result:** Type `T` (`f32` or `f64`). The Darcy friction factor, a number with no unit, greater than 0.
- **Errors:** It fails when `re` or `ed` is not a finite number, `re` is 0 or less, or `ed` is less than 0 (error `InvalidInput`). It also fails when the formula gives no positive finite number (error `NoValue`). To fix `InvalidInput`, give a finite input inside the limits. `NoValue` means that the formula has no value there.
- **Example:**

  ```rust
  use ricemath_fluid_friction::serghides_2;
  let fd = serghides_2(1e5_f64, 1e-4)?;
  println!("{fd:.6}");
  ```

  ```text
  0.018486
  ```

- **Method:** It uses the formula of Serghides (1984), second formula, written as one expression.

### `tsal_1989`

- **In plain words:** Tells you the friction factor for swirling flow in a rough pipe, with the formula of Tsal (1989). You need it when you want to compare this formula with others, or to repeat a published result.
- **Call:**

  ```rust
  pub fn tsal_1989<T: Float>(re: T, ed: T) -> Result<T, Error>
  ```

- **Inputs:**

  - `re` (`T`, no unit): The Reynolds number. Best range: 4000 to 100 million; roughness 0 to 0.05. Limits: Must be a finite number greater than 0.
  - `ed` (`T`, no unit): The relative roughness (roughness divided by diameter). Limits: Must be a finite number of 0 or more.

- **Result:** Type `T` (`f32` or `f64`). The Darcy friction factor, a number with no unit, greater than 0.
- **Errors:** It fails when `re` or `ed` is not a finite number, `re` is 0 or less, or `ed` is less than 0 (error `InvalidInput`). It also fails when the formula gives no positive finite number (error `NoValue`). To fix `InvalidInput`, give a finite input inside the limits. `NoValue` means that the formula has no value there.
- **Example:**

  ```rust
  use ricemath_fluid_friction::tsal_1989;
  let fd = tsal_1989(1e5_f64, 1e-4)?;
  println!("{fd:.6}");
  ```

  ```text
  0.018383
  ```

- **Method:** It uses the formula of Tsal (1989), written as one expression.

### `manadilli_1997`

- **In plain words:** Tells you the friction factor for swirling flow in a rough pipe, with the formula of Manadilli (1997). You need it when you want to compare this formula with others, or to repeat a published result.
- **Call:**

  ```rust
  pub fn manadilli_1997<T: Float>(re: T, ed: T) -> Result<T, Error>
  ```

- **Inputs:**

  - `re` (`T`, no unit): The Reynolds number. Best range: 5245 to 100 million; roughness 0 to 0.05. Limits: Must be a finite number greater than 0.
  - `ed` (`T`, no unit): The relative roughness (roughness divided by diameter). Limits: Must be a finite number of 0 or more.

- **Result:** Type `T` (`f32` or `f64`). The Darcy friction factor, a number with no unit, greater than 0.
- **Errors:** It fails when `re` or `ed` is not a finite number, `re` is 0 or less, or `ed` is less than 0 (error `InvalidInput`). It also fails when the formula gives no positive finite number (error `NoValue`). To fix `InvalidInput`, give a finite input inside the limits. `NoValue` means that the formula has no value there.
- **Example:**

  ```rust
  use ricemath_fluid_friction::manadilli_1997;
  let fd = manadilli_1997(1e5_f64, 1e-4)?;
  println!("{fd:.6}");
  ```

  ```text
  0.018570
  ```

- **Method:** It uses the formula of Manadilli (1997), written as one expression.

### `romeo_2002`

- **In plain words:** Tells you the friction factor for swirling flow in a rough pipe, with the formula of Romeo (2002). You need it when you want to compare this formula with others, or to repeat a published result.
- **Call:**

  ```rust
  pub fn romeo_2002<T: Float>(re: T, ed: T) -> Result<T, Error>
  ```

- **Inputs:**

  - `re` (`T`, no unit): The Reynolds number. Best range: 3000 to 150 million; roughness 0 to 0.05. Limits: Must be a finite number greater than 0.
  - `ed` (`T`, no unit): The relative roughness (roughness divided by diameter). Limits: Must be a finite number of 0 or more.

- **Result:** Type `T` (`f32` or `f64`). The Darcy friction factor, a number with no unit, greater than 0.
- **Errors:** It fails when `re` or `ed` is not a finite number, `re` is 0 or less, or `ed` is less than 0 (error `InvalidInput`). It also fails when the formula gives no positive finite number (error `NoValue`). To fix `InvalidInput`, give a finite input inside the limits. `NoValue` means that the formula has no value there.
- **Example:**

  ```rust
  use ricemath_fluid_friction::romeo_2002;
  let fd = romeo_2002(1e5_f64, 1e-4)?;
  println!("{fd:.6}");
  ```

  ```text
  0.018530
  ```

- **Method:** It uses the formula of Romeo (2002), written as one expression.

### `sonnad_goudar_2006`

- **In plain words:** Tells you the friction factor for swirling flow in a rough pipe, with the formula of Sonnad and Goudar (2006). You need it when you want to compare this formula with others, or to repeat a published result.
- **Call:**

  ```rust
  pub fn sonnad_goudar_2006<T: Float>(re: T, ed: T) -> Result<T, Error>
  ```

- **Inputs:**

  - `re` (`T`, no unit): The Reynolds number. Best range: 4000 to 100 million; roughness 0.000001 to 0.05. Limits: Must be a finite number greater than 0.
  - `ed` (`T`, no unit): The relative roughness (roughness divided by diameter). Limits: Must be a finite number of 0 or more.

- **Result:** Type `T` (`f32` or `f64`). The Darcy friction factor, a number with no unit, greater than 0.
- **Errors:** It fails when `re` or `ed` is not a finite number, `re` is 0 or less, or `ed` is less than 0 (error `InvalidInput`). It also fails when the formula gives no positive finite number (error `NoValue`). To fix `InvalidInput`, give a finite input inside the limits. `NoValue` means that the formula has no value there.
- **Example:**

  ```rust
  use ricemath_fluid_friction::sonnad_goudar_2006;
  let fd = sonnad_goudar_2006(1e5_f64, 1e-4)?;
  println!("{fd:.6}");
  ```

  ```text
  0.018597
  ```

- **Method:** It uses the formula of Sonnad and Goudar (2006), written as one expression.

### `rao_kumar_2007`

- **In plain words:** Tells you the friction factor for swirling flow in a rough pipe, with the formula of Rao and Kumar (2007). You need it when you want to compare this formula with others, or to repeat a published result.
- **Call:**

  ```rust
  pub fn rao_kumar_2007<T: Float>(re: T, ed: T) -> Result<T, Error>
  ```

- **Inputs:**

  - `re` (`T`, no unit): The Reynolds number. The author gave no range. Limits: Must be a finite number greater than 0.
  - `ed` (`T`, no unit): The relative roughness (roughness divided by diameter). Limits: Must be a finite number of 0 or more.

- **Result:** Type `T` (`f32` or `f64`). The Darcy friction factor, a number with no unit, greater than 0.
- **Errors:** It fails when `re` or `ed` is not a finite number, `re` is 0 or less, or `ed` is less than 0 (error `InvalidInput`). It also fails when the formula gives no positive finite number (error `NoValue`). To fix `InvalidInput`, give a finite input inside the limits. `NoValue` means that the formula has no value there.
- **Example:**

  ```rust
  use ricemath_fluid_friction::rao_kumar_2007;
  let fd = rao_kumar_2007(1e5_f64, 1e-4)?;
  println!("{fd:.6}");
  ```

  ```text
  0.011978
  ```

- **Method:** It uses the formula of Rao and Kumar (2007), written as one expression.

### `buzzelli_2008`

- **In plain words:** Tells you the friction factor for swirling flow in a rough pipe, with the formula of Buzzelli (2008). You need it when you want to compare this formula with others, or to repeat a published result.
- **Call:**

  ```rust
  pub fn buzzelli_2008<T: Float>(re: T, ed: T) -> Result<T, Error>
  ```

- **Inputs:**

  - `re` (`T`, no unit): The Reynolds number. The author gave no range. Limits: Must be a finite number greater than 0.
  - `ed` (`T`, no unit): The relative roughness (roughness divided by diameter). Limits: Must be a finite number of 0 or more.

- **Result:** Type `T` (`f32` or `f64`). The Darcy friction factor, a number with no unit, greater than 0.
- **Errors:** It fails when `re` or `ed` is not a finite number, `re` is 0 or less, or `ed` is less than 0 (error `InvalidInput`). It also fails when the formula gives no positive finite number (error `NoValue`). To fix `InvalidInput`, give a finite input inside the limits. `NoValue` means that the formula has no value there.
- **Example:**

  ```rust
  use ricemath_fluid_friction::buzzelli_2008;
  let fd = buzzelli_2008(1e5_f64, 1e-4)?;
  println!("{fd:.6}");
  ```

  ```text
  0.018514
  ```

- **Method:** It uses the formula of Buzzelli (2008), written as one expression.

### `avci_karagoz_2009`

- **In plain words:** Tells you the friction factor for swirling flow in a rough pipe, with the formula of Avci and Karagoz (2009). You need it when you want to compare this formula with others, or to repeat a published result.
- **Call:**

  ```rust
  pub fn avci_karagoz_2009<T: Float>(re: T, ed: T) -> Result<T, Error>
  ```

- **Inputs:**

  - `re` (`T`, no unit): The Reynolds number. The author gave no range. Limits: Must be a finite number greater than 0.
  - `ed` (`T`, no unit): The relative roughness (roughness divided by diameter). Limits: Must be a finite number of 0 or more.

- **Result:** Type `T` (`f32` or `f64`). The Darcy friction factor, a number with no unit, greater than 0.
- **Errors:** It fails when `re` or `ed` is not a finite number, `re` is 0 or less, or `ed` is less than 0 (error `InvalidInput`). It also fails when the formula gives no positive finite number (error `NoValue`). To fix `InvalidInput`, give a finite input inside the limits. `NoValue` means that the formula has no value there.
- **Example:**

  ```rust
  use ricemath_fluid_friction::avci_karagoz_2009;
  let fd = avci_karagoz_2009(1e5_f64, 1e-4)?;
  println!("{fd:.6}");
  ```

  ```text
  0.018571
  ```

- **Method:** It uses the formula of Avci and Karagoz (2009), written as one expression.

### `papaevangelo_2010`

- **In plain words:** Tells you the friction factor for swirling flow in a rough pipe, with the formula of Papaevangelo (2010). You need it when you want to compare this formula with others, or to repeat a published result.
- **Call:**

  ```rust
  pub fn papaevangelo_2010<T: Float>(re: T, ed: T) -> Result<T, Error>
  ```

- **Inputs:**

  - `re` (`T`, no unit): The Reynolds number. Best range: 10000 to 10 million; roughness 0.00001 to 0.001. Limits: Must be a finite number greater than 0.
  - `ed` (`T`, no unit): The relative roughness (roughness divided by diameter). Limits: Must be a finite number of 0 or more.

- **Result:** Type `T` (`f32` or `f64`). The Darcy friction factor, a number with no unit, greater than 0.
- **Errors:** It fails when `re` or `ed` is not a finite number, `re` is 0 or less, or `ed` is less than 0 (error `InvalidInput`). It also fails when the formula gives no positive finite number (error `NoValue`). To fix `InvalidInput`, give a finite input inside the limits. `NoValue` means that the formula has no value there.
- **Example:**

  ```rust
  use ricemath_fluid_friction::papaevangelo_2010;
  let fd = papaevangelo_2010(1e5_f64, 1e-4)?;
  println!("{fd:.6}");
  ```

  ```text
  0.018525
  ```

- **Method:** It uses the formula of Papaevangelo (2010), written as one expression.

### `brkic_2011_1`

- **In plain words:** Tells you the friction factor for swirling flow in a rough pipe, with the formula of Brkic (2011), first formula. You need it when you want to compare this formula with others, or to repeat a published result.
- **Call:**

  ```rust
  pub fn brkic_2011_1<T: Float>(re: T, ed: T) -> Result<T, Error>
  ```

- **Inputs:**

  - `re` (`T`, no unit): The Reynolds number. The author gave no range. Limits: Must be a finite number greater than 0.
  - `ed` (`T`, no unit): The relative roughness (roughness divided by diameter). Limits: Must be a finite number of 0 or more.

- **Result:** Type `T` (`f32` or `f64`). The Darcy friction factor, a number with no unit, greater than 0.
- **Errors:** It fails when `re` or `ed` is not a finite number, `re` is 0 or less, or `ed` is less than 0 (error `InvalidInput`). It also fails when the formula gives no positive finite number (error `NoValue`). To fix `InvalidInput`, give a finite input inside the limits. `NoValue` means that the formula has no value there.
- **Example:**

  ```rust
  use ricemath_fluid_friction::brkic_2011_1;
  let fd = brkic_2011_1(1e5_f64, 1e-4)?;
  println!("{fd:.6}");
  ```

  ```text
  0.018125
  ```

- **Method:** It uses the formula of Brkic (2011), first formula, written as one expression.

### `brkic_2011_2`

- **In plain words:** Tells you the friction factor for swirling flow in a rough pipe, with the formula of Brkic (2011), second formula. You need it when you want to compare this formula with others, or to repeat a published result.
- **Call:**

  ```rust
  pub fn brkic_2011_2<T: Float>(re: T, ed: T) -> Result<T, Error>
  ```

- **Inputs:**

  - `re` (`T`, no unit): The Reynolds number. The author gave no range. Limits: Must be a finite number greater than 0.
  - `ed` (`T`, no unit): The relative roughness (roughness divided by diameter). Limits: Must be a finite number of 0 or more.

- **Result:** Type `T` (`f32` or `f64`). The Darcy friction factor, a number with no unit, greater than 0.
- **Errors:** It fails when `re` or `ed` is not a finite number, `re` is 0 or less, or `ed` is less than 0 (error `InvalidInput`). It also fails when the formula gives no positive finite number (error `NoValue`). To fix `InvalidInput`, give a finite input inside the limits. `NoValue` means that the formula has no value there.
- **Example:**

  ```rust
  use ricemath_fluid_friction::brkic_2011_2;
  let fd = brkic_2011_2(1e5_f64, 1e-4)?;
  println!("{fd:.6}");
  ```

  ```text
  0.018620
  ```

- **Method:** It uses the formula of Brkic (2011), second formula, written as one expression.

### `fang_2011`

- **In plain words:** Tells you the friction factor for swirling flow in a rough pipe, with the formula of Fang (2011). You need it when you want to compare this formula with others, or to repeat a published result.
- **Call:**

  ```rust
  pub fn fang_2011<T: Float>(re: T, ed: T) -> Result<T, Error>
  ```

- **Inputs:**

  - `re` (`T`, no unit): The Reynolds number. Best range: 3000 to 100 million; roughness 0 to 0.05. Limits: Must be a finite number greater than 0.
  - `ed` (`T`, no unit): The relative roughness (roughness divided by diameter). Limits: Must be a finite number of 0 or more.

- **Result:** Type `T` (`f32` or `f64`). The Darcy friction factor, a number with no unit, greater than 0.
- **Errors:** It fails when `re` or `ed` is not a finite number, `re` is 0 or less, or `ed` is less than 0 (error `InvalidInput`). It also fails when the formula gives no positive finite number (error `NoValue`). To fix `InvalidInput`, give a finite input inside the limits. `NoValue` means that the formula has no value there.
- **Example:**

  ```rust
  use ricemath_fluid_friction::fang_2011;
  let fd = fang_2011(1e5_f64, 1e-4)?;
  println!("{fd:.6}");
  ```

  ```text
  0.018481
  ```

- **Method:** It uses the formula of Fang (2011), written as one expression.

### `friction_factor`

- **In plain words:** Tells you the friction factor when you do not care which formula is used. It uses the smooth-flow formula for slow flow and the Clamond solution for fast flow.
- **Call:**

  ```rust
  pub fn friction_factor<T: Float>(re: T, ed: T) -> Result<T, Error>
  ```

- **Inputs:**

  - `re` (`T`, no unit): The Reynolds number. Limits: Must be a finite number greater than 0.
  - `ed` (`T`, no unit): The relative roughness (roughness divided by diameter). Limits: Must be a finite number of 0 or more.

- **Result:** Type `T` (`f32` or `f64`). The Darcy friction factor, a number with no unit, greater than 0.
- **Errors:** It fails when `re` or `ed` is not a finite number, `re` is 0 or less, or `ed` is less than 0 (error `InvalidInput`). It also fails when the formula gives no positive finite number (error `NoValue`). To fix `InvalidInput`, give a finite input inside the limits. `NoValue` means that the formula has no value there.
- **Example:**

  ```rust
  use ricemath_fluid_friction::friction_factor;
  let fd = friction_factor(1e5_f64, 1e-4)?;
  println!("{fd:.6}");
  ```

  ```text
  0.018514
  ```

- **Method:** It calls `friction_factor_with` with the method `Clamond`.

### `friction_factor_with`

- **In plain words:** Tells you the friction factor with the method that you pick. Use it when you want to compare methods or to repeat the work of a book.
- **Call:**

  ```rust
  pub fn friction_factor_with<T: Float>(
      method: Method,
      re: T,
      ed: T,
  ) -> Result<T, Error>
  ```

- **Inputs:**

  - `method` (`Method`, no unit): One value of `Method`, for example `Method::Moody`. Limits: Any value of `Method`.
  - `re` (`T`, no unit): The Reynolds number. Limits: Must be a finite number greater than 0.
  - `ed` (`T`, no unit): The relative roughness (roughness divided by diameter). The function checks both inputs, even when the method does not use `ed`. Limits: Must be a finite number of 0 or more.

- **Result:** Type `T` (`f32` or `f64`). The Darcy friction factor, a number with no unit, greater than 0. Below the Reynolds number 2040 every method gives the laminar value.
- **Errors:** It fails when `re` or `ed` is not a finite number, `re` is 0 or less, or `ed` is less than 0 (error `InvalidInput`). It also fails when the formula gives no positive finite number (error `NoValue`). To fix `InvalidInput`, give a finite input inside the limits. `NoValue` means that the formula has no value there.
- **Example:**

  ```rust
  use ricemath_fluid_friction::{Method, friction_factor_with};
  let fd = friction_factor_with(Method::Haaland, 1e5_f64, 1e-4)?;
  println!("{fd:.6}");
  ```

  ```text
  0.018265
  ```

- **Method:** It checks the inputs, uses the laminar formula below 2040, and calls the chosen function above it.
- **Type `Method`:** `Method` is an enum that names one way to find the friction factor. It has 34 variants and no fields. The variant name is the function name in upper camel case, for example `Method::Haaland` for `haaland` and `Method::Alshul1952` for `alshul_1952`. Two names differ: `Method::Brkic2011One` is `brkic_2011_1` and `Method::Brkic2011Two` is `brkic_2011_2`. `Method::ALL` lists all 34 values. `Method::name` gives the text name of a value, for example `"haaland"`.
- **Constant `LAMINAR_TRANSITION_PIPE`:** The value is 2040.0. Below this Reynolds number, both dispatchers use the laminar formula, also for a selected method. To bypass this rule, call a named correlation directly.

### `darcy_weisbach`

- **In plain words:** Tells you how much pressure the fluid loses along a pipe, when you already know the friction factor and the speed.
- **Call:**

  ```rust
  pub fn darcy_weisbach<T: Float>(
      fd: T,
      l: T,
      d: T,
      rho: T,
      v: T,
  ) -> Result<T, Error>
  ```

- **Inputs:**

  - `fd` (`T`, no unit): The Darcy friction factor. Limits: Must be finite and greater than 0.
  - `l` (`T`, unit m): The pipe length in m. Limits: Must be finite and greater than 0.
  - `d` (`T`, unit m): The inside diameter in m. Limits: Must be finite and greater than 0.
  - `rho` (`T`, unit kg/m³): The fluid density in kg/m3. Limits: Must be finite and greater than 0.
  - `v` (`T`, unit m/s): The mean speed in m/s. Limits: Must be finite and 0 or more.

- **Result:** Type `T`. The pressure drop in Pa, greater than 0.
- **Errors:** It fails when `fd`, `l`, `d` or `rho` is not finite or is 0 or less, or `v` is not finite or is less than 0 (error `InvalidInput`). It also fails when the result is not positive and finite, for example when `v` is 0 (error `NoValue`). To fix `InvalidInput`, give a finite input inside the limits. `NoValue` means that the formula has no value there.
- **Example:**

  ```rust
  use ricemath_fluid_friction::darcy_weisbach;
  let dp = darcy_weisbach(0.02_f64, 10.0, 0.1, 1000.0, 2.0)?;
  println!("{dp:.3} Pa");
  ```

  ```text
  4000.000 Pa
  ```

- **Method:** It multiplies the friction factor, the length divided by the diameter, and half of the density times the speed squared.

### `one_phase_dp`

- **In plain words:** Tells you how much pressure a single liquid or gas loses along a round pipe, when you know how much flows and what the fluid is.
- **Call:**

  ```rust
  pub fn one_phase_dp<T: Float>(
      m: T,
      rho: T,
      mu: T,
      d: T,
      roughness: T,
      l: T,
  ) -> Result<T, Error>
  ```

- **Inputs:**

  - `m` (`T`, unit kg/s): The mass flow in kg/s. Limits: Must be finite and greater than 0.
  - `rho` (`T`, unit kg/m³): The fluid density in kg/m3. Limits: Must be finite and greater than 0.
  - `mu` (`T`, unit Pa·s): The dynamic viscosity in Pa s. Limits: Must be finite and greater than 0.
  - `d` (`T`, unit m): The inside diameter in m. Limits: Must be finite and greater than 0.
  - `roughness` (`T`, unit m): The wall roughness in m (not divided by the diameter). Use 0 for a smooth pipe. Limits: Must be finite and 0 or more.
  - `l` (`T`, unit m): The pipe length in m. Limits: Must be finite and greater than 0.

- **Result:** Type `T`. The pressure drop in Pa, greater than 0.
- **Errors:** It fails when an input is outside its range (error `InvalidInput`). It also fails when a value that the function works out, such as the speed, is not finite, or when the result is not positive and finite (error `NoValue`). To fix `InvalidInput`, give a finite input inside the limits. `NoValue` means that the formula has no value there.
- **Example:**

  ```rust
  use ricemath_fluid_friction::one_phase_dp;
  let dp = one_phase_dp(10.0_f64, 1000.0, 1e-5, 0.1, 0.0, 1.0)?;
  println!("{dp:.3} Pa");
  ```

  ```text
  63.434 Pa
  ```

- **Method:** It works out the speed and the Reynolds number, finds the friction factor with `friction_factor`, and then uses `darcy_weisbach`.

### Batch functions and SIMD

The module `ricemath_fluid_friction::batch` has `friction_factor_with_batch`, `friction_factor_batch` and `darcy_weisbach_batch`. They calculate many inputs in one call. They read input slices and write one `Result<T, Error>` for each lane into an output slice. The results have the same bits as the scalar functions.

- Slices of different lengths give `BatchError::LengthMismatch { expected, found }`. `expected` is the length of the first input slice. `found` is the length of the first slice that differs. No lane is written.
- An error in one lane goes into that lane of the output slice. It does not fail the call.
- Vector code handles the laminar, Blasius and Darcy-Weisbach lanes. The other methods call `libm` and stay scalar for each lane.
- The default build uses scalar kernels. With the `simd` feature, the crate picks the kernel at run time: x86-64-v3 AVX2, aarch64 NEON, or scalar on other targets. In `no_std` without the target feature, the kernel is scalar.
- Unsafe code is only in `src/simd/`. Only the `simd` feature compiles it.
- `RICEMATH_FLUID_FRICTION_BATCH_KERNEL=scalar` forces the scalar kernel.
- The [measured benchmarks](https://github.com/ricemath/ricemath-fluid-friction/blob/main/docs/benchmarks.md) give the timings and how to run them again.

The following four functions are in the Rust module `ricemath_fluid_friction::duct_laminar`.
They are for fully developed laminar flow. Their language bindings are separate work.

### `rectangular_laminar_product`

**In plain words:** Gives the Darcy friction factor times Reynolds number for smooth layers of flow in a rectangular duct.

Rust: `rectangular_laminar_product(0.5_f64)?`. Divide the result by Reynolds number to get the Darcy factor. Both numbers have no unit. The aspect ratio is the smaller side divided by the larger side, from 0 to 1. Zero gives the limit for parallel plates. Use fully developed laminar flow and Reynolds number based on hydraulic diameter. A nonfinite or out-of-range ratio returns `InvalidInput`.

- **Call:**

  ```rust
  pub fn rectangular_laminar_product<T: Float>(
      aspect_ratio: T,
  ) -> Result<T, Error>
  ```

- **Inputs:**

  - `aspect_ratio` (`T`, no unit): Finite smaller/larger side ratio in [0, 1]. Zero denotes parallel plates.
- **Result:** Dimensionless Darcy friction factor times Reynolds number based on hydraulic diameter.
- **Errors:** `InvalidInput` for inputs outside the limits. The diameter functions return `NoValue` if the positive result cannot be represented. Give finite inputs in range to fix `InvalidInput`; use another common length unit to avoid overflow for a diameter.
- **Example:**

  ```rust
  use ricemath_fluid_friction::duct_laminar::{
      rectangular_laminar_product,
  };
  let value = rectangular_laminar_product(0.0_f64)?;
  println!("{value:.6}");
  ```

  ```text
  96.000000
  ```

- **Method:** A separated no-slip Poisson velocity series.

### `annular_laminar_product`

**In plain words:** Gives the Darcy friction factor times Reynolds number for smooth layers of flow between concentric round walls.

Rust: `annular_laminar_product(0.5_f64)?`. Divide the result by Reynolds number to get the Darcy factor. Both numbers have no unit. The radius ratio is inner radius divided by outer radius, from 0 up to but excluding 1. Zero gives a round pipe. Use fully developed laminar flow and Reynolds number based on hydraulic diameter. A nonfinite or out-of-range ratio returns `InvalidInput`.

- **Call:**

  ```rust
  pub fn annular_laminar_product<T: Float>(
      radius_ratio: T,
  ) -> Result<T, Error>
  ```

- **Inputs:**

  - `radius_ratio` (`T`, no unit): Finite inner/outer radius ratio in [0, 1). Zero denotes a round pipe.
- **Result:** Dimensionless Darcy friction factor times Reynolds number based on hydraulic diameter.
- **Errors:** `InvalidInput` for inputs outside the limits. The diameter functions return `NoValue` if the positive result cannot be represented. Give finite inputs in range to fix `InvalidInput`; use another common length unit to avoid overflow for a diameter.
- **Example:**

  ```rust
  use ricemath_fluid_friction::duct_laminar::{
      annular_laminar_product,
  };
  let value = annular_laminar_product(0.0_f64)?;
  println!("{value:.6}");
  ```

  ```text
  64.000000
  ```

- **Method:** The exact no-slip radial velocity solution.

### `rectangular_hydraulic_diameter`

**In plain words:** Turns the width and height of a rectangular duct into its hydraulic diameter.

Rust: `rectangular_hydraulic_diameter(2.0_f64, 1.0)?`. Both sides must be finite and greater than zero. Use the same length unit for both sides; the result has that unit (metres in SI). Either side may come first. Bad sides return `InvalidInput`; an unrepresentable result returns `NoValue`.

- **Call:**

  ```rust
  pub fn rectangular_hydraulic_diameter<T: Float>(
      width: T,
      height: T,
  ) -> Result<T, Error>
  ```

- **Inputs:**

  - `width` and `height` (`T`, length): Finite positive sides in one common length unit, such as metres.
- **Result:** Hydraulic diameter, in the same length unit as the sides.
- **Errors:** `InvalidInput` for inputs outside the limits. The diameter functions return `NoValue` if the positive result cannot be represented. Give finite inputs in range to fix `InvalidInput`; use another common length unit to avoid overflow for a diameter.
- **Example:**

  ```rust
  use ricemath_fluid_friction::duct_laminar::{
      rectangular_hydraulic_diameter,
  };
  let value = rectangular_hydraulic_diameter(2.0_f64, 2.0)?;
  println!("{value:.6}");
  ```

  ```text
  2.000000
  ```

- **Method:** Four times area divided by wetted perimeter.

### `annular_hydraulic_diameter`

**In plain words:** Gives the hydraulic diameter of the space between concentric round walls.

Rust: `annular_hydraulic_diameter(1.0_f64, 2.0)?`. Pass the inner radius first, then the outer radius. Both must be finite, with zero or positive inner radius and a larger outer radius. Use the same length unit for both; the result has that unit (metres in SI). Bad radii return `InvalidInput`; an unrepresentable result returns `NoValue`.

- **Call:**

  ```rust
  pub fn annular_hydraulic_diameter<T: Float>(
      inner_radius: T,
      outer_radius: T,
  ) -> Result<T, Error>
  ```

- **Inputs:**

  - `inner_radius` and `outer_radius` (`T`, length): Finite radii in one common length unit, with 0 <= inner_radius < outer_radius.
- **Result:** Hydraulic diameter, in the same length unit as the radii.
- **Errors:** `InvalidInput` for inputs outside the limits. The diameter functions return `NoValue` if the positive result cannot be represented. Give finite inputs in range to fix `InvalidInput`; use another common length unit to avoid overflow for a diameter.
- **Example:**

  ```rust
  use ricemath_fluid_friction::duct_laminar::{
      annular_hydraulic_diameter,
  };
  let value = annular_hydraulic_diameter(1.0_f64, 2.0)?;
  println!("{value:.6}");
  ```

  ```text
  2.000000
  ```

- **Method:** Twice the difference between outer and inner radius.

## Errors

All scalar functions return the non-exhaustive [`Error`](https://github.com/ricemath/ricemath-fluid-friction/blob/main/src/input.rs) type:

- `InvalidInput { name, reason }`: an input is not finite, or it is outside its domain.
- `NoValue { reason }`: the formula gave no positive finite value, or it found no solution.

Input rules:

- Friction functions require a finite `re > 0` and a finite `ed >= 0` where these inputs occur. Both dispatchers check both inputs, also when a method uses only one.
- `darcy_weisbach` requires finite positive `fd`, `l`, `d` and `rho`, and a finite `v >= 0`. Zero velocity returns `NoValue`.
- `one_phase_dp` requires finite positive `m`, `rho`, `mu`, `d` and `l`, and a finite `roughness >= 0`. It passes on the errors of the friction factor and of the pressure drop.

The linked specs give the stated range of each correlation. A function does not reject an input only because it is outside that range.
`von_karman(0)` returns `NoValue`. Formula overflow, underflow to zero and invalid intermediate values can also return `NoValue`.
The dispatchers use laminar flow below `LAMINAR_TRANSITION_PIPE = 2040`, also when you select a method.
To bypass this rule, call a named correlation directly.

## Number types

The plain `name` form takes `f64`. The `name_f32` form takes `f32` and rounds each input one time to `f64` before the calculation. The `name_u` form takes measured numbers (values with standard deviations). The `name_ratio` form takes integers and exact ratios; the result is exact when the formula and inputs allow an exact result. A 64-bit integer that `f64` cannot hold is an error, not a rounded input. The complete function list is in `docs/number-forms.tsv`.

For example, `laminar(128.0_f64)` gives `0.5`, `laminar_f32(128.0_f32)` gives `0.5_f32`, `laminar_u(Measured::new(128.0, 0.0))` gives a measured `0.5`, and `laminar_ratio(128_i64)` gives the exact ratio `1/2`.
For `no_std`, set `default-features = false` in the dependency entry. This disables the default `std` feature. The core crate allocates nothing and forbids unsafe code in the default build. Transcendental math uses `libm`.

## Numbers with an uncertainty

If you know how far each input can be wrong, give each input as a measured number: a value and its standard deviation. The result then has a standard deviation too.

| Plain call | Uncertain call |
|---|---|
| `colebrook(1e5, 1e-4)` | `colebrook_u(re, ed)` |
| gives `0.018513866077471644` | gives `0.018513866077471644 +/- 0.0000613793877096469` |

Here `re` is 1e5 with a standard deviation of 1e3, and `ed` is 1e-4 with a standard deviation of 1e-5. The [guide to numbers with an uncertainty](https://github.com/ricemath/ricemath-fluid-friction/blob/main/docs/guide/numbers-with-an-uncertainty.md) has the full example, the warnings and the limits of the method.

## Accuracy

Each function was compared with reference answers. The [validation report](https://github.com/ricemath/ricemath-fluid-friction/blob/main/docs/validation-report.json) has an entry for each function that has reference rows, for each type. The friction-factor entries use 4,484 test rows for `f64` and 4,482 for `f32`. These include 29 rows for each type where the right answer is no value.

- The first comparison uses an mpmath reference that works with 60 digits. The error is in units of the machine epsilon (the smallest relative step of the type). The largest error is 13.56 for `f64` and 9.95 for `f32`.
- The second comparison uses the Python library fluids in float64. The largest relative difference is 1.09e-14 for `f64` and 1.19e-06 for `f32`.
- The third check tests properties of the results, with measured bands around Colebrook. There are 2,891 band rows for `f64` and 2,540 for `f32`. These rows are part of the rows above.

These measurements apply to the test inputs. They are not an error bound over the full domain.
The report covers `friction_factor_with` for each method. `darcy_weisbach` has no separate report entry.

## Sources

The [bibliography](https://github.com/ricemath/ricemath-fluid-friction/blob/main/docs/bibliography/README.md) names the source of each function.

- The formulas follow the Python library fluids by Caleb Bell (MIT licence). The Rust code is new: it is written from the formulas.
- Each correlation comes from a published paper. The papers were not read for this crate. Each citation comes from fluids and says so.
- The Lambert W method for Colebrook follows Fritsch, Shafer and Crowley (1973), with a start value of Winitzki (2003). Nobody read these two sources. The formulas are written as commonly given.
- Release 0.1 covers single-phase flow in round pipes: laminar flow, Colebrook, Clamond, Blasius, the smooth-pipe and rough-pipe laws, and the 28 explicit correlations of fluids. The specs of the crate keep the full citation of each function. The specification test rejects the locator `missing`.
- The [provenance page](https://github.com/ricemath/ricemath-fluid-friction/blob/main/PROVENANCE.d/_frame.md) lists every source, its licence, the citation table with its Read column, and the oracle tools. See [NOTICE](https://github.com/ricemath/ricemath-fluid-friction/blob/main/NOTICE) for third-party notices.

## Release notes

Newest first. The [full change log](https://github.com/ricemath/ricemath-fluid-friction/blob/main/CHANGELOG.d/_frame.md) has more.

### Unreleased

- The SIMD kernels now need the `simd` feature. A default build uses the plain scalar code and forbids unsafe code.

### 0.1.2 - 2026-12-14

- New pages. Each function has a section in plain words with its inputs, its result, its errors and an example.
- No change to the functions or their results.

### 0.1.1 - 2026-12-08

- Crate `ricemath-fluid-friction` 0.1.1 is on crates.io.

### 0.1.0 - 2026-12-08

First release of the crate.

- The `Float` trait for `f32` and `f64`, the `Error` type, and checked inputs. The crate works without `std` and allocates nothing.
- Exact and limiting solutions: `laminar`, `colebrook` (with the Lambert W function), `clamond`, `blasius`, `prandtl_von_karman_nikuradse` and `von_karman`.
- 28 explicit correlations, from `moody` to `fang_2011`.
- `friction_factor`, `friction_factor_with`, `Method`, `darcy_weisbach` and `one_phase_dp`. All functions are at the crate root.
- Results are the same on every platform, because all maths goes through `libm`.
- The validation report lists the measured errors of each function.

## Help

Ask a question or report a fault on the [issues page](https://github.com/ricemath/ricemath-fluid-friction/issues).

Not in this language: alshul_1952_propagate, alshul_1952_u, avci_karagoz_2009_propagate, avci_karagoz_2009_u, barr_1981_propagate, barr_1981_u, blasius_propagate, blasius_u, brkic_2011_1_propagate, brkic_2011_1_u, brkic_2011_2_propagate, brkic_2011_2_u, buzzelli_2008_propagate, buzzelli_2008_u, chen_1979_propagate, chen_1979_u, churchill_1973_propagate, churchill_1973_u, churchill_1977_propagate, churchill_1977_u, clamond_propagate, clamond_u, colebrook_propagate, colebrook_u, darcy_weisbach_propagate, darcy_weisbach_u, eck_1973_propagate, eck_1973_u, fang_2011_propagate, fang_2011_u, friction_factor_propagate, friction_factor_u, friction_factor_with_propagate, friction_factor_with_u, haaland_propagate, haaland_u, jain_1976_propagate, jain_1976_u, laminar_propagate, laminar_u, manadilli_1997_propagate, manadilli_1997_u, moody_propagate, moody_u, one_phase_dp_propagate, one_phase_dp_u, papaevangelo_2010_propagate, papaevangelo_2010_u, prandtl_von_karman_nikuradse_propagate, prandtl_von_karman_nikuradse_u, rao_kumar_2007_propagate, rao_kumar_2007_u, romeo_2002_propagate, romeo_2002_u, round_1980_propagate, round_1980_u, serghides_1_propagate, serghides_1_u, serghides_2_propagate, serghides_2_u, shacham_1980_propagate, shacham_1980_u, sonnad_goudar_2006_propagate, sonnad_goudar_2006_u, swamee_jain_1976_propagate, swamee_jain_1976_u, tsal_1989_propagate, tsal_1989_u, von_karman_propagate, von_karman_u, wood_1966_propagate, wood_1966_u, zigrang_sylvester_1_propagate, zigrang_sylvester_1_u, zigrang_sylvester_2_propagate, zigrang_sylvester_2_u

---
**[justanyone.com](https://justanyone.com)** is the home page of Kevin J. Rice, who makes this library.

Copyright (c) 2026 Kevin J. Rice. Licensed under the [MIT licence](https://github.com/ricemath/ricemath-fluid-friction/blob/main/LICENSE-MIT) or the [Apache Licence 2.0](https://github.com/ricemath/ricemath-fluid-friction/blob/main/LICENSE-APACHE), at your option.

<!-- user-page -->
