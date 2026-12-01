# Go package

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

The module path is `github.com/ricemath/ricemath-fluid-friction-rust/go` and the package name
is `fluidfriction`. It needs Go 1.24 or newer and uses the standard library only.

The module is not published. Use it from a clone of this repository, with a `replace` line in
your `go.mod`:

```text
require github.com/ricemath/ricemath-fluid-friction-rust/go v0.0.0

replace github.com/ricemath/ricemath-fluid-friction-rust/go => ../ricemath-fluid-friction-rust/go
```

Change the path after `=>` to the `go/` directory of your clone.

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

## cgo package
 The optional import path is `github.com/ricemath/ricemath-fluid-friction-rust/go/cgo`, with package name `frictioncgo`. It needs cgo, a C compiler and the static C library. Build that library first from the repository root:

```sh cargo build --release -p ricemath-fluid-friction-capi ```

Then run Go commands from `go/`. The package exposes all 38 value functions with `float64` signatures, plus the same names with suffix `F32` for `float32`. `FrictionFactorWith` accepts `fluidfriction.Method`. Errors use the pure Go package's sentinels and types. With `CGO_ENABLED=0`, only the package documentation is built; the value functions are unavailable.

The cgo package returns the bits of the Rust code, including its libm operations. Pure Go agrees within fixture tolerances and can have different last bits. `TestAgreement` replays all four fixture files, including `FrictionFactorWith(MethodClamond, ...)`: 8,095 of 9,454 successful function/precision/row evaluations had equal bits (85.63%). Rows whose oracle is `-` must give `ErrNoValue` in both packages and are excluded from that share. Each function and precision logs its own equal-bit count.

One benchmark run, using `go test -run '^$' -bench . -benchtime 1s ./cgo/` from `go/`, on Intel(R) Xeon(R) CPU @ 2.80GHz, at `re = 1e5`, `ed = 1e-4`:

| Benchmark | ns/op |
|---|---:|
| BenchmarkColebrookGo | 299.9 |
| BenchmarkColebrookCgo | 482.0 |
| BenchmarkClamondGo | 124.5 |
| BenchmarkClamondCgo | 265.0 |

Choose pure Go by default: it needs no C build, supports cross compilation directly and is faster in this run. Choose cgo when results must retain the Rust bits. The C call and status conversion add overhead to each scalar call; these measurements are one run, not a platform-wide guarantee.
