# COBOL

**Languages:** [Rust](https://github.com/ricemath/ricemath-fluid-friction/blob/main/README.md) | [Go](https://github.com/ricemath/ricemath-fluid-friction/blob/main/go/README.md) | [Python](https://github.com/ricemath/ricemath-fluid-friction/blob/main/python/README.md) | [JavaScript and TypeScript](https://github.com/ricemath/ricemath-fluid-friction/blob/main/wasm/js/README.md) | [C](https://github.com/ricemath/ricemath-fluid-friction/blob/main/docs/c-api.md) | [R](https://github.com/ricemath/ricemath-fluid-friction/blob/main/r/README.md) | [Perl](https://github.com/ricemath/ricemath-fluid-friction/blob/main/docs/perl.md) | [Java](https://github.com/ricemath/ricemath-fluid-friction/blob/main/java/README.md) | [Ada](https://github.com/ricemath/ricemath-fluid-friction/blob/main/docs/ada.md) | [Kotlin (under construction)](https://github.com/ricemath/ricemath-fluid-friction/blob/main/docs/pages/under-construction.md#kotlin) | [Fortran](https://github.com/ricemath/ricemath-fluid-friction/blob/main/fortran/README.md) | [MATLAB and Octave](https://github.com/ricemath/ricemath-fluid-friction/blob/main/docs/matlab.md) | [C# and .NET](https://github.com/ricemath/ricemath-fluid-friction/blob/main/csharp/README.md) | [Excel](https://github.com/ricemath/ricemath-fluid-friction/blob/main/docs/excel.md) | [PHP (under construction)](https://github.com/ricemath/ricemath-fluid-friction/blob/main/docs/pages/under-construction.md#php) | [Swift (under construction)](https://github.com/ricemath/ricemath-fluid-friction/blob/main/docs/pages/under-construction.md#swift) | [Visual Basic (under construction)](https://github.com/ricemath/ricemath-fluid-friction/blob/main/docs/pages/under-construction.md#vb) | [COBOL](https://github.com/ricemath/ricemath-fluid-friction/blob/main/cobol/README.md)

GnuCOBOL 3 or later calls the C library with `CALL STATIC`. Copy `RMFFCONS` and `RMFFARGS` into
working storage and link with `-lricemath_fluid_friction_capi`.

## Plain calls

```cobol
move 1.0E5 to w-re
move 1.0E-4 to w-ed
call static "rm_friction_colebrook" using by value w-re w-ed
     by reference w-out returning st
```

`st` is 0 when the call worked, and `w-out` holds the result. See `example/pipe_example.cob`.

## Uncertainty (the `-U` entries)

The copybook `RMFFU.cpy` has one entry for each function that has a `_propagate` call in the C
library. The entry name is the plain name with `-U` at the end, for example `colebrook-U`. Put the
name in `FN-NAME`, then `copy RMFFU` inside a paragraph (follow it with `continue.`, because the
`copy` statement takes the period).

Both calls side by side:

```cobol
*> plain
call static "rm_friction_colebrook" using by value w-re w-ed
     by reference w-out returning st
*> with uncertainty
move "colebrook-U" to fn-name
move 1.0E5 to u-x (1)   move 1.0E3 to u-s (1)
move 1.0E-4 to u-x (2)  move 1.0E-5 to u-s (2)
copy RMFFU
```

- Inputs: `U-X` (values) and `U-S` (standard deviations), in the argument order of the plain call.
  The arrays go by reference. Set `U-CORR-FLAG` to `Y` and fill `U-C` (N by N, row by row) for
  correlated inputs; with `N` the inputs are independent. A zero deviation marks an exact input.
- Outputs: `U-VALUE`, `U-STD`, `U-GRAD (1..N)` (partial derivatives), `U-NOTE`, and `ST`.
- Note fields: `U-NOTE-KIND` (0 none, 1 `near_limit`, 2 `unavailable`), `U-NOTE-INPUT` (position of the
  affected input, counted from 1) and `U-NOTE-TEXT` (from `rm_friction_note_text`). Check them after
  every call with `ST` = 0. For kind 2, `U-VALUE` and `U-STD` are NaN.
- Errors: a bad deviation (negative, infinite or NaN) gives a status with 7 in its low 8 bits and the
  detail text `std_dev`. A nominal error keeps the status of the plain call.

Plain calls do not change. `example/uncertain_example.cob` shows a near-limit note. Do not edit
`RMFFU.cpy`; `python3 tools/cobol/gen_u.py` writes it.
