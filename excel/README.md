# Excel custom functions

See [the Excel guide](../docs/excel.md) for installation and worksheet calls.
`FLUIDFRICTION.METHOD_COUNT()` returns the number of friction methods.
`FLUIDFRICTION.METHOD_NAME(method)` returns a method name for a zero-based integer
index. An invalid index gives `#VALUE!`.

The C composite pipe result contains eight numbers and a regime, which a scalar
cell cannot hold. Use `ONE_PHASE_DP` for a pressure result. C status integers are
converted to Excel errors, with the input name in the message; there is no packed
status integer for a worksheet to decode.
