# C library

See [the C API page](../docs/c-api.md) for building, linking, status codes and all existing functions.

## Number types

The plain functions take `double`. The `_f32` functions take `float` and write a
`float`. The `_ratio` functions take `rm_ratio { int64_t num; int64_t den; }`
for each real input. The `_i64` functions take `int64_t` for each real input;
an `int32_t` fits without loss. Method identifiers keep their existing type.
All functions keep the status return and output-pointer convention. An error
leaves the output unchanged, and a null output pointer returns status 3.

C can silently convert an `int64_t` to `double`, including integers above 2^53.
Use `_i64` to check that conversion. For example, 2^53 + 1 returns an input
error. Ratio inputs with denominator zero also return an input error. A ratio
that simplifies to an integer receives the same precision check. Other ratios
round once to double. The current index marks every ratio result as rounded,
so `_ratio` and `_i64` write a `double`; no current function returns an exact
`rm_ratio` result. An exact result that cannot fit in `rm_ratio` would be an error.

Each of these calls returns status 0 and writes 0.5:

```c
double value = 0.0;
float single = 0.0f;
rm_friction_laminar(128.0, &value);
rm_friction_laminar_f32(128.0f, &single);
rm_friction_laminar_ratio((rm_ratio){128, 1}, &value);
rm_friction_laminar_i64(INT64_C(128), &value);
```

A finite real value above the range of `float` cannot be passed as a finite
`_f32` input; supply a double to the plain function. Overflow and invalid inputs
follow the existing function's errors. The existing f32 functions keep their
original evaluation and rounding.

The batch functions `friction_factor_with_batch`, `friction_factor_batch` and
`darcy_weisbach_batch` have no C binding or caller work-buffer convention, so
none of these forms is exported. `batch_kernel` has no real parameter or C
binding. `pipe_pressure_drop` keeps its plain and f32 records: its ratio and
integer forms are absent because C has no ratio record layout. The generated
[coverage list](../docs/c-number-forms.tsv) records the index rows and omissions.
