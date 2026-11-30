# WebAssembly module and JavaScript wrapper

`wasm/` is a thin layer over `capi/` with no formula of its own.
The module has no import and is not published.

## Module ABI

| Export | Arguments | Result |
|---|---|---|
| `rm_friction_wasm_direct` | method: u32, re: f64, ed: f64 | status: i32 |
| `rm_friction_wasm_direct_f32` | method: u32, re: f32, ed: f32 | status: i32 |
| `rm_friction_wasm_friction_factor` | re: f64, ed: f64 | status: i32 |
| `rm_friction_wasm_friction_factor_f32` | re: f32, ed: f32 | status: i32 |
| `rm_friction_wasm_friction_factor_with` | method: u32, re: f64, ed: f64 | status: i32 |
| `rm_friction_wasm_friction_factor_with_f32` | method: u32, re: f32, ed: f32 | status: i32 |
| `rm_friction_wasm_darcy_weisbach` | fd, l, d, rho, v: f64 | status: i32 |
| `rm_friction_wasm_darcy_weisbach_f32` | fd, l, d, rho, v: f32 | status: i32 |
| `rm_friction_wasm_one_phase_dp` | m, rho, mu, d, roughness, l: f64 | status: i32 |
| `rm_friction_wasm_one_phase_dp_f32` | m, rho, mu, d, roughness, l: f32 | status: i32 |
| `rm_friction_wasm_out_ptr` | none | f64 buffer address: u32 |
| `rm_friction_wasm_out_ptr_f32` | none | f32 buffer address: u32 |
| `rm_friction_wasm_method_count` | none | 34: u32 |
| `rm_friction_wasm_method_name` | method: u32 | nul-terminated text address: u32 |
| `rm_friction_wasm_status_name` | status: i32 | nul-terminated text address: u32 |
| `rm_friction_wasm_version` | none | nul-terminated text address: u32 |
| `rm_friction_wasm_laminar_transition_pipe` | none | 2040.0: f64 |

One instance is for one thread; serialize calls and buffer reads. There is one static `UnsafeCell<Buffers>` allocation with separate f64 and f32 outputs. Each value call supplies a local output to `capi/` and copies it to its precision's buffer only for status 0; errors leave both buffers unchanged. Read a result before another successful call of the same precision. Pointer exports return `ptr as usize as u32`, offsets in the module's exported linear memory. Rust panics trap: `catch_unwind` catches nothing there, and JavaScript receives a `WebAssembly.RuntimeError`.

Statuses pass through unchanged from `capi/`: 0 is success; 2 is no value; 6 is unknown method. Invalid input is `1 + 256 * (k + 1)` with the C function's parameter position: direct two-input functions use re 0 and ed 1; laminar, blasius, prandtl_von_karman_nikuradse and von_karman use their sole input at 0. Explicit dispatch uses method 0, re 1 and ed 2; pressure functions use signature order. Direct calls select the numbered C function without a laminar switch; automatic and explicit dispatch retain C dispatch behavior. Unsupported methods, including numbers above `i32::MAX`, return 6; unsupported method names return `unknown`.

## Status

| Part | Content | Status |
|---|---|---|
| 1 | crate wasm/: plain C exports over capi/ | done |
| 2 | JavaScript wrapper wasm/js/ | planned |
| 3 | gate step under Node | planned |
| 4 | fixture replay with equal bits | planned |
| 5 | document, example, README | planned |
