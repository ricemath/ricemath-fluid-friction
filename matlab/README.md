# MATLAB and Octave

The package `ricemath.fluidfriction` calls the C library through its MEX gateway.
See [the language guide](../docs/matlab.md) for installation and calculations.

`ricemath.fluidfriction.method_count()` returns the number of friction methods.
`ricemath.fluidfriction.method_name(method)` returns the name of a zero-based
method identifier. The identifier must be a finite scalar integer in range.
Both calls accept a second output `err`, empty on success. Invalid identifiers
raise `ricemath:fluidfriction:invalid_input`.

The numeric array dispatcher exposes the constituent pipe calculations rather
than the compound C `pipe_pressure_drop` result record, as the guide explains.
