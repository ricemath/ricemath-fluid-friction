# Excel XLL

See [the XLL guide](../docs/excel-xll.md) for installation and worksheet calls.
`FLUIDFRICTION.METHOD_NAME(method)` returns a method name for a zero-based integer
index; an invalid index gives `#VALUE!`. `FLUIDFRICTION.METHOD_COUNT()` returns the
number of methods. `FLUIDFRICTION.VERSION()` returns the C library version text.

The C composite pipe result contains eight numbers and a regime, which a scalar
XLOPER12 result cannot hold. Use `ONE_PHASE_DP` for pressure. The XLL converts C
statuses to Excel errors, so worksheet cells do not receive packed status indexes.
