# X27: transmission_factor, friction_factor_methods, Colebrook tol, Clamond fast

Status of the head: nothing was built. Each function named in the task is either already present
in `src/` or left out by a recorded decision in `PLAN.md`. No code, test, spec or fixture was changed.

## Search of src/ (evidence)

- `grep -rn "transmission" src/` and `grep -rn "friction_factor_methods" src/`: no hit.
- `src/colebrook.rs:63` has `pub fn colebrook<T: Float>(re: T, ed: T)`: one closed form, no `tol` argument.
- `src/limits.rs:46` has `pub fn clamond<T: Float>(re: T, ed: T)`: no `fast` argument.
- `src/dispatch.rs:213` and `:246` have `friction_factor` and `friction_factor_with`: no range filter.

## Function by function

| Function (from the task) | Status | Reason and evidence |
|---|---|---|
| `transmission_factor` | Left out | `PLAN.md:31` lists it among the items not in 0.1, "a one-line conversion". `docs/sverif/dod.md:53` (D1.41) classifies it as excluded for that reason. |
| `roughness_Farshad` | Left out | `PLAN.md:31`: material data, not in 0.1. Also `PLAN.md:36` (later: material roughness tables, needs an owner check of data source terms). `docs/sverif/dod.md:53` (D1.41). |
| `friction_factor_methods` (range filter) | Left out | `PLAN.md:31-32` names the range filter as excluded from 0.1. `docs/sverif/dod.md:54` (D1.42). `docs/sverif/expansion.md:60` (S2) notes it is optional metadata and that its range table provenance is still to verify. |
| Colebrook `tol` (numerical and mpmath options) | Left out | `PLAN.md:32-33` excludes the numerical and mpmath options of `Colebrook`. `docs/sverif/dod.md:54` (D1.42). The crate's `colebrook` is the exact closed form (`PLAN.md:48`, F5), so no tolerance option is needed. |
| Clamond `fast` option | Left out | `PLAN.md:33` excludes the `fast` option of `Clamond`. `docs/sverif/dod.md:54` (D1.42). |

Because every function is either excluded by `PLAN.md` or absent by decision, no function was built, so
no "two published methods" pair was needed and no new reference values were added.

## Public surface for later tasks

No new public function was added. Later tasks in other languages should not expose
`transmission_factor`, `friction_factor_methods`, the Colebrook `tol` option or the Clamond `fast`
option, unless the owner first reverses the exclusions in `PLAN.md` (a new row in `PLAN.md` would
be needed for that; the owner decides).

## Left out pending owner decision

- `docs/sverif/expansion.md:104` and `:107` ask to verify the pinned equation of `transmission_factor`
  and the range table of `friction_factor_methods`. Those checks are not done here: the functions are
  excluded, so the checks have no effect on this head.

## C and wasm/TypeScript part

Nothing from this row is built, so no C (`capi/`) or wasm/TypeScript export was added for it; the C and wasm parts have nothing to expose.

## Python part (ctypes and pyo3)

Nothing from this row is built, so no ctypes or pyo3 binding was added for it; the Python part has nothing to expose.

## Ada and Perl part

Nothing from this row is built, so no Ada or Perl binding was added for it; the Ada and Perl parts have nothing to expose.

## Go part

Nothing from this row is built, so no Go (`go/`) port was added for it; the Go part has nothing to expose.

## MATLAB/Octave and Excel parts (Office.js and XLL)

Nothing from this row is built, so no MATLAB/Octave (`matlab/`) or Excel (Office.js `excel/`, XLL `excel-xll/`) binding was added for it; those parts have nothing to expose.
