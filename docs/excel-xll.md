# Excel XLL add-in (native, 64-bit)

> **Scope.** PLAN.md (scope of release 0.1) lists other languages and the Python package as later work, outside the 0.1 core crate. This binding is an extra layer over the core contract and is not part of the 0.1 scope statement; PLAN.md is unchanged. Inputs are dimensionless (`re`, `ed = roughness / diameter`). For `f32` each item rounds separately: expect a relative error of a few `f32::EPSILON`, and large `re` or `ed` can overflow or underflow, which the core reports as an error.

`excel-xll/` holds a native Excel add-in, an XLL, in C over the C library of `capi/`.
The XLL has no formula of its own: every function calls the C library and returns the double that it gives.

## Which route

| | Office.js add-in (`docs/excel.md`) | XLL (this document) |
|---|---|---|
| Excel | on the web, Mac and Windows | Windows desktop only |
| Install | none; load the manifest | copy a file and add it |
| Web server | needed to host the add-in | none |
| Large sheets | slower | faster |

Both use the same names `FLUIDFRICTION.<ID>`.
Load only one of them at a time.

## Functions

A cell holds `=FLUIDFRICTION.COLEBROOK(A2,B2)`.
There are 88 registered functions, including measured forms and metadata.
Numeric results use double precision.
Every argument is a number.
The general rule for `re` and `ed` is: finite, `re` positive, `ed` nonnegative.
A correlation with a stated range also checks that range; the hover text of the argument gives it.
`ed` is the relative roughness e/D (-).

`FRICTION_FACTOR_WITH` takes the method as a number, because the type text `B` of the XLL registration takes numbers.
Use a number from 0 to 33 from the method table below.
A number below 0 or from 34 up gives `#VALUE!`; a fraction is cut to its whole part.

| Excel name | Arguments (unit, range) | Procedure | C function |
|---|---|---|---|
| `FRICTION_FACTOR` | `re` (-), `ed` (-); laminar below Re = 2040, else Clamond | `ff_friction_factor` | `rm_friction_friction_factor` |
| `FRICTION_FACTOR_WITH` | `method` (number 0 to 33), `re`, `ed` | `ff_friction_factor_with` | `rm_friction_friction_factor_with` |
| `DARCY_WEISBACH` | `fd` (-), `l` (m), `d` (m), `rho` (kg/m³), `v` (m/s); result in Pa | `ff_darcy_weisbach` | `rm_friction_darcy_weisbach` |
| `ONE_PHASE_DP` | `m` (kg/s), `rho` (kg/m³), `mu` (Pa s), `d` (m), `roughness` (m), `l` (m); result in Pa | `ff_one_phase_dp` | `rm_friction_one_phase_dp` |
| `LAMINAR` | `re` (-) | `ff_laminar` | `rm_friction_laminar` |
| `COLEBROOK` | `re` (-), `ed` (-, below 3.7) | `ff_colebrook` | `rm_friction_colebrook` |
| `CLAMOND` | `re`, `ed` | `ff_clamond` | `rm_friction_clamond` |
| `BLASIUS` | `re` | `ff_blasius` | `rm_friction_blasius` |
| `PRANDTL_VON_KARMAN_NIKURADSE` | `re` | `ff_prandtl_von_karman_nikuradse` | `rm_friction_prandtl_von_karman_nikuradse` |
| `VON_KARMAN` | `ed` only | `ff_von_karman` | `rm_friction_von_karman` |
| `MOODY` | `re` 4000 to 1e8, `ed` 0 to below 0.01 | `ff_moody` | `rm_friction_moody` |
| `ALSHUL_1952` | `re`, `ed` | `ff_alshul_1952` | `rm_friction_alshul_1952` |
| `WOOD_1966` | `re` 4000 to 5e7, `ed` 1e-5 to 0.04 | `ff_wood_1966` | `rm_friction_wood_1966` |
| `CHURCHILL_1973` | `re`, `ed` | `ff_churchill_1973` | `rm_friction_churchill_1973` |
| `ECK_1973` | `re`, `ed` | `ff_eck_1973` | `rm_friction_eck_1973` |
| `JAIN_1976` | `re` 5e3 to 1e7, `ed` 4e-5 to 5e-2 | `ff_jain_1976` | `rm_friction_jain_1976` |
| `SWAMEE_JAIN_1976` | `re` 5e3 to 1e8, `ed` 1e-6 to 5e-2 | `ff_swamee_jain_1976` | `rm_friction_swamee_jain_1976` |
| `CHURCHILL_1977` | `re`, `ed` | `ff_churchill_1977` | `rm_friction_churchill_1977` |
| `CHEN_1979` | `re` 4e3 to 4e8, `ed` 1e-7 to 5e-2 | `ff_chen_1979` | `rm_friction_chen_1979` |
| `ROUND_1980` | `re` 4e3 to 4e8, `ed` 0 to 5e-2 | `ff_round_1980` | `rm_friction_round_1980` |
| `SHACHAM_1980` | `re` 4e3 to 4e8, `ed` | `ff_shacham_1980` | `rm_friction_shacham_1980` |
| `BARR_1981` | `re`, `ed` | `ff_barr_1981` | `rm_friction_barr_1981` |
| `ZIGRANG_SYLVESTER_1` | `re` 4e3 to 1e8, `ed` 4e-5 to 5e-2 | `ff_zigrang_sylvester_1` | `rm_friction_zigrang_sylvester_1` |
| `ZIGRANG_SYLVESTER_2` | `re` 4e3 to 1e8, `ed` 4e-5 to 5e-2 | `ff_zigrang_sylvester_2` | `rm_friction_zigrang_sylvester_2` |
| `HAALAND` | `re` 4e3 to 1e8, `ed` 1e-6 to 5e-2 | `ff_haaland` | `rm_friction_haaland` |
| `SERGHIDES_1` | `re`, `ed` | `ff_serghides_1` | `rm_friction_serghides_1` |
| `SERGHIDES_2` | `re`, `ed` | `ff_serghides_2` | `rm_friction_serghides_2` |
| `TSAL_1989` | `re` 4e3 to 1e8, `ed` 0 to 5e-2 | `ff_tsal_1989` | `rm_friction_tsal_1989` |
| `MANADILLI_1997` | `re` 5.245e3 to 1e8, `ed` 0 to 5e-2 | `ff_manadilli_1997` | `rm_friction_manadilli_1997` |
| `ROMEO_2002` | `re` 3e3 to 1.5e8, `ed` 0 to 5e-2 | `ff_romeo_2002` | `rm_friction_romeo_2002` |
| `SONNAD_GOUDAR_2006` | `re` 4e3 to 1e8, `ed` 1e-6 to 5e-2 | `ff_sonnad_goudar_2006` | `rm_friction_sonnad_goudar_2006` |
| `RAO_KUMAR_2007` | `re`, `ed` | `ff_rao_kumar_2007` | `rm_friction_rao_kumar_2007` |
| `BUZZELLI_2008` | `re`, `ed` | `ff_buzzelli_2008` | `rm_friction_buzzelli_2008` |
| `AVCI_KARAGOZ_2009` | `re`, `ed` | `ff_avci_karagoz_2009` | `rm_friction_avci_karagoz_2009` |
| `PAPAEVANGELO_2010` | `re` 1e4 to 1e7, `ed` 1e-5 to 1e-3 | `ff_papaevangelo_2010` | `rm_friction_papaevangelo_2010` |
| `BRKIC_2011_1` | `re`, `ed` | `ff_brkic_2011_1` | `rm_friction_brkic_2011_1` |
| `BRKIC_2011_2` | `re`, `ed` | `ff_brkic_2011_2` | `rm_friction_brkic_2011_2` |
| `FANG_2011` | `re` 3e3 to 1e8, `ed` 0 to 5e-2 | `ff_fang_2011` | `rm_friction_fang_2011` |
| `RECTANGULAR_LAMINAR_PRODUCT` | `aspect_ratio` (-), 0 to 1; result f·Re (-) | `ff_rectangular_laminar_product` | `rm_friction_rectangular_laminar_product` |
| `ANNULAR_LAMINAR_PRODUCT` | `radius_ratio` (-), 0 up to below 1; result f·Re (-) | `ff_annular_laminar_product` | `rm_friction_annular_laminar_product` |
| `RECTANGULAR_HYDRAULIC_DIAMETER` | `width` (m), `height` (m), both above 0; result in m | `ff_rectangular_hydraulic_diameter` | `rm_friction_rectangular_hydraulic_diameter` |
| `ANNULAR_HYDRAULIC_DIAMETER` | `inner_radius` (m), `outer_radius` (m), inner below outer; result in m | `ff_annular_hydraulic_diameter` | `rm_friction_annular_hydraulic_diameter` |
| `LAMINAR_TRANSITION_PIPE` | no argument; result 2040 (-) | `ff_laminar_transition_pipe` | `rm_friction_laminar_transition_pipe` |

A row that names only `re` and `ed` has no stated range: any finite `re` above zero and any finite `ed` of zero or more is accepted.

The method numbers of `FRICTION_FACTOR_WITH` are the order of the rows from `LAMINAR` to `FANG_2011` in the table above:

| Number | Method | Number | Method | Number | Method |
|---|---|---|---|---|---|
| 0 | `LAMINAR` | 12 | `SWAMEE_JAIN_1976` | 24 | `MANADILLI_1997` |
| 1 | `COLEBROOK` | 13 | `CHURCHILL_1977` | 25 | `ROMEO_2002` |
| 2 | `CLAMOND` | 14 | `CHEN_1979` | 26 | `SONNAD_GOUDAR_2006` |
| 3 | `BLASIUS` | 15 | `ROUND_1980` | 27 | `RAO_KUMAR_2007` |
| 4 | `PRANDTL_VON_KARMAN_NIKURADSE` | 16 | `SHACHAM_1980` | 28 | `BUZZELLI_2008` |
| 5 | `VON_KARMAN` | 17 | `BARR_1981` | 29 | `AVCI_KARAGOZ_2009` |
| 6 | `MOODY` | 18 | `ZIGRANG_SYLVESTER_1` | 30 | `PAPAEVANGELO_2010` |
| 7 | `ALSHUL_1952` | 19 | `ZIGRANG_SYLVESTER_2` | 31 | `BRKIC_2011_1` |
| 8 | `WOOD_1966` | 20 | `HAALAND` | 32 | `BRKIC_2011_2` |
| 9 | `CHURCHILL_1973` | 21 | `SERGHIDES_1` | 33 | `FANG_2011` |
| 10 | `ECK_1973` | 22 | `SERGHIDES_2` | | |
| 11 | `JAIN_1976` | 23 | `TSAL_1989` | | |

## Errors

A function that fails shows an Excel error value, as in `docs/excel.md`.

| Excel shows | When |
|---|---|
| `#NUM!` | an input is not valid or outside its range, or the result has no value |
| `#VALUE!` | the `method` number of `FRICTION_FACTOR_WITH` is below 0 or from 34 up |

## Measured inputs with a standard deviation

Existing formulas do not change: every function above keeps its name, arguments and result.
A measured input is a second, optional step.
The same name cannot take it, because a cell holds one number.
For each function that has a measured form, a function with `_U` at the end of its name exists.
It takes the inputs in the same order, then one standard deviation for each input in the same order.
The result is one row of three cells: value, std_dev and note.

| Plain formula | Measured formula |
|---|---|
| `=FLUIDFRICTION.COLEBROOK(A2,B2)` | `=FLUIDFRICTION.COLEBROOK_U(A2,B2,C2,D2)` |

Here `C2` is the standard deviation of `A2` and `D2` is the standard deviation of `B2`.
The formula fills three cells: the value, which has the same bits as the plain result, the standard deviation of the result, and a note.
The standard deviation has the unit of the result.
An empty standard deviation cell counts as 0, which is an exact input.
When all standard deviations are 0, std_dev of the result is 0.
The inputs are independent.

The note cell is empty, or it holds the text `near_limit` and the name of the input that is within two standard deviations of its range.
The result is complete in that case.
An output that is unavailable has `#N/A` in the first two cells and the reason in the note cell.
A refused call (a standard deviation that is negative, infinite or not a number, or an input that the plain call refuses) shows `#NUM!` or `#VALUE!` in the first two cells, as for a plain call, and the reason in the note cell; the reason names `std_dev` for a bad standard deviation.

`LAMINAR_TRANSITION_PIPE` has no input, so it has no `_U` function.

| Excel name | Procedure |
|---|---|
| `FRICTION_FACTOR_U` | `ff_friction_factor_u` |
| `FRICTION_FACTOR_WITH_U` | `ff_friction_factor_with_u` |
| `DARCY_WEISBACH_U` | `ff_darcy_weisbach_u` |
| `ONE_PHASE_DP_U` | `ff_one_phase_dp_u` |
| `LAMINAR_U` | `ff_laminar_u` |
| `COLEBROOK_U` | `ff_colebrook_u` |
| `CLAMOND_U` | `ff_clamond_u` |
| `BLASIUS_U` | `ff_blasius_u` |
| `PRANDTL_VON_KARMAN_NIKURADSE_U` | `ff_prandtl_von_karman_nikuradse_u` |
| `VON_KARMAN_U` | `ff_von_karman_u` |
| `MOODY_U` | `ff_moody_u` |
| `ALSHUL_1952_U` | `ff_alshul_1952_u` |
| `WOOD_1966_U` | `ff_wood_1966_u` |
| `CHURCHILL_1973_U` | `ff_churchill_1973_u` |
| `ECK_1973_U` | `ff_eck_1973_u` |
| `JAIN_1976_U` | `ff_jain_1976_u` |
| `SWAMEE_JAIN_1976_U` | `ff_swamee_jain_1976_u` |
| `CHURCHILL_1977_U` | `ff_churchill_1977_u` |
| `CHEN_1979_U` | `ff_chen_1979_u` |
| `ROUND_1980_U` | `ff_round_1980_u` |
| `SHACHAM_1980_U` | `ff_shacham_1980_u` |
| `BARR_1981_U` | `ff_barr_1981_u` |
| `ZIGRANG_SYLVESTER_1_U` | `ff_zigrang_sylvester_1_u` |
| `ZIGRANG_SYLVESTER_2_U` | `ff_zigrang_sylvester_2_u` |
| `HAALAND_U` | `ff_haaland_u` |
| `SERGHIDES_1_U` | `ff_serghides_1_u` |
| `SERGHIDES_2_U` | `ff_serghides_2_u` |
| `TSAL_1989_U` | `ff_tsal_1989_u` |
| `MANADILLI_1997_U` | `ff_manadilli_1997_u` |
| `ROMEO_2002_U` | `ff_romeo_2002_u` |
| `SONNAD_GOUDAR_2006_U` | `ff_sonnad_goudar_2006_u` |
| `RAO_KUMAR_2007_U` | `ff_rao_kumar_2007_u` |
| `BUZZELLI_2008_U` | `ff_buzzelli_2008_u` |
| `AVCI_KARAGOZ_2009_U` | `ff_avci_karagoz_2009_u` |
| `PAPAEVANGELO_2010_U` | `ff_papaevangelo_2010_u` |
| `BRKIC_2011_1_U` | `ff_brkic_2011_1_u` |
| `BRKIC_2011_2_U` | `ff_brkic_2011_2_u` |
| `FANG_2011_U` | `ff_fang_2011_u` |
| `RECTANGULAR_HYDRAULIC_DIAMETER_U` | `ff_rectangular_hydraulic_diameter_u` |
| `ANNULAR_HYDRAULIC_DIAMETER_U` | `ff_annular_hydraulic_diameter_u` |
| `RECTANGULAR_LAMINAR_PRODUCT_U` | `ff_rectangular_laminar_product_u` |
| `ANNULAR_LAMINAR_PRODUCT_U` | `ff_annular_laminar_product_u` |

The harness compares value and std_dev of these functions with `tests/data/uncertain_reference.tsv`.

## Build

Build the XLL on a host with mingw-w64, the Rust windows-gnu target and wine:

1. The capi static library for the Rust target `x86_64-pc-windows-gnu`:
   `cargo build --offline --locked --release --target x86_64-pc-windows-gnu -p ricemath-fluid-friction-capi`.
2. The native libraries that the static library needs are read with `cargo rustc ... -- --print native-static-libs`.
3. `x86_64-w64-mingw32-gcc -shared excel-xll/src/xll.c`, the static library and the native libraries, with strict warning flags and `-Werror`.
4. The output is `target/xll/ricemath_fluid_friction.xll`.
   The harness `target/xll/harness.exe` is built the same way from `excel-xll/tests/harness.c`.

## Install

The XLL is for 64-bit Excel for Windows only. It is not code-signed.

Do these steps by hand on your computer.

1. Copy `ricemath_fluid_friction.xll` to a trusted folder.
2. The XLL is never code-signed, and the build has no signing step.
   Windows SmartScreen or Excel may warn about an unsigned add-in.
3. A file that was downloaded carries the Mark of the Web, and Excel blocks such an XLL.
   Unblock it: right-click the file, choose Properties, tick Unblock on the General tab, and choose OK.
4. In Excel, open File, Options, Add-ins.
   Choose Excel Add-ins at Manage, then Go, then Browse, select the XLL, and choose OK.
5. Do not load the Office.js add-in at the same time (see Which route).

## The declarations

`excel-xll/src/xll_abi.h` is own text, written from the public reference of the Excel C API.
It holds interface facts only: type codes, error codes, function numbers and the member list.
No Microsoft SDK file is in the tree, and none is fetched.
Only the members that the XLL uses are declared.
The size checks (`_Static_assert` on the size of `XLOPER12` and the offset of `xltype`) pin the 64-bit layout.

## Example

The harness prints these lines for `Re = 1e5` and `e/D = 1e-4`, with 12 significant digits (`A3` is `0.5` and `B3`, the standard deviation of `A3`, is `0.01`):

<!-- expected output of the XLL harness example -->

```text
Re = 100000, e/D = 0.0001
=FLUIDFRICTION.FRICTION_FACTOR(A2,B2) -> 0.0185138660775
=FLUIDFRICTION.COLEBROOK(A2,B2) -> 0.0185138660775
=FLUIDFRICTION.HAALAND(A2,B2) -> 0.0182650530148
=FLUIDFRICTION.COLEBROOK(-1,0) -> #NUM!
=FLUIDFRICTION.RECTANGULAR_LAMINAR_PRODUCT(A3) -> 62.1922245864
=FLUIDFRICTION.RECTANGULAR_LAMINAR_PRODUCT_U(A3,B3) -> 62.1922245864, 0.273306339035
```

## Technical notes

### Lint and tests

The gate runs these XLL steps:

- the cross build with `-Wall -Wextra -Wpedantic -Werror` and more warning flags;
- clang-tidy with `excel-xll/.clang-tidy`;
- cppcheck with `--platform=win64`;
- the wine harness `excel-xll/tests/harness.c`.

The harness plays the Excel host.
It checks the registration, the equal-bits replay of the fixture results, the replay of the route O fixtures, and this document.
The document check compares the example below with what the exported UDFs give, and checks that the document names every Excel id and every procedure name.
It prints the first differing line on a failure.
The wine prefix is `target/xll/wine`, with the DLL overrides `mscoree,mshtml=`.

An exception is written as `// NOLINT(<check>): <reason>` for clang-tidy, and as `// cppcheck-suppress <id> ; <reason>` for cppcheck.

## Method metadata

`METHOD_COUNT()` returns the number of methods. `METHOD_NAME(method)` returns the
name at a zero-based integer index. An invalid index gives `#VALUE!`.
`VERSION()` returns the C library version as worksheet text. Use the namespace
`FLUIDFRICTION` for each call.

| Excel id | Exported procedure | Result |
|---|---|---|
| `METHOD_NAME` | `ff_method_name` | Text for a zero-based method index |
| `METHOD_COUNT` | `ff_method_count` | Number of friction methods |
| `VERSION` | `ff_version` | C library version text |
