# Ada fluid friction

See [the Ada guide](../docs/ada.md) for generic package instantiation and units.
`Generic_Dispatch.Name` returns a method name. `Errors.Error.Name` identifies an
invalid input; Ada error values do not use packed C status indexes.

`Generic_Pressure.Pipe_Pressure_Drop (Volume_Flow, Density, Viscosity, Diameter,
Roughness, Length, Gravity)` returns a `Pipe_Result`. SI units are m³/s, kg/m³,
Pa s, m, m, m, m/s². On success, `Value` holds velocity, Reynolds number, relative
roughness, Darcy factor, pressure drop, head loss, pressure gradient, pumping power
and `Regime` (`Laminar` or `Turbulent`). On failure, `Error` identifies the cause.
The function works with every instantiated real type. Pressure replay tests cover
both `Float` and `Long_Float`.
