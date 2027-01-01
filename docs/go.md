# Go package

> **Scope.** PLAN.md (scope of release 0.1) lists other languages and the Python package as later work, outside the 0.1 core crate. This binding is an extra layer over the core contract and is not part of the 0.1 scope statement; PLAN.md is unchanged. Inputs are dimensionless (`re`, `ed = roughness / diameter`). For `f32` each item rounds separately: expect a relative error of a few `f32::EPSILON`, and large `re` or `ed` can overflow or underflow, which the core reports as an error.

`go/` is a pure Go port of every public function, with no cgo and no formula source other than
the one of the Rust crate.

## Status

| Part | Work | Status |
|---|---|---|
| 1 | Module, shared types, errors, laminar flow and gate steps | done |
| 2 | Math helpers, Lambert W, Colebrook and the limit laws | done |
| 3 | Fixture replay helper and first replays | done |
| 4 | Explicit correlations 1947 to 1980 | done |
| 5 | Explicit correlations 1980 to 2002 | done |
| 6 | Explicit correlations 2006 to 2011 | done |
| 7 | Dispatcher and pressure drop | done |
| 8 | Document, example and README line | done |
| 9 | cgo package | done |

## Use

The module path is `ricemath.com/fluid-friction` and the package name
is `fluidfriction`. It needs Go 1.24 or newer and uses the standard library only.

Install it from the module proxy:

```text
go get ricemath.com/fluid-friction@latest
```

More is in [go/README.md](../go/README.md) and [go/INSTALL.md](../go/INSTALL.md).

## API

Functions are generic over the type set `Float`: `float32` and `float64`, and types whose
underlying type is one of them. Each value function returns `(T, error)`.

`re` is the Reynolds number and `ed` is the relative roughness (roughness / diameter). Friction
functions return the dimensionless Darcy friction factor.

Pressure functions use SI units: `m` mass flow in kg/s, `rho` density in kg/m³, `mu` dynamic
viscosity in Pa s, `d` diameter, `l` length and `roughness` in m, `v` velocity in m/s. They
return the pressure drop in Pa. `fd` is a Darcy friction factor.

### Functions and methods

| Rust function | Go function | Inputs | Rust `Method` value | Go constant |
|---|---|---|---|---|
| `laminar` | `Laminar` | `re` | `Method::Laminar` | `MethodLaminar` |
| `colebrook` | `Colebrook` | `re, ed` | `Method::Colebrook` | `MethodColebrook` |
| `clamond` | `Clamond` | `re, ed` | `Method::Clamond` | `MethodClamond` |
| `blasius` | `Blasius` | `re` | `Method::Blasius` | `MethodBlasius` |
| `prandtl_von_karman_nikuradse` | `PrandtlVonKarmanNikuradse` | `re` | `Method::PrandtlVonKarmanNikuradse` | `MethodPrandtlVonKarmanNikuradse` |
| `von_karman` | `VonKarman` | `ed` | `Method::VonKarman` | `MethodVonKarman` |
| `moody` | `Moody` | `re, ed` | `Method::Moody` | `MethodMoody` |
| `alshul_1952` | `Alshul1952` | `re, ed` | `Method::Alshul1952` | `MethodAlshul1952` |
| `wood_1966` | `Wood1966` | `re, ed` | `Method::Wood1966` | `MethodWood1966` |
| `churchill_1973` | `Churchill1973` | `re, ed` | `Method::Churchill1973` | `MethodChurchill1973` |
| `eck_1973` | `Eck1973` | `re, ed` | `Method::Eck1973` | `MethodEck1973` |
| `jain_1976` | `Jain1976` | `re, ed` | `Method::Jain1976` | `MethodJain1976` |
| `swamee_jain_1976` | `SwameeJain1976` | `re, ed` | `Method::SwameeJain1976` | `MethodSwameeJain1976` |
| `churchill_1977` | `Churchill1977` | `re, ed` | `Method::Churchill1977` | `MethodChurchill1977` |
| `chen_1979` | `Chen1979` | `re, ed` | `Method::Chen1979` | `MethodChen1979` |
| `round_1980` | `Round1980` | `re, ed` | `Method::Round1980` | `MethodRound1980` |
| `shacham_1980` | `Shacham1980` | `re, ed` | `Method::Shacham1980` | `MethodShacham1980` |
| `barr_1981` | `Barr1981` | `re, ed` | `Method::Barr1981` | `MethodBarr1981` |
| `zigrang_sylvester_1` | `ZigrangSylvester1` | `re, ed` | `Method::ZigrangSylvester1` | `MethodZigrangSylvester1` |
| `zigrang_sylvester_2` | `ZigrangSylvester2` | `re, ed` | `Method::ZigrangSylvester2` | `MethodZigrangSylvester2` |
| `haaland` | `Haaland` | `re, ed` | `Method::Haaland` | `MethodHaaland` |
| `serghides_1` | `Serghides1` | `re, ed` | `Method::Serghides1` | `MethodSerghides1` |
| `serghides_2` | `Serghides2` | `re, ed` | `Method::Serghides2` | `MethodSerghides2` |
| `tsal_1989` | `Tsal1989` | `re, ed` | `Method::Tsal1989` | `MethodTsal1989` |
| `manadilli_1997` | `Manadilli1997` | `re, ed` | `Method::Manadilli1997` | `MethodManadilli1997` |
| `romeo_2002` | `Romeo2002` | `re, ed` | `Method::Romeo2002` | `MethodRomeo2002` |
| `sonnad_goudar_2006` | `SonnadGoudar2006` | `re, ed` | `Method::SonnadGoudar2006` | `MethodSonnadGoudar2006` |
| `rao_kumar_2007` | `RaoKumar2007` | `re, ed` | `Method::RaoKumar2007` | `MethodRaoKumar2007` |
| `buzzelli_2008` | `Buzzelli2008` | `re, ed` | `Method::Buzzelli2008` | `MethodBuzzelli2008` |
| `avci_karagoz_2009` | `AvciKaragoz2009` | `re, ed` | `Method::AvciKaragoz2009` | `MethodAvciKaragoz2009` |
| `papaevangelo_2010` | `Papaevangelo2010` | `re, ed` | `Method::Papaevangelo2010` | `MethodPapaevangelo2010` |
| `brkic_2011_1` | `Brkic2011One` | `re, ed` | `Method::Brkic2011One` | `MethodBrkic2011One` |
| `brkic_2011_2` | `Brkic2011Two` | `re, ed` | `Method::Brkic2011Two` | `MethodBrkic2011Two` |
| `fang_2011` | `Fang2011` | `re, ed` | `Method::Fang2011` | `MethodFang2011` |
| `friction_factor` | `FrictionFactor` | `re, ed` | | |
| `friction_factor_with` | `FrictionFactorWith` | `m, re, ed` (`m` is a `Method`) | | |
| `darcy_weisbach` | `DarcyWeisbach` | `fd, l, d, rho, v` | | |
| `one_phase_dp` | `OnePhaseDp` | `m, rho, mu, d, roughness, l` | | |
| `rectangular_laminar_product` | `RectangularLaminarProduct` | `aspectRatio` | | |
| `annular_laminar_product` | `AnnularLaminarProduct` | `radiusRatio` | | |
| `rectangular_hydraulic_diameter` | `RectangularHydraulicDiameter` | `width, height` | | |
| `annular_hydraulic_diameter` | `AnnularHydraulicDiameter` | `innerRadius, outerRadius` | | |

Laminar ducts that are not round. The product is the Darcy friction factor times the Reynolds
number; it has no unit. `aspectRatio` is height over width, from 0 to 1. `radiusRatio` is inner
over outer radius, from 0 up to but not including 1. The diameters use one length unit (metres
in SI) for both inputs and for the result. A bad input gives an `InvalidInputError` that names
it (`aspect_ratio`, `radius_ratio`, `width`, `height`, `inner_radius` or `outer_radius`).
An unrepresentable diameter gives `ErrNoValue`.

```go
d, _ := ff.AnnularHydraulicDiameter(1.0, 2.0)
p, _ := ff.AnnularLaminarProduct(0.0)
fmt.Println(d, p)
```

Printed: `2 64`.

`FrictionFactor` gives laminar flow below `re = 2040`, otherwise Clamond.
`FrictionFactorWith` gives laminar flow below `re = 2040`, otherwise the named method. A
`Method` value that is not known gives an `InvalidInputError` with the name `method`.

`Method::ALL` is the function `Methods()`, which returns a new slice. `Method::name` is the
method `Name()`; `String()` gives the same text. `LAMINAR_TRANSITION_PIPE` is
`LaminarTransitionPipe` and `VERSION` is `Version`.

### Error variants

| Rust | Go type | Go sentinel |
|---|---|---|
| `Error::InvalidInput { name, reason }` | `*InvalidInputError` (fields `Name`, `Reason`) | `ErrInvalidInput` |
| `Error::NoValue { reason }` | `*NoValueError` (field `Reason`) | `ErrNoValue` |

## Errors

There are two sentinels, `ErrInvalidInput` and `ErrNoValue`, and two error types,
`InvalidInputError` and `NoValueError`. Use `errors.Is` with a sentinel to find the kind of an
error. Use `errors.As` with a pointer to an error type to read its fields. The texts are those
of the Rust `Display`: `invalid input <name>: <reason>` and `no value: <reason>`.

## Results and bits

Go uses `math.Log`, `Log10`, `Log1p`, `Exp`, `Pow` and `Cbrt`. They give other last bits than
the libm routines of the Rust. So Go results equal the Rust results only within the fixture
tolerances `k * eps`, not in every bit. `sqrt` is correctly rounded in both.

For `float32`, Go computes each function in `float64` and rounds once.

FMA rule: products that feed a sum are written `T(x*y) + z`, so no architecture fuses them into
an FMA.

## Tests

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

## Example

Source: [go/example_test.go](../go/example_test.go). In your program, import the package as
`ff` and import `errors` and `fmt`. `go test` checks the output.

Three methods at the same inputs:

```go
re, ed := 1e5, 1e-4
for _, m := range []ff.Method{ff.MethodColebrook, ff.MethodClamond, ff.MethodHaaland} {
	fd, err := ff.FrictionFactorWith(m, re, ed)
	if err != nil {
		fmt.Println(err)
		return
	}
	fmt.Printf("%s %.10g\n", m.Name(), fd)
}
```

An input that is not valid:

```go
_, err := ff.Colebrook(-1.0, 1e-4)
fmt.Printf("%t\n", errors.Is(err, ff.ErrInvalidInput))
var invalid *ff.InvalidInputError
if errors.As(err, &invalid) {
	fmt.Printf("%s: %s\n", invalid.Name, invalid.Reason)
	fmt.Printf("%v\n", err)
}
```

The output of the two parts, in this order:

<!-- expected output of go/example_test.go -->
```text
colebrook 0.01851386608
clamond 0.01851386608
haaland 0.01826505301
true
re: must be finite and greater than 0
invalid input re: must be finite and greater than 0
```

## Uncertainty

The plain functions above do not change: their signatures and results are the same with or
without this section. The `U` and `Propagate` forms are separate functions. They take
`Measured` values (a value and a standard deviation) and return a `Result` with the plain
value and its standard deviation. Source: [go/uncertain_example_test.go](../go/uncertain_example_test.go).

The plain call:

```go
fd, err := ff.Colebrook(1e5, 1e-4)
if err != nil {
	fmt.Println(err)
	return
}
fmt.Printf("%.10g\n", fd)
```

The same call with uncertain inputs (1 % on `re` and 10 % on `ed`):

```go
re := ff.Measured{Value: 1e5, StdDev: 1e3}
ed := ff.Measured{Value: 1e-4, StdDev: 1e-5}
r, err := ff.ColebrookU(re, ed)
if err != nil {
	fmt.Println(err)
	return
}
fmt.Printf("%.10g %.4g\n", r.Value, r.StdDev)
```

Side by side, the output of the plain call and of the `U` call:

```text
0.01851386608
0.01851386608 6.138e-05
```

The value is the same bit for bit. `ColebrookPropagate` gives the gradient as well. The Go tests
replay `tests/data/uncertain_reference.tsv` (copied to `go/testdata/uncertain_reference.tsv`; a
test checks that both files are identical).

Each function below has a `U` form and a `Propagate` form in `ricemath.com/fluid-friction`. `tools/check_go_uncertain_coverage.py` runs in the gate and fails when a function with a C uncertainty form has no Go form. Every function that has a C form has a Go form: the list of exceptions is empty.

| Plain call | `U` form | `Propagate` form |
|---|---|---|
| `Alshul1952` | `Alshul1952U` | `Alshul1952Propagate` |
| `AnnularHydraulicDiameter` | `AnnularHydraulicDiameterU` | `AnnularHydraulicDiameterPropagate` |
| `AnnularLaminarProduct` | `AnnularLaminarProductU` | `AnnularLaminarProductPropagate` |
| `AvciKaragoz2009` | `AvciKaragoz2009U` | `AvciKaragoz2009Propagate` |
| `Barr1981` | `Barr1981U` | `Barr1981Propagate` |
| `Blasius` | `BlasiusU` | `BlasiusPropagate` |
| `Brkic2011One` | `Brkic2011OneU` | `Brkic2011OnePropagate` |
| `Brkic2011Two` | `Brkic2011TwoU` | `Brkic2011TwoPropagate` |
| `Buzzelli2008` | `Buzzelli2008U` | `Buzzelli2008Propagate` |
| `Chen1979` | `Chen1979U` | `Chen1979Propagate` |
| `Churchill1973` | `Churchill1973U` | `Churchill1973Propagate` |
| `Churchill1977` | `Churchill1977U` | `Churchill1977Propagate` |
| `Clamond` | `ClamondU` | `ClamondPropagate` |
| `Colebrook` | `ColebrookU` | `ColebrookPropagate` |
| `DarcyWeisbach` | `DarcyWeisbachU` | `DarcyWeisbachPropagate` |
| `Eck1973` | `Eck1973U` | `Eck1973Propagate` |
| `Fang2011` | `Fang2011U` | `Fang2011Propagate` |
| `FrictionFactor` | `FrictionFactorU` | `FrictionFactorPropagate` |
| `FrictionFactorWith` | `FrictionFactorWithU` | `FrictionFactorWithPropagate` |
| `Haaland` | `HaalandU` | `HaalandPropagate` |
| `Jain1976` | `Jain1976U` | `Jain1976Propagate` |
| `Laminar` | `LaminarU` | `LaminarPropagate` |
| `Manadilli1997` | `Manadilli1997U` | `Manadilli1997Propagate` |
| `Moody` | `MoodyU` | `MoodyPropagate` |
| `OnePhaseDp` | `OnePhaseDpU` | `OnePhaseDpPropagate` |
| `Papaevangelo2010` | `Papaevangelo2010U` | `Papaevangelo2010Propagate` |
| `PrandtlVonKarmanNikuradse` | `PrandtlVonKarmanNikuradseU` | `PrandtlVonKarmanNikuradsePropagate` |
| `RaoKumar2007` | `RaoKumar2007U` | `RaoKumar2007Propagate` |
| `RectangularHydraulicDiameter` | `RectangularHydraulicDiameterU` | `RectangularHydraulicDiameterPropagate` |
| `RectangularLaminarProduct` | `RectangularLaminarProductU` | `RectangularLaminarProductPropagate` |
| `Romeo2002` | `Romeo2002U` | `Romeo2002Propagate` |
| `Round1980` | `Round1980U` | `Round1980Propagate` |
| `Serghides1` | `Serghides1U` | `Serghides1Propagate` |
| `Serghides2` | `Serghides2U` | `Serghides2Propagate` |
| `Shacham1980` | `Shacham1980U` | `Shacham1980Propagate` |
| `SonnadGoudar2006` | `SonnadGoudar2006U` | `SonnadGoudar2006Propagate` |
| `SwameeJain1976` | `SwameeJain1976U` | `SwameeJain1976Propagate` |
| `Tsal1989` | `Tsal1989U` | `Tsal1989Propagate` |
| `VonKarman` | `VonKarmanU` | `VonKarmanPropagate` |
| `Wood1966` | `Wood1966U` | `Wood1966Propagate` |
| `ZigrangSylvester1` | `ZigrangSylvester1U` | `ZigrangSylvester1Propagate` |
| `ZigrangSylvester2` | `ZigrangSylvester2U` | `ZigrangSylvester2Propagate` |

## cgo package

Import `ricemath.com/fluid-friction/cgo` as `frictioncgo`. It needs cgo, a C compiler and the static library: first run `cargo build --release -p ricemath-fluid-friction-capi` from the repository root. All 38 functions have float64 signatures and float32 variants with suffix `F32`. Methods and errors use the pure Go types. With `CGO_ENABLED=0`, only package documentation builds. Choose pure Go by default for its simpler build, cross compilation and speed in this run. Choose cgo when Rust bits are required; scalar C calls and status conversion add overhead. These timings are one run, not a platform-wide guarantee.

cgo retains the Rust bits; pure Go agrees within fixture tolerances. `TestAgreement` covers four fixture files and logs counts per function and precision: 8,095/9,454 successful evaluations have equal bits (85.63%). Rows with oracle `-` give `ErrNoValue` in both packages and are excluded. One run of `go test -run '^$' -bench . -benchtime 1s ./cgo/` from `go/`, on Intel(R) Xeon(R) CPU @ 2.80GHz, at `re = 1e5`, `ed = 1e-4`:

| Benchmark | BenchmarkColebrookGo | BenchmarkColebrookCgo | BenchmarkClamondGo | BenchmarkClamondCgo |
|---|---:|---:|---:|---:|
| ns/op | 299.9 | 482.0 | 124.5 | 265.0 |

## Whole pipe

`PipePressureDrop(volumeFlow, density, viscosity, diameter, roughness, length, gravity)`
returns `PipeResult[T]` and an error, using SI inputs (m³/s, kg/m³, Pa s, m, m, m, m/s²).
The record contains `Velocity`, `Reynolds`, `RelativeRoughness`, `FrictionFactor`,
`PressureDrop`, `HeadLoss`, `PressureGradient`, `PumpingPower`, and `Laminar`.
All inputs must be finite and positive; roughness may be zero and must be less
than diameter. Derived results must be positive and finite. The function accepts
`float64` and `float32`.
