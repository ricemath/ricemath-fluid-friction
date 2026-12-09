# ricemath-fluid-friction

This crate calculates the Darcy friction factor (dimensionless) and the Darcy-Weisbach pressure drop (Pa) in Rust.
It is for engineers and scientists who model single-phase flow in round pipes.
It has laminar flow, Colebrook, Clamond, Blasius, the smooth-pipe and rough-pipe laws, and the 28 explicit correlations of fluids.
The formulas follow fluids by Caleb Bell. Tests compare each formula with an mpmath oracle at 60 digits.

- `no_std` support: disable the default `std` feature.
- No allocation.
- No unsafe code in the default build.
- Each function accepts `f32` and `f64`.
- Same bits on every platform: all transcendental math uses `libm`.
- One dependency: `libm`.

## Install

Add the crate with Cargo:

```sh
cargo add ricemath-fluid-friction
```

Or add this line to the `[dependencies]` section of your Cargo.toml:

```toml
ricemath-fluid-friction = "0.1"
```

For `no_std`, add `default-features = false` to the dependency entry.

For JavaScript (Node 22 or later), install the npm package:

```sh
npm install @ricemath/fluid-friction
```

See [docs/wasm.md](docs/wasm.md).

## Example

This example calculates a Darcy factor and a pipe pressure drop with the default method.
The block is the body of a function that returns `Result<(), ricemath_fluid_friction::Error>`.

```rust
use ricemath_fluid_friction::{friction_factor, one_phase_dp};
let re = 1e5_f64; // Reynolds number (dimensionless)
let ed = 1e-4; // absolute roughness / diameter (dimensionless)
let fd = friction_factor(re, ed)?; // Darcy friction factor
assert!(fd.is_finite() && fd > 0.0);
// Mass flow kg/s, density kg/m³, viscosity Pa·s, diameter m,
// absolute roughness m, length m; pressure drop is in Pa.
let dp = one_phase_dp(10.0_f64, 1000.0, 1e-5, 0.1, 0.0, 1.0)?;
assert!(dp.is_finite() && dp > 0.0);
Ok(())
```

## What you can calculate

Use the [guide index and “Which function do I need?” map](docs/guide/index.md) to find a task and its runnable example.

- [Calculate pipe friction factors from Reynolds number and relative roughness](docs/guide/pipe-friction-factor-from-reynolds-number.md): default method, laminar flow and Colebrook.
- [Select a pipe friction correlation](docs/guide/choose-pipe-friction-correlation.md): Clamond, Haaland, Swamee-Jain and the other explicit methods.
- [Calculate the Darcy-Weisbach pipe pressure drop](docs/guide/darcy-weisbach-pipe-pressure-drop.md): from a known friction factor, or from mass flow and fluid properties.

## Functions and units

This index follows the function re-exports in [the crate root](src/lib.rs).
`re` is the Reynolds number. `ed` is the absolute roughness divided by the pipe diameter. Both are dimensionless.
All functions return `Result<T, Error>`. `T` is `f32` or `f64`.
The friction factor is the Darcy factor. Each method link gives its formula, stated range and citations.

| Function | Returns | Main inputs | Note |
|---|---|---|---|
| `colebrook` | Darcy factor (dimensionless) | re, ed (dimensionless) | [Colebrook (1939), Lambert W solution.](spec/colebrook.yaml) |
| `friction_factor` | Darcy factor (dimensionless) | re, ed (dimensionless) | [Laminar below Re = 2040; otherwise Clamond.](spec/friction_factor.yaml) |
| `friction_factor_with` | Darcy factor (dimensionless) | `Method`, re, ed (dimensionless) | [Selected `Method`; laminar below Re = 2040.](spec/friction_factor_with.yaml) |
| `alshul_1952` | Darcy factor (dimensionless) | re, ed (dimensionless) | [Alshul (1952) explicit correlation.](spec/alshul_1952.yaml) |
| `churchill_1973` | Darcy factor (dimensionless) | re, ed (dimensionless) | [Churchill (1973) explicit correlation.](spec/churchill_1973.yaml) |
| `eck_1973` | Darcy factor (dimensionless) | re, ed (dimensionless) | [Eck (1973) explicit correlation.](spec/eck_1973.yaml) |
| `moody` | Darcy factor (dimensionless) | re, ed (dimensionless) | [Moody (1947) explicit correlation.](spec/moody.yaml) |
| `wood_1966` | Darcy factor (dimensionless) | re, ed (dimensionless) | [Wood (1966) explicit correlation.](spec/wood_1966.yaml) |
| `chen_1979` | Darcy factor (dimensionless) | re, ed (dimensionless) | [Chen (1979) explicit correlation.](spec/chen_1979.yaml) |
| `churchill_1977` | Darcy factor (dimensionless) | re, ed (dimensionless) | [Churchill (1977) explicit correlation.](spec/churchill_1977.yaml) |
| `jain_1976` | Darcy factor (dimensionless) | re, ed (dimensionless) | [Jain (1976) explicit correlation.](spec/jain_1976.yaml) |
| `round_1980` | Darcy factor (dimensionless) | re, ed (dimensionless) | [Round (1980) explicit correlation.](spec/round_1980.yaml) |
| `swamee_jain_1976` | Darcy factor (dimensionless) | re, ed (dimensionless) | [Swamee-Jain (1976) explicit correlation.](spec/swamee_jain_1976.yaml) |
| `barr_1981` | Darcy factor (dimensionless) | re, ed (dimensionless) | [Barr (1981) explicit correlation.](spec/barr_1981.yaml) |
| `haaland` | Darcy factor (dimensionless) | re, ed (dimensionless) | [Haaland (1983) explicit correlation.](spec/haaland.yaml) |
| `shacham_1980` | Darcy factor (dimensionless) | re, ed (dimensionless) | [Shacham (1980) explicit correlation.](spec/shacham_1980.yaml) |
| `zigrang_sylvester_1` | Darcy factor (dimensionless) | re, ed (dimensionless) | [Zigrang-Sylvester (1982), first approximation.](spec/zigrang_sylvester_1.yaml) |
| `zigrang_sylvester_2` | Darcy factor (dimensionless) | re, ed (dimensionless) | [Zigrang-Sylvester (1982), second approximation.](spec/zigrang_sylvester_2.yaml) |
| `manadilli_1997` | Darcy factor (dimensionless) | re, ed (dimensionless) | [Manadilli (1997) explicit correlation.](spec/manadilli_1997.yaml) |
| `romeo_2002` | Darcy factor (dimensionless) | re, ed (dimensionless) | [Romeo (2002) explicit correlation.](spec/romeo_2002.yaml) |
| `serghides_1` | Darcy factor (dimensionless) | re, ed (dimensionless) | [Serghides (1984), first approximation.](spec/serghides_1.yaml) |
| `serghides_2` | Darcy factor (dimensionless) | re, ed (dimensionless) | [Serghides (1984), second approximation.](spec/serghides_2.yaml) |
| `tsal_1989` | Darcy factor (dimensionless) | re, ed (dimensionless) | [Tsal (1989) explicit correlation.](spec/tsal_1989.yaml) |
| `avci_karagoz_2009` | Darcy factor (dimensionless) | re, ed (dimensionless) | [Avci-Karagoz (2009) explicit correlation.](spec/avci_karagoz_2009.yaml) |
| `buzzelli_2008` | Darcy factor (dimensionless) | re, ed (dimensionless) | [Buzzelli (2008) explicit correlation.](spec/buzzelli_2008.yaml) |
| `rao_kumar_2007` | Darcy factor (dimensionless) | re, ed (dimensionless) | [Rao-Kumar (2007) explicit correlation.](spec/rao_kumar_2007.yaml) |
| `sonnad_goudar_2006` | Darcy factor (dimensionless) | re, ed (dimensionless) | [Sonnad-Goudar (2006) explicit correlation.](spec/sonnad_goudar_2006.yaml) |
| `brkic_2011_1` | Darcy factor (dimensionless) | re, ed (dimensionless) | [Brkic (2011), first approximation.](spec/brkic_2011_1.yaml) |
| `brkic_2011_2` | Darcy factor (dimensionless) | re, ed (dimensionless) | [Brkic (2011), second approximation.](spec/brkic_2011_2.yaml) |
| `fang_2011` | Darcy factor (dimensionless) | re, ed (dimensionless) | [Fang (2011) explicit correlation.](spec/fang_2011.yaml) |
| `papaevangelo_2010` | Darcy factor (dimensionless) | re, ed (dimensionless) | [Papaevangelo (2010) explicit correlation.](spec/papaevangelo_2010.yaml) |
| `laminar` | Darcy factor (dimensionless) | re (dimensionless) | [Laminar round-pipe law, 64 / Re.](spec/laminar.yaml) |
| `blasius` | Darcy factor (dimensionless) | re (dimensionless) | [Blasius smooth-pipe correlation.](spec/blasius.yaml) |
| `clamond` | Darcy factor (dimensionless) | re, ed (dimensionless) | [Clamond (2009) solution of Colebrook.](spec/clamond.yaml) |
| `prandtl_von_karman_nikuradse` | Darcy factor (dimensionless) | re (dimensionless) | [Prandtl-von Karman-Nikuradse smooth-pipe law.](spec/prandtl_von_karman_nikuradse.yaml) |
| `von_karman` | Darcy factor (dimensionless) | ed (dimensionless) | [von Karman fully rough limit; no Reynolds input.](spec/von_karman.yaml) |
| `darcy_weisbach` | Pressure drop (Pa) | fd (dimensionless), l, d (m), rho (kg/m³), v (m/s) | [Darcy-Weisbach equation with a supplied Darcy factor.](spec/darcy_weisbach.yaml) |
| `one_phase_dp` | Pressure drop (Pa) | m (kg/s), rho (kg/m³), mu (Pa·s), d, roughness, l (m) | [Computes Reynolds number and uses the default friction factor.](spec/one_phase_dp.yaml) |

## Errors

All scalar functions return the non-exhaustive [`Error`](src/input.rs) type:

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

## Number types and no_std

The sealed `Float` trait supports `f32` and `f64`. Select the type with a suffix, for example `1e5_f32` or `1e5_f64`.
For `no_std`, set `default-features = false` in the dependency entry. This disables the default `std` feature.
The core crate allocates nothing. It forbids unsafe code in the default build. Transcendental math uses `libm`.

## Accuracy and validation

The [validation report](docs/validation-report.json) has 36 entries for each type.
It has 4,484 fixture rows for `f64` and 4,482 for `f32`. These include 29 `NoValue` rows for each type.

- Route O compares each formula with an mpmath oracle at 60 digits. `max_o_err` is the error in relative machine-epsilon units. The test compares it with the `k` of the fixture.
- Route X compares with fluids in float64. Its tolerance also includes the difference between fluids and the oracle.
- Route P checks properties, which include measured bands around Colebrook. There are 2,891 band rows for `f64` and 2,540 for `f32`. These rows are subsets of the reported rows.

These measurements apply to the fixture inputs. They are not an error bound over the full domain.
The report covers `friction_factor_with` for each method. `darcy_weisbach` has no separate report entry.

## Batch API and SIMD

`friction_factor_with_batch`, `friction_factor_batch` and `darcy_weisbach_batch` calculate many inputs in one call.
They read input slices and write output slices.
Slices of different lengths give `BatchError::LengthMismatch`.
The results have the same bits as the scalar functions.
Vector code handles the laminar, Blasius and Darcy-Weisbach lanes. The other methods call `libm` and stay scalar for each lane.

The default build uses scalar kernels. To enable SIMD, use `cargo add ricemath-fluid-friction --features simd`.
Unsafe code is only in `src/simd/`. Only this opt-in feature compiles it.

With `simd`, the crate selects the kernel at run time: x86-64-v3 AVX2, aarch64 NEON, or scalar on other targets.
In `no_std` without the target feature, the kernel is scalar.
`RICEMATH_FLUID_FRICTION_BATCH_KERNEL=scalar` forces the scalar kernel.
The [measured benchmarks](docs/benchmarks.md) give the timings and how to run them again.

## Other languages

### Python

The repository of this crate also contains a binding over the C library for Python (`pyrmathfluidfriction`, ctypes).
Status: complete, not yet published.
See [docs/python.md](docs/python.md).

### C

The repository of this crate also contains a binding over the Rust core for C: static and shared libraries in `capi/`.
Status: complete, not yet published.
See [docs/c-api.md](docs/c-api.md).

### WebAssembly and JavaScript

The repository of this crate also contains a binding over the C library for WebAssembly and JavaScript (Node and browser).
Status: complete, not yet published.
See [docs/wasm.md](docs/wasm.md).

### Go

The repository of this crate also contains a complete port for Go (standard library only, `float32` and `float64`).
Status: complete, not yet published.
See [docs/go.md](docs/go.md).

### Perl

The repository of this crate also contains a binding over the C library for Perl (FFI::Platypus).
Status: complete, not yet published.
See [docs/perl.md](docs/perl.md).

### Excel (Office add-in)

The repository of this crate also contains a binding over the WebAssembly module for Excel (Office.js custom functions, for example `=FLUIDFRICTION.COLEBROOK(A2, B2)`).
Status: complete, not yet published.
See [docs/excel.md](docs/excel.md).

### Excel (XLL add-in)

The repository of this crate also contains a binding over the C library for 64-bit Excel (a native XLL with the same function names).
Status: complete, not yet published.
See [docs/excel-xll.md](docs/excel-xll.md).

### MATLAB and Octave

The repository of this crate also contains a binding over the C library for MATLAB and Octave (one MEX gateway).
Status: complete, not yet published.
See [docs/matlab.md](docs/matlab.md).

## Citations and licence

Release 0.1 covers single-phase flow in round pipes: laminar flow, Colebrook, Clamond, Blasius, the smooth-pipe and rough-pipe laws, and the 28 explicit correlations of fluids.
A spec citation that no one read has `read: via` or `read: none`, and the not-read marker `not read: no locator`.
The specification test rejects the locator `missing`. No locator is invented.

The specs record fluids by Caleb Bell (MIT), `fluids/friction.py`, commit
`7737f7051109d4de62cfccfc38af37a9214c3103`, as `read: direct`, with each function's docstring and code as locator.
The papers below are `read: via` fluids, with `locator: not read: no locator`; their source texts were not read.
The per-function spec links in the index preserve the full citation and its provenance.

<details>
<summary>Correlation and pipe-flow references recorded in the specs</summary>

- Winning, H. and T. Coole. 'Explicit Friction Factor Accuracy and Computational Efficiency for Turbulent Flow in Pipes.' Flow, Turbulence and Combustion 90, no. 1 (January 1, 2013): 1-27. doi:10.1007/s10494-012-9419-7 ([record](spec/alshul_1952.yaml); `read: via`, `locator: not read: no locator`).
- Avci, Atakan, and Irfan Karagoz. 'A Novel Explicit Equation for Friction Factor in Smooth and Rough Pipes.' Journal of Fluids Engineering 131, no. 6 (2009): 061203. doi:10.1115/1.3129132. ([record](spec/avci_karagoz_2009.yaml); `read: via`, `locator: not read: no locator`).
- Barr, Dih, and Colebrook White. 'Technical Note. Solutions Of The Colebrook-White Function For Resistance To Uniform Turbulent Flow.' ICE Proceedings 71, no. 2 (January 6, 1981): 529-35. doi:10.1680/iicep.1981.1895. ([record](spec/barr_1981.yaml); `read: via`, `locator: not read: no locator`).
- Blasius, H.'Das Aehnlichkeitsgesetz bei Reibungsvorgängen in Flüssigkeiten.' In Mitteilungen über Forschungsarbeiten auf dem Gebiete des Ingenieurwesens, edited by Verein deutscher Ingenieure, 1-41. Berlin, Heidelberg: Springer Berlin Heidelberg, 1913. http://rd.springer.com/chapter/10.1007/978-3-662-02239-9_1. ([record](spec/blasius.yaml); `read: via`, `locator: not read: no locator`).
- Hager, W. H. 'Blasius: A Life in Research and Education.' In Experiments in Fluids, 566-571, 2003. ([record](spec/blasius.yaml); `read: via`, `locator: not read: no locator`).
- Brkic, Dejan. 'Review of Explicit Approximations to the Colebrook Relation for Flow Friction.' Journal of Petroleum Science and Engineering 77, no. 1 (April 2011): 34-48. doi:10.1016/j.petrol.2011.02.006. ([record](spec/brkic_2011_1.yaml); `read: via`, `locator: not read: no locator`).
- Buzzelli, D.: Calculating friction in one step. Mach. Des. 80, 54-55 (2008) ([record](spec/buzzelli_2008.yaml); `read: via`, `locator: not read: no locator`).
- Chen, Ning Hsing. 'An Explicit Equation for Friction Factor in Pipe.' Industrial & Engineering Chemistry Fundamentals 18, no. 3 (August 1, 1979): 296-97. doi:10.1021/i160071a019. ([record](spec/chen_1979.yaml); `read: via`, `locator: not read: no locator`).
- Churchill, Stuart W. 'Empirical Expressions for the Shear Stress in Turbulent Flow in Commercial Pipe.' AIChE Journal 19, no. 2 (March 1, 1973): 375-76. doi:10.1002/aic.690190228. ([record](spec/churchill_1973.yaml); `read: via`, `locator: not read: no locator`).
- Churchill, S.W.: Friction factor equation spans all fluid flow regimes. Chem. Eng. J. 91, 91-92 (1977) ([record](spec/churchill_1977.yaml); `read: via`, `locator: not read: no locator`).
- Clamond, Didier. 'Efficient Resolution of the Colebrook Equation.' Industrial & Engineering Chemistry Research 48, no. 7 (April 1, 2009): 3665-71. doi:10.1021/ie801626g. http://math.unice.fr/%7Edidierc/DidPublis/ICR_2009.pdf ([record](spec/clamond.yaml); `read: via`, `locator: not read: no locator`).
- Colebrook, C F.'Turbulent Flow in Pipes, with Particular Reference to the Transition Region Between the Smooth and Rough Pipe Laws.' Journal of the ICE 11, no. 4 (February 1, 1939): 133-156. doi:10.1680/ijoti.1939.13150. ([record](spec/colebrook.yaml); `read: via`, `locator: not read: no locator`).
- Crane Co. Flow of Fluids Through Valves, Fittings, and Pipe. Crane, 2009. ([record](spec/darcy_weisbach.yaml); `read: via`, `locator: not read: no locator`).
- Eck, B.: Technische Strömungslehre. Springer, New York (1973) ([record](spec/eck_1973.yaml); `read: via`, `locator: not read: no locator`).
- Fang, Xiande, Yu Xu, and Zhanru Zhou. 'New Correlations of Single-Phase Friction Factor for Turbulent Pipe Flow and Evaluation of Existing Single-Phase Friction Factor Correlations.' Nuclear Engineering and Design, The International Conference on Structural Mechanics in Reactor Technology (SMiRT19) Special Section, 241, no. 3 (March 2011): 897-902. doi:10.1016/j.nucengdes.2010.12.019. ([record](spec/fang_2011.yaml); `read: via`, `locator: not read: no locator`).
- Avila, Kerstin, David Moxey, Alberto de Lozar, Marc Avila, Dwight Barkley, and Björn Hof. 'The Onset of Turbulence in Pipe Flow.' Science 333, no. 6039 (July 8, 2011): 192-96. doi:10.1126/science.1203223. ([record](spec/friction_factor.yaml); `read: via`, `locator: not read: no locator`).
- Haaland, S. E. 'Simple and Explicit Formulas for the Friction Factor in Turbulent Pipe Flow.' Journal of Fluids Engineering 105, no. 1 (March 1, 1983): 89-90. doi:10.1115/1.3240948. ([record](spec/haaland.yaml); `read: via`, `locator: not read: no locator`).
- Jain, Akalank K. 'Accurate Explicit Equation for Friction Factor.' Journal of the Hydraulics Division 102, no. 5 (May 1976): 674-77. ([record](spec/jain_1976.yaml); `read: via`, `locator: not read: no locator`).
- Cengel, Yunus, and John Cimbala. Fluid Mechanics: Fundamentals and Applications. Boston: McGraw Hill Higher Education, 2006. ([record](spec/laminar.yaml); `read: via`, `locator: not read: no locator`).
- McKEON, B. J., C. J. SWANSON, M. V. ZAGAROLA, R. J. DONNELLY, and A. J. SMITS. 'Friction Factors for Smooth Pipe Flow.' Journal of Fluid Mechanics 511 (July 1, 2004): 41-44. doi:10.1017/S0022112004009796. ([record](spec/laminar.yaml); `read: via`, `locator: not read: no locator`).
- Manadilli, G.: Replace implicit equations with signomial functions. Chem. Eng. 104, 129 (1997) ([record](spec/manadilli_1997.yaml); `read: via`, `locator: not read: no locator`).
- Moody, L.F.: An approximate formula for pipe friction factors. Trans. Am. Soc. Mech. Eng. 69,1005-1006 (1947) ([record](spec/moody.yaml); `read: via`, `locator: not read: no locator`).
- Papaevangelou, G., Evangelides, C., Tzimopoulos, C.: A New Explicit Relation for the Friction Factor Coefficient in the Darcy-Weisbach Equation, pp. 166-172. Protection and Restoration of the Environment Corfu, Greece: University of Ioannina Greece and Stevens Institute of Technology New Jersey (2010) ([record](spec/papaevangelo_2010.yaml); `read: via`, `locator: not read: no locator`).
- Rennels, Donald C., and Hobart M. Hudson. Pipe Flow: A Practical and Comprehensive Guide. 1st edition. Hoboken, N.J: Wiley, 2012. ([record](spec/prandtl_von_karman_nikuradse.yaml); `read: via`, `locator: not read: no locator`).
- McGovern, Jim. 'Technical Note: Friction Factor Diagrams for Pipe Flow.' Paper, October 3, 2011. http://arrow.dit.ie/engschmecart/28. ([record](spec/prandtl_von_karman_nikuradse.yaml); `read: via`, `locator: not read: no locator`).
- Rao, A.R., Kumar, B.: Friction factor for turbulent pipe flow. Division of Mechanical Sciences, Civil Engineering Indian Institute of Science Bangalore, India ID Code 9587 (2007) ([record](spec/rao_kumar_2007.yaml); `read: via`, `locator: not read: no locator`).
- Romeo, Eva, Carlos Royo, and Antonio Monzon. 'Improved Explicit Equations for Estimation of the Friction Factor in Rough and Smooth Pipes.' Chemical Engineering Journal 86, no. 3 (April 28, 2002): 369-74. doi:10.1016/S1385-8947(01)00254-6. ([record](spec/romeo_2002.yaml); `read: via`, `locator: not read: no locator`).
- Round, G. F. 'An Explicit Approximation for the Friction Factor-Reynolds Number Relation for Rough and Smooth Pipes.' The Canadian Journal of Chemical Engineering 58, no. 1 (February 1, 1980): 122-23. doi:10.1002/cjce.5450580119. ([record](spec/round_1980.yaml); `read: via`, `locator: not read: no locator`).
- Serghides, T. K. (1984). 'Estimate friction factor accurately' Chemical Engineering, Vol. 91(5), pp. 63-64. ([record](spec/serghides_1.yaml); `read: via`, `locator: not read: no locator`).
- Shacham, M. 'Comments on: 'An Explicit Equation for Friction Factor in Pipe.'' Industrial & Engineering Chemistry Fundamentals 19, no. 2 (May 1, 1980): 228-228. doi:10.1021/i160074a019. ([record](spec/shacham_1980.yaml); `read: via`, `locator: not read: no locator`).
- Goudar, Chetan T., and Jagadeesh R. Sonnad. 'Explicit Friction Factor Correlation for Turbulent Flow in Smooth Pipes.' Industrial & Engineering Chemistry Research 42, no. 12 (2003): 2878-80. https://doi.org/10.1021/ie0300676. ([record](spec/sonnad_goudar_2006.yaml); `read: via`, `locator: not read: no locator`).
- Swamee, Prabhata K., and Akalank K. Jain. 'Explicit Equations for Pipe-Flow Problems.' Journal of the Hydraulics Division 102, no. 5 (May 1976): 657-664. ([record](spec/swamee_jain_1976.yaml); `read: via`, `locator: not read: no locator`).
- Tsal, R.J.: Altshul-Tsal friction factor equation. Heat-Piping-Air Cond. 8, 30-45 (1989) ([record](spec/tsal_1989.yaml); `read: via`, `locator: not read: no locator`).
- Wood, D.J.: An Explicit Friction Factor Relationship, vol. 60. Civil Engineering American Society of Civil Engineers (1966) ([record](spec/wood_1966.yaml); `read: via`, `locator: not read: no locator`).
- Zigrang, D. J., and N. D. Sylvester. 'Explicit Approximations to the Solution of Colebrook's Friction Factor Equation.' AIChE Journal 28, no. 3 (May 1, 1982): 514-15. doi:10.1002/aic.690280323. ([record](spec/zigrang_sylvester_1.yaml); `read: via`, `locator: not read: no locator`).

</details>

Fritsch, Shafer and Crowley (1973), for the Lambert W iteration, and Winitzki (2003), for its start value,
are `read: none`, `locator: not read: no locator` in [the Colebrook spec](spec/colebrook.yaml).
[Provenance](PROVENANCE.md) also records mpmath 1.3.0 (BSD-3-Clause) and numpy 2.3.5 (BSD-3-Clause) as oracle tools.
See [NOTICE](NOTICE) for third-party notices.

Licence: MIT OR Apache-2.0, as declared in [Cargo.toml](Cargo.toml).
