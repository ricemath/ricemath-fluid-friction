# ricemath-fluid-friction

The Darcy friction factor of single-phase flow in a round pipe, in Rust for `f32` and `f64`: laminar flow,
the Colebrook equation solved exactly (Lambert W), Clamond's solution, the smooth-pipe and rough-pipe limit
laws, 28 explicit correlations, a dispatcher and the Darcy-Weisbach pressure drop. `no_std`, no allocation,
no unsafe code, results bit-identical on every platform (all transcendental math through `libm`).

## Status: release 0.1 ready for the owner

All release 0.1 rows are complete. Nothing is on crates.io yet; the crate keeps
`publish = false`. The owner performs the first publish using [the release checklist](docs/RELEASE.md).

Every function is checked against its formula at 60 digits (mpmath), against the function of the same name
in the Python library fluids (Caleb Bell, MIT), and by properties (a band around the exact Colebrook value,
the fall with the Reynolds number, the rejection of bad inputs).

## Functions

Route O errors are the largest measured `max_o_err` values in
[the validation report](docs/validation-report.json), in units of the type’s machine epsilon:
`abs(result - oracle) / (epsilon * abs(oracle))`. They describe the fixture inputs,
not a bound over the full domain. Range notes below reproduce each spec’s `range_note`;
some source notes do not state a range. Inputs outside a stated range are not rejected solely
for being outside that range.

| Function | fluids function | Stated range / spec note | Route O f64 (eps) | Route O f32 (eps) |
|---|---|---|---:|---:|
| `laminar` | `friction_laminar` | For round pipes, this is valid for :math:`Re &lt; 2040`. | 0.000e+00 | 4.961e-01 |
| `colebrook` | `Colebrook` | The solution is as follows: | 1.356e+01 | 7.919e+00 |
| `clamond` | `Clamond` | This is a highly optimized function, 4 times faster than the solution using the LambertW function, and faster than many other approximations which are much less accurate. | 8.735e+00 | 9.949e+00 |
| `blasius` | `Blasius` | Developed for 3000 &lt; Re &lt; 200000. | 7.855e-01 | 4.846e-01 |
| `prandtl_von_karman_nikuradse` | `Prandtl_von_Karman_Nikuradse` | This equation is often stated as follows; the correct constant is not 0.8, but 2log10(2.51) or approximately 0.7993474: | 2.695e+00 | 2.716e+00 |
| `von_karman` | `von_Karman` | This case does not actually occur; Reynolds number is always finite. It is normally applied as a 'limiting' value when a pipe's roughness is so high it has a friction factor curve effectively independent of Reynolds number. | 7.707e-01 | 1.048e+00 |
| `moody` | `Moody` | Range is 4E3 &lt;= Re &lt;= 1E8; 0 &lt;= eD &lt; 0.01. | 1.139e+00 | 8.168e-01 |
| `alshul_1952` | `Alshul_1952` | No range of validity specified for this equation. | 9.893e-01 | 9.715e-01 |
| `wood_1966` | `Wood_1966` | Range is 4E3 &lt;= Re &lt;= 5E7; 1E-5 &lt;= eD &lt;= 4E-2. | 2.161e+00 | 1.646e+00 |
| `churchill_1973` | `Churchill_1973` | No range of validity specified for this equation. | 1.649e+00 | 1.808e+00 |
| `eck_1973` | `Eck_1973` | No range of validity specified for this equation. | 1.651e+00 | 1.293e+00 |
| `jain_1976` | `Jain_1976` | Range is 5E3 &lt;= Re &lt;= 1E7; 4E-5 &lt;= eD &lt;= 5E-2. | 1.912e+00 | 1.648e+00 |
| `swamee_jain_1976` | `Swamee_Jain_1976` | Range is 5E3 &lt;= Re &lt;= 1E8; 1E-6 &lt;= eD &lt;= 5E-2. | 1.499e+00 | 1.557e+00 |
| `churchill_1977` | `Churchill_1977` | No range of validity specified for this equation. | 3.488e+00 | 2.946e+00 |
| `chen_1979` | `Chen_1979` | Range is 4E3 &lt;= Re &lt;= 4E8; 1E-7 &lt;= eD &lt;= 5E-2. | 1.540e+00 | 1.276e+00 |
| `round_1980` | `Round_1980` | Range is 4E3 &lt;= Re &lt;= 4E8; 0 &lt;= eD &lt;= 5E-2. | 1.668e+00 | 2.121e+00 |
| `shacham_1980` | `Shacham_1980` | Range is 4E3 &lt;= Re &lt;= 4E8 | 1.649e+00 | 1.208e+00 |
| `barr_1981` | `Barr_1981` | No range of validity specified for this equation. | 1.609e+00 | 1.301e+00 |
| `zigrang_sylvester_1` | `Zigrang_Sylvester_1` | Range is 4E3 &lt;= Re &lt;= 1E8; 4E-5 &lt;= eD &lt;= 5E-2. | 1.537e+00 | 1.364e+00 |
| `zigrang_sylvester_2` | `Zigrang_Sylvester_2` | Range is 4E3 &lt;= Re &lt;= 1E8; 4E-5 &lt;= eD &lt;= 5E-2 | 1.577e+00 | 1.214e+00 |
| `haaland` | `Haaland` | Range is 4E3 &lt;= Re &lt;= 1E8; 1E-6 &lt;= eD &lt;= 5E-2 | 2.468e+00 | 1.999e+00 |
| `serghides_1` | `Serghides_1` | No range of validity specified for this equation. | 2.306e+00 | 1.441e+00 |
| `serghides_2` | `Serghides_2` | No range of validity specified for this equation. | 2.430e+00 | 1.755e+00 |
| `tsal_1989` | `Tsal_1989` | Range is 4E3 &lt;= Re &lt;= 1E8; 0 &lt;= eD &lt;= 5E-2 | 9.893e-01 | 9.715e-01 |
| `manadilli_1997` | `Manadilli_1997` | Range is 5.245E3 &lt;= Re &lt;= 1E8; 0 &lt;= eD &lt;= 5E-2 | 4.698e+00 | 4.896e+00 |
| `romeo_2002` | `Romeo_2002` | Range is 3E3 &lt;= Re &lt;= 1.5E8; 0 &lt;= eD &lt;= 5E-2 | 1.650e+00 | 1.339e+00 |
| `sonnad_goudar_2006` | `Sonnad_Goudar_2006` | Range is 4E3 &lt;= Re &lt;= 1E8; 1E-6 &lt;= eD &lt;= 5E-2 | 2.899e+00 | 2.957e+00 |
| `rao_kumar_2007` | `Rao_Kumar_2007` | No range of validity specified for this equation. This equation is fit to original experimental friction factor data. Accordingly, this equation should not be used unless appropriate consideration is given. | 1.649e+00 | 1.231e+00 |
| `buzzelli_2008` | `Buzzelli_2008` | No range of validity specified for this equation. | 2.621e+00 | 2.477e+00 |
| `avci_karagoz_2009` | `Avci_Karagoz_2009` | No range of validity specified for this equation. | 4.244e+00 | 3.398e+00 |
| `papaevangelo_2010` | `Papaevangelo_2010` | Range is 1E4 &lt;= Re &lt;= 1E7; 1E-5 &lt;= eD &lt;= 1E-3 | 1.308e+00 | 1.502e+00 |
| `brkic_2011_1` | `Brkic_2011_1` | No range of validity specified for this equation. | 2.088e+00 | 1.832e+00 |
| `brkic_2011_2` | `Brkic_2011_2` | No range of validity specified for this equation. | 1.557e+00 | 1.281e+00 |
| `fang_2011` | `Fang_2011` | Range is 3E3 &lt;= Re &lt;= 1E8; 0 &lt;= eD &lt;= 5E-2 | 5.735e+00 | 3.946e+00 |
| `friction_factor` | `friction_factor` | A table of the supposed limits of each correlation is as follows. Note that the spaces in the method names are replaced by underscores in the actual function names and when provided as the `Method` argument. The default method is likely to be sufficient. | 2.435e+00 | 2.684e+00 |
| `friction_factor_with` | `friction_factor` | A table of the supposed limits of each correlation is as follows. Note that the spaces in the method names are replaced by underscores in the actual function names and when provided as the `Method` argument. The default method is likely to be sufficient. | Not reported | Not reported |
| `darcy_weisbach` | `one_phase_dP` | Examples -------- &gt;&gt;&gt; one_phase_dP(10.0, 1000, 1E-5, .1, L=1) 63.43447321097365 | Not reported | Not reported |
| `one_phase_dp` | `one_phase_dP` | Examples -------- &gt;&gt;&gt; one_phase_dP(10.0, 1000, 1E-5, .1, L=1) 63.43447321097365 | 2.890e+00 | 5.360e+00 |

`friction_factor_with` is measured per selected method under the method function names
in the report; no combined maximum is reported. `darcy_weisbach` has no separate report
entry; `one_phase_dp` reports the complete pressure calculation.

## C library

`capi/` provides static and shared C libraries for every public value function.
It uses `unsafe` only at the C boundary while the Rust core crate forbids unsafe code.
The C library is not published; see [docs/c-api.md](docs/c-api.md) to build, link and call it.

A pure Go port of every function is in `go/` (package `fluidfriction`, standard library only, `float32` and `float64`); see [docs/go.md](docs/go.md).

## JavaScript and WebAssembly

`wasm/` provides a WebAssembly module with a JavaScript wrapper for Node and browsers.
The JavaScript wrapper is not published; see [docs/wasm.md](docs/wasm.md) to build the module and call it.

## Licence

MIT OR Apache-2.0. See `NOTICE` for the third-party material used to design and check it.

Development cycle 2 (dev-002) starts from the dev-001 close-out (ea94759caa57).
