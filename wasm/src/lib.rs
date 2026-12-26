//! Plain C WebAssembly exports over the C API, with no imports or formulas.
//!
//! One instance is for one thread; calls and buffer reads must be serialized.
//! Rust panics trap: `catch_unwind` catches nothing on wasm32-unknown-unknown;
//! JavaScript receives a `WebAssembly.RuntimeError`.
use core::{cell::UnsafeCell, ffi::c_char};
use ricemath_fluid_friction_capi as capi;

struct Buffers {
    f64_out: f64,
    f32_out: f32,
}
struct SharedBuffers(UnsafeCell<Buffers>);
// SAFETY: each WebAssembly instance is used by one thread; native tests serialize access.
unsafe impl Sync for SharedBuffers {}
static BUFFERS: SharedBuffers = SharedBuffers(UnsafeCell::new(Buffers {
    f64_out: 0.0,
    f32_out: 0.0,
}));
fn f64_ptr() -> *mut f64 {
    // SAFETY: the static allocation lives forever; no reference or value access is made.
    unsafe { core::ptr::addr_of_mut!((*BUFFERS.0.get()).f64_out) }
}
fn f32_ptr() -> *mut f32 {
    // SAFETY: the static allocation lives forever; no reference or value access is made.
    unsafe { core::ptr::addr_of_mut!((*BUFFERS.0.get()).f32_out) }
}
macro_rules! direct_methods {
    ($re:ident, $ed:ident; $($n:literal: $f64:ident, $f32:ident($($arg:ident),+);)*) => {
        unsafe fn direct64(method: u32, $re: f64, $ed: f64, out: *mut f64) -> i32 {
            // SAFETY: caller provides an aligned writable local output.
            unsafe { match method { $($n => capi::$f64($($arg,)+ out),)* _ => capi::RM_FRICTION_UNKNOWN_METHOD } }
        }
        unsafe fn direct32(method: u32, $re: f32, $ed: f32, out: *mut f32) -> i32 {
            // SAFETY: caller provides an aligned writable local output.
            unsafe { match method { $($n => capi::$f32($($arg,)+ out),)* _ => capi::RM_FRICTION_UNKNOWN_METHOD } }
        }
    };
}
direct_methods! { re, ed;
    0: rm_friction_laminar, rm_friction_laminar_f32(re);
    1: rm_friction_colebrook, rm_friction_colebrook_f32(re, ed);
    2: rm_friction_clamond, rm_friction_clamond_f32(re, ed);
    3: rm_friction_blasius, rm_friction_blasius_f32(re);
    4: rm_friction_prandtl_von_karman_nikuradse, rm_friction_prandtl_von_karman_nikuradse_f32(re);
    5: rm_friction_von_karman, rm_friction_von_karman_f32(ed);
    6: rm_friction_moody, rm_friction_moody_f32(re, ed);
    7: rm_friction_alshul_1952, rm_friction_alshul_1952_f32(re, ed);
    8: rm_friction_wood_1966, rm_friction_wood_1966_f32(re, ed);
    9: rm_friction_churchill_1973, rm_friction_churchill_1973_f32(re, ed);
    10: rm_friction_eck_1973, rm_friction_eck_1973_f32(re, ed);
    11: rm_friction_jain_1976, rm_friction_jain_1976_f32(re, ed);
    12: rm_friction_swamee_jain_1976, rm_friction_swamee_jain_1976_f32(re, ed);
    13: rm_friction_churchill_1977, rm_friction_churchill_1977_f32(re, ed);
    14: rm_friction_chen_1979, rm_friction_chen_1979_f32(re, ed);
    15: rm_friction_round_1980, rm_friction_round_1980_f32(re, ed);
    16: rm_friction_shacham_1980, rm_friction_shacham_1980_f32(re, ed);
    17: rm_friction_barr_1981, rm_friction_barr_1981_f32(re, ed);
    18: rm_friction_zigrang_sylvester_1, rm_friction_zigrang_sylvester_1_f32(re, ed);
    19: rm_friction_zigrang_sylvester_2, rm_friction_zigrang_sylvester_2_f32(re, ed);
    20: rm_friction_haaland, rm_friction_haaland_f32(re, ed);
    21: rm_friction_serghides_1, rm_friction_serghides_1_f32(re, ed);
    22: rm_friction_serghides_2, rm_friction_serghides_2_f32(re, ed);
    23: rm_friction_tsal_1989, rm_friction_tsal_1989_f32(re, ed);
    24: rm_friction_manadilli_1997, rm_friction_manadilli_1997_f32(re, ed);
    25: rm_friction_romeo_2002, rm_friction_romeo_2002_f32(re, ed);
    26: rm_friction_sonnad_goudar_2006, rm_friction_sonnad_goudar_2006_f32(re, ed);
    27: rm_friction_rao_kumar_2007, rm_friction_rao_kumar_2007_f32(re, ed);
    28: rm_friction_buzzelli_2008, rm_friction_buzzelli_2008_f32(re, ed);
    29: rm_friction_avci_karagoz_2009, rm_friction_avci_karagoz_2009_f32(re, ed);
    30: rm_friction_papaevangelo_2010, rm_friction_papaevangelo_2010_f32(re, ed);
    31: rm_friction_brkic_2011_1, rm_friction_brkic_2011_1_f32(re, ed);
    32: rm_friction_brkic_2011_2, rm_friction_brkic_2011_2_f32(re, ed);
    33: rm_friction_fang_2011, rm_friction_fang_2011_f32(re, ed);
}
macro_rules! with_method {
    ($name:ident, $ty:ty, $call:ident) => {
        unsafe fn $name(method: u32, re: $ty, ed: $ty, out: *mut $ty) -> i32 {
            let Ok(method) = i32::try_from(method) else {
                return capi::RM_FRICTION_UNKNOWN_METHOD;
            };
            // SAFETY: caller provides an aligned writable local output.
            unsafe { capi::$call(method, re, ed, out) }
        }
    };
}
with_method!(with64, f64, rm_friction_friction_factor_with);
with_method!(with32, f32, rm_friction_friction_factor_with_f32);
macro_rules! value_exports {
    ($($name:ident [$ty:ty, $field:ident] = $call:path, ($($arg:ident: $argty:ty),+);)*) => {
        $(
            #[doc = concat!("Evaluate `", stringify!($call), "`; update the output buffer only on success.")]
            #[unsafe(no_mangle)]
            pub extern "C" fn $name($($arg: $argty),+) -> i32 {
                let mut out: $ty = 0.0;
                // SAFETY: out is an aligned writable local value.
                let status = unsafe { $call($($arg,)+ &mut out) };
                if status == capi::RM_FRICTION_OK {
                    // SAFETY: one thread owns the instance; native tests serialize calls.
                    unsafe { (*BUFFERS.0.get()).$field = out; }
                }
                status
            }
        )*
    };
}
value_exports! {
    rm_friction_wasm_direct [f64, f64_out] = direct64, (method: u32, re: f64, ed: f64);
    rm_friction_wasm_friction_factor [f64, f64_out] = capi::rm_friction_friction_factor, (re: f64, ed: f64);
    rm_friction_wasm_friction_factor_with [f64, f64_out] = with64, (method: u32, re: f64, ed: f64);
    rm_friction_wasm_darcy_weisbach [f64, f64_out] = capi::rm_friction_darcy_weisbach, (fd: f64, l: f64, d: f64, rho: f64, v: f64);
    rm_friction_wasm_one_phase_dp [f64, f64_out] = capi::rm_friction_one_phase_dp, (m: f64, rho: f64, mu: f64, d: f64, roughness: f64, l: f64);
    rm_friction_wasm_direct_f32 [f32, f32_out] = direct32, (method: u32, re: f32, ed: f32);
    rm_friction_wasm_friction_factor_f32 [f32, f32_out] = capi::rm_friction_friction_factor_f32, (re: f32, ed: f32);
    rm_friction_wasm_friction_factor_with_f32 [f32, f32_out] = with32, (method: u32, re: f32, ed: f32);
    rm_friction_wasm_darcy_weisbach_f32 [f32, f32_out] = capi::rm_friction_darcy_weisbach_f32, (fd: f32, l: f32, d: f32, rho: f32, v: f32);
    rm_friction_wasm_one_phase_dp_f32 [f32, f32_out] = capi::rm_friction_one_phase_dp_f32, (m: f32, rho: f32, mu: f32, d: f32, roughness: f32, l: f32);
    rm_friction_wasm_rectangular_laminar_product [f64, f64_out] = capi::rm_friction_rectangular_laminar_product, (aspect_ratio: f64);
    rm_friction_wasm_annular_laminar_product [f64, f64_out] = capi::rm_friction_annular_laminar_product, (radius_ratio: f64);
    rm_friction_wasm_rectangular_hydraulic_diameter [f64, f64_out] = capi::rm_friction_rectangular_hydraulic_diameter, (width: f64, height: f64);
    rm_friction_wasm_annular_hydraulic_diameter [f64, f64_out] = capi::rm_friction_annular_hydraulic_diameter, (inner_radius: f64, outer_radius: f64);
    rm_friction_wasm_rectangular_laminar_product_f32 [f32, f32_out] = capi::rm_friction_rectangular_laminar_product_f32, (aspect_ratio: f32);
    rm_friction_wasm_annular_laminar_product_f32 [f32, f32_out] = capi::rm_friction_annular_laminar_product_f32, (radius_ratio: f32);
    rm_friction_wasm_rectangular_hydraulic_diameter_f32 [f32, f32_out] = capi::rm_friction_rectangular_hydraulic_diameter_f32, (width: f32, height: f32);
    rm_friction_wasm_annular_hydraulic_diameter_f32 [f32, f32_out] = capi::rm_friction_annular_hydraulic_diameter_f32, (inner_radius: f32, outer_radius: f32);
}
struct Records {
    r64: capi::RmPipePressureDrop,
    r32: capi::RmPipePressureDropF32,
}
struct SharedRecords(UnsafeCell<Records>);
// SAFETY: each WebAssembly instance is used by one thread; native tests serialize access.
unsafe impl Sync for SharedRecords {}
static RECORDS: SharedRecords = SharedRecords(UnsafeCell::new(Records {
    r64: capi::RmPipePressureDrop {
        velocity: 0.0,
        reynolds: 0.0,
        relative_roughness: 0.0,
        friction_factor: 0.0,
        pressure_drop: 0.0,
        head_loss: 0.0,
        pressure_gradient: 0.0,
        pumping_power: 0.0,
        regime: 0,
    },
    r32: capi::RmPipePressureDropF32 {
        velocity: 0.0,
        reynolds: 0.0,
        relative_roughness: 0.0,
        friction_factor: 0.0,
        pressure_drop: 0.0,
        head_loss: 0.0,
        pressure_gradient: 0.0,
        pumping_power: 0.0,
        regime: 0,
    },
}));
fn record64_ptr() -> *mut capi::RmPipePressureDrop {
    // SAFETY: the static allocation lives forever; no reference or value access is made.
    unsafe { core::ptr::addr_of_mut!((*RECORDS.0.get()).r64) }
}
fn record32_ptr() -> *mut capi::RmPipePressureDropF32 {
    // SAFETY: the static allocation lives forever; no reference or value access is made.
    unsafe { core::ptr::addr_of_mut!((*RECORDS.0.get()).r32) }
}
/// Evaluate `pipe_pressure_drop` in f64; the record buffer changes only on success.
#[unsafe(no_mangle)]
pub extern "C" fn rm_friction_wasm_pipe_pressure_drop(
    volume_flow: f64,
    density: f64,
    viscosity: f64,
    diameter: f64,
    roughness: f64,
    length: f64,
    gravity: f64,
) -> i32 {
    // SAFETY: the record pointer is aligned and writable; one thread owns the instance.
    unsafe {
        capi::rm_friction_pipe_pressure_drop(
            volume_flow,
            density,
            viscosity,
            diameter,
            roughness,
            length,
            gravity,
            record64_ptr(),
        )
    }
}
/// Evaluate `pipe_pressure_drop` in f32; the record buffer changes only on success.
#[unsafe(no_mangle)]
pub extern "C" fn rm_friction_wasm_pipe_pressure_drop_f32(
    volume_flow: f32,
    density: f32,
    viscosity: f32,
    diameter: f32,
    roughness: f32,
    length: f32,
    gravity: f32,
) -> i32 {
    // SAFETY: the record pointer is aligned and writable; one thread owns the instance.
    unsafe {
        capi::rm_friction_pipe_pressure_drop_f32(
            volume_flow,
            density,
            viscosity,
            diameter,
            roughness,
            length,
            gravity,
            record32_ptr(),
        )
    }
}
fn method_text(method: u32) -> *const c_char {
    capi::rm_friction_method_name(i32::try_from(method).unwrap_or(-1))
}
fn status_text(status: i32) -> *const c_char {
    capi::rm_friction_status_name(status)
}
fn version_text() -> *const c_char {
    capi::rm_friction_version()
}
// Native tests preserve the low 32 address bits, matching the wasm32 ABI.
fn wasm_address<T>(pointer: *const T) -> u32 {
    u32::try_from(pointer as usize & 0xffff_ffff).unwrap_or_default()
}
macro_rules! pointer_exports {
    ($($name:ident($($arg:ident: $ty:ty),*) = $call:ident;)*) => {
        $(
            #[doc = concat!("Return the wasm32 address from `", stringify!($call), "`.")]
            #[unsafe(no_mangle)]
            pub extern "C" fn $name($($arg: $ty),*) -> u32 { wasm_address($call($($arg),*)) }
        )*
    };
}
pointer_exports! {
    rm_friction_wasm_out_ptr() = f64_ptr;
    rm_friction_wasm_out_ptr_f32() = f32_ptr;
    rm_friction_wasm_record_ptr() = record64_ptr;
    rm_friction_wasm_record_ptr_f32() = record32_ptr;
    rm_friction_wasm_method_name(method: u32) = method_text;
    rm_friction_wasm_status_name(status: i32) = status_text;
    rm_friction_wasm_version() = version_text;
}
/// Return the number of stable C method identifiers.
#[unsafe(no_mangle)]
pub extern "C" fn rm_friction_wasm_method_count() -> u32 {
    u32::try_from(capi::rm_friction_method_count()).unwrap_or_default()
}
/// Return the Reynolds number below which the dispatcher selects laminar flow.
#[unsafe(no_mangle)]
pub extern "C" fn rm_friction_wasm_laminar_transition_pipe() -> f64 {
    capi::rm_friction_laminar_transition_pipe()
}

/// Inputs and outputs of one uncertainty call (six slots cover the widest function).
#[repr(C)]
struct Prop<T> {
    x: [T; 6],
    s: [T; 6],
    value: T,
    std_dev: T,
    grad: [T; 6],
    note: i32,
    detail: *const c_char,
}
const fn prop<T: Copy>(zero: T) -> Prop<T> {
    Prop {
        x: [zero; 6],
        s: [zero; 6],
        value: zero,
        std_dev: zero,
        grad: [zero; 6],
        note: 0,
        detail: core::ptr::null(),
    }
}
struct SharedProp(UnsafeCell<(Prop<f64>, Prop<f32>)>);
// SAFETY: each WebAssembly instance is used by one thread; native tests serialize access.
unsafe impl Sync for SharedProp {}
static PROP: SharedProp = SharedProp(UnsafeCell::new((prop(0.0_f64), prop(0.0_f32))));
fn block64() -> *mut Prop<f64> {
    // SAFETY: the static lives forever; only an address is taken.
    unsafe { core::ptr::addr_of_mut!((*PROP.0.get()).0) }
}
fn block32() -> *mut Prop<f32> {
    // SAFETY: the static lives forever; only an address is taken.
    unsafe { core::ptr::addr_of_mut!((*PROP.0.get()).1) }
}
/// Return the wasm32 address of the uncertainty block for `precision` 64 or 32.
/// Elements of that precision: `x[6]`, `s[6]`, value, deviation, `grad[6]`.
#[unsafe(no_mangle)]
pub extern "C" fn rm_friction_wasm_propagate_ptr(precision: u32) -> u32 {
    if precision == 32 {
        wasm_address(block32())
    } else {
        wasm_address(block64())
    }
}
fn last<T>(p: *mut Prop<T>) -> (i32, *const c_char) {
    // SAFETY: the pointer comes from `block64` or `block32`; one thread owns the instance.
    let block = unsafe { &*p };
    (block.note, block.detail)
}
/// Return the note of the last successful uncertainty call: 0, or `kind + 256 * (input + 1)`.
#[unsafe(no_mangle)]
pub extern "C" fn rm_friction_wasm_propagate_note(precision: u32) -> i32 {
    if precision == 32 {
        last(block32()).0
    } else {
        last(block64()).0
    }
}
/// Return the address of the detail text of the last uncertainty call, or 0.
#[unsafe(no_mangle)]
pub extern "C" fn rm_friction_wasm_propagate_detail(precision: u32) -> u32 {
    wasm_address(if precision == 32 {
        last(block32()).1
    } else {
        last(block64()).1
    })
}
/// A C propagation export: `x`, `std_dev`, correlation, value, deviation, note, gradient, detail.
type Propagate<T> = unsafe extern "C" fn(
    *const T,
    *const T,
    *const T,
    *mut T,
    *mut T,
    *mut i32,
    *mut T,
    *mut *const c_char,
) -> i32;
/// Select the C propagation export of operation `op` for f64.
fn pick_f64(op: u32) -> Option<Propagate<f64>> {
    match op {
        0 => Some(capi::rm_friction_laminar_propagate),
        1 => Some(capi::rm_friction_colebrook_propagate),
        2 => Some(capi::rm_friction_clamond_propagate),
        3 => Some(capi::rm_friction_blasius_propagate),
        4 => Some(capi::rm_friction_prandtl_von_karman_nikuradse_propagate),
        5 => Some(capi::rm_friction_von_karman_propagate),
        6 => Some(capi::rm_friction_moody_propagate),
        7 => Some(capi::rm_friction_alshul_1952_propagate),
        8 => Some(capi::rm_friction_wood_1966_propagate),
        9 => Some(capi::rm_friction_churchill_1973_propagate),
        10 => Some(capi::rm_friction_eck_1973_propagate),
        11 => Some(capi::rm_friction_jain_1976_propagate),
        12 => Some(capi::rm_friction_swamee_jain_1976_propagate),
        13 => Some(capi::rm_friction_churchill_1977_propagate),
        14 => Some(capi::rm_friction_chen_1979_propagate),
        15 => Some(capi::rm_friction_round_1980_propagate),
        16 => Some(capi::rm_friction_shacham_1980_propagate),
        17 => Some(capi::rm_friction_barr_1981_propagate),
        18 => Some(capi::rm_friction_zigrang_sylvester_1_propagate),
        19 => Some(capi::rm_friction_zigrang_sylvester_2_propagate),
        20 => Some(capi::rm_friction_haaland_propagate),
        21 => Some(capi::rm_friction_serghides_1_propagate),
        22 => Some(capi::rm_friction_serghides_2_propagate),
        23 => Some(capi::rm_friction_tsal_1989_propagate),
        24 => Some(capi::rm_friction_manadilli_1997_propagate),
        25 => Some(capi::rm_friction_romeo_2002_propagate),
        26 => Some(capi::rm_friction_sonnad_goudar_2006_propagate),
        27 => Some(capi::rm_friction_rao_kumar_2007_propagate),
        28 => Some(capi::rm_friction_buzzelli_2008_propagate),
        29 => Some(capi::rm_friction_avci_karagoz_2009_propagate),
        30 => Some(capi::rm_friction_papaevangelo_2010_propagate),
        31 => Some(capi::rm_friction_brkic_2011_1_propagate),
        32 => Some(capi::rm_friction_brkic_2011_2_propagate),
        33 => Some(capi::rm_friction_fang_2011_propagate),
        34 => Some(capi::rm_friction_friction_factor_propagate),
        35 => Some(capi::rm_friction_darcy_weisbach_propagate),
        36 => Some(capi::rm_friction_one_phase_dp_propagate),
        37 => Some(capi::rm_friction_rectangular_hydraulic_diameter_propagate),
        38 => Some(capi::rm_friction_annular_hydraulic_diameter_propagate),
        40 => Some(capi::rm_friction_rectangular_laminar_product_propagate),
        41 => Some(capi::rm_friction_annular_laminar_product_propagate),
        _ => None,
    }
}
fn prop64(op: u32, method: i32, p: &mut Prop<f64>) -> i32 {
    let mut note = 0_i32;
    let mut detail: *const c_char = core::ptr::null();
    let mut g = [0.0_f64; 6];
    let (mut v, mut d) = (0.0_f64, 0.0_f64);
    let nul = core::ptr::null();
    let (x, s) = (p.x.as_ptr(), p.s.as_ptr());
    let st = match (op, pick_f64(op)) {
        // SAFETY: x and s hold six values (at least N); the locals are writable; the correlation is NULL.
        (_, Some(call)) => unsafe {
            call(
                x,
                s,
                nul,
                &raw mut v,
                &raw mut d,
                &raw mut note,
                g.as_mut_ptr(),
                &raw mut detail,
            )
        },
        // SAFETY: as above; `method` is checked by the C function.
        (39, None) => unsafe {
            capi::rm_friction_friction_factor_with_propagate(
                method,
                x,
                s,
                nul,
                &raw mut v,
                &raw mut d,
                &raw mut note,
                g.as_mut_ptr(),
                &raw mut detail,
            )
        },
        _ => capi::RM_FRICTION_UNKNOWN_METHOD,
    };
    p.detail = detail;
    if st == 0 {
        (p.value, p.std_dev, p.note, p.grad) = (v, d, note, g);
    }
    st
}
/// Select the C propagation export of operation `op` for f32.
fn pick_f32(op: u32) -> Option<Propagate<f32>> {
    match op {
        0 => Some(capi::rm_friction_laminar_propagate_f32),
        1 => Some(capi::rm_friction_colebrook_propagate_f32),
        2 => Some(capi::rm_friction_clamond_propagate_f32),
        3 => Some(capi::rm_friction_blasius_propagate_f32),
        4 => Some(capi::rm_friction_prandtl_von_karman_nikuradse_propagate_f32),
        5 => Some(capi::rm_friction_von_karman_propagate_f32),
        6 => Some(capi::rm_friction_moody_propagate_f32),
        7 => Some(capi::rm_friction_alshul_1952_propagate_f32),
        8 => Some(capi::rm_friction_wood_1966_propagate_f32),
        9 => Some(capi::rm_friction_churchill_1973_propagate_f32),
        10 => Some(capi::rm_friction_eck_1973_propagate_f32),
        11 => Some(capi::rm_friction_jain_1976_propagate_f32),
        12 => Some(capi::rm_friction_swamee_jain_1976_propagate_f32),
        13 => Some(capi::rm_friction_churchill_1977_propagate_f32),
        14 => Some(capi::rm_friction_chen_1979_propagate_f32),
        15 => Some(capi::rm_friction_round_1980_propagate_f32),
        16 => Some(capi::rm_friction_shacham_1980_propagate_f32),
        17 => Some(capi::rm_friction_barr_1981_propagate_f32),
        18 => Some(capi::rm_friction_zigrang_sylvester_1_propagate_f32),
        19 => Some(capi::rm_friction_zigrang_sylvester_2_propagate_f32),
        20 => Some(capi::rm_friction_haaland_propagate_f32),
        21 => Some(capi::rm_friction_serghides_1_propagate_f32),
        22 => Some(capi::rm_friction_serghides_2_propagate_f32),
        23 => Some(capi::rm_friction_tsal_1989_propagate_f32),
        24 => Some(capi::rm_friction_manadilli_1997_propagate_f32),
        25 => Some(capi::rm_friction_romeo_2002_propagate_f32),
        26 => Some(capi::rm_friction_sonnad_goudar_2006_propagate_f32),
        27 => Some(capi::rm_friction_rao_kumar_2007_propagate_f32),
        28 => Some(capi::rm_friction_buzzelli_2008_propagate_f32),
        29 => Some(capi::rm_friction_avci_karagoz_2009_propagate_f32),
        30 => Some(capi::rm_friction_papaevangelo_2010_propagate_f32),
        31 => Some(capi::rm_friction_brkic_2011_1_propagate_f32),
        32 => Some(capi::rm_friction_brkic_2011_2_propagate_f32),
        33 => Some(capi::rm_friction_fang_2011_propagate_f32),
        34 => Some(capi::rm_friction_friction_factor_propagate_f32),
        35 => Some(capi::rm_friction_darcy_weisbach_propagate_f32),
        36 => Some(capi::rm_friction_one_phase_dp_propagate_f32),
        37 => Some(capi::rm_friction_rectangular_hydraulic_diameter_propagate_f32),
        38 => Some(capi::rm_friction_annular_hydraulic_diameter_propagate_f32),
        40 => Some(capi::rm_friction_rectangular_laminar_product_propagate_f32),
        41 => Some(capi::rm_friction_annular_laminar_product_propagate_f32),
        _ => None,
    }
}
fn prop32(op: u32, method: i32, p: &mut Prop<f32>) -> i32 {
    let mut note = 0_i32;
    let mut detail: *const c_char = core::ptr::null();
    let mut g = [0.0_f32; 6];
    let (mut v, mut d) = (0.0_f32, 0.0_f32);
    let nul = core::ptr::null();
    let (x, s) = (p.x.as_ptr(), p.s.as_ptr());
    let st = match (op, pick_f32(op)) {
        // SAFETY: x and s hold six values (at least N); the locals are writable; the correlation is NULL.
        (_, Some(call)) => unsafe {
            call(
                x,
                s,
                nul,
                &raw mut v,
                &raw mut d,
                &raw mut note,
                g.as_mut_ptr(),
                &raw mut detail,
            )
        },
        // SAFETY: as above; `method` is checked by the C function.
        (39, None) => unsafe {
            capi::rm_friction_friction_factor_with_propagate_f32(
                method,
                x,
                s,
                nul,
                &raw mut v,
                &raw mut d,
                &raw mut note,
                g.as_mut_ptr(),
                &raw mut detail,
            )
        },
        _ => capi::RM_FRICTION_UNKNOWN_METHOD,
    };
    p.detail = detail;
    if st == 0 {
        (p.value, p.std_dev, p.note, p.grad) = (v, d, note, g);
    }
    st
}
/// Propagate independent deviations for operation `op` (0 to 33 as the methods, 34 `friction_factor`,
/// 35 `darcy_weisbach`, 36 `one_phase_dp`, 37 and 38 the hydraulic diameters, 39 with `method`, 40 and 41 the laminar products).
/// Inputs are read from the block of `rm_friction_wasm_propagate_ptr`; the block and the note change only on status 0.
#[unsafe(no_mangle)]
pub extern "C" fn rm_friction_wasm_propagate(precision: u32, op: u32, method: i32) -> i32 {
    if precision == 32 {
        // SAFETY: one thread owns the instance; native tests serialize calls.
        prop32(op, method, unsafe { &mut *block32() })
    } else {
        // SAFETY: one thread owns the instance; native tests serialize calls.
        prop64(op, method, unsafe { &mut *block64() })
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::{ffi::CStr, sync::Mutex};
    static LOCK: Mutex<()> = Mutex::new(());

    fn text(ptr: *const c_char) -> &'static CStr {
        // SAFETY: callers pass only static nul-terminated C API strings.
        unsafe { CStr::from_ptr(ptr) }
    }
    macro_rules! parity {
        ($ty:ty, $read:ident, $wasm:expr, $c:ident($($arg:expr),*)) => {{
            let mut expected: $ty = 0.0;
            // SAFETY: expected is an aligned, writable local value.
            let status = unsafe { capi::$c($($arg,)* &mut expected) };
            let before = $read().to_bits();
            assert_eq!($wasm, status);
            assert_eq!($read().to_bits(), if status == 0 { expected.to_bits() } else { before });
        }};
    }
    macro_rules! precision_tests {
        ($test:ident, $ty:ty, $index:tt, $field:ident, $direct:ident, $auto:ident,
         $with:ident, $darcy:ident, $dp:ident, $cauto:ident, $cwith:ident, $cdarcy:ident, $cdp:ident) => {
            #[test]
            fn $test() {
                let _guard = LOCK.lock().unwrap();
                let read = || {
                    // SAFETY: LOCK serializes every test that accesses the buffers.
                    unsafe { (*BUFFERS.0.get()).$field }
                };
                for n in 0..34 {
                    let name = text(method_text(n)).to_str().unwrap();
                    let (re, ed) = (1e5, 1e-4);
                    let mut expected: $ty = 0.0;
                    // SAFETY: every selected C function receives an aligned writable local.
                    let status = unsafe {
                        if let Some(row) = capi::RE_ED_FUNCTIONS.iter().find(|row| row.0 == name) {
                            row.$index(re, ed, &mut expected)
                        } else if let Some(row) =
                            capi::RE_FUNCTIONS.iter().find(|row| row.0 == name)
                        {
                            row.$index(re, &mut expected)
                        } else {
                            let row = capi::ED_FUNCTIONS.iter().find(|row| row.0 == name).unwrap();
                            row.$index(ed, &mut expected)
                        }
                    };
                    assert_eq!(status, 0, "{name}");
                    assert_eq!($direct(n, re, ed), status, "{name}");
                    assert_eq!(read().to_bits(), expected.to_bits(), "{name}");
                    for re in [1000.0, 1e5] {
                        parity!(
                            $ty,
                            read,
                            $with(n, re, ed),
                            $cwith(i32::try_from(n).unwrap(), re, ed)
                        );
                        parity!($ty, read, $auto(re, ed), $cauto(re, ed));
                    }
                }
                parity!(
                    $ty,
                    read,
                    $dp(10.0, 1000.0, 1e-5, 0.1, 0.0, 1.0),
                    $cdp(10.0, 1000.0, 1e-5, 0.1, 0.0, 1.0)
                );
                parity!(
                    $ty,
                    read,
                    $darcy(0.02, 10.0, 0.1, 1000.0, 2.0),
                    $cdarcy(0.02, 10.0, 0.1, 1000.0, 2.0)
                );
                let before = read().to_bits();
                for n in [34, u32::try_from(i32::MAX).unwrap() + 1, u32::MAX] {
                    assert_eq!($direct(n, 1e5, 1e-4), 6);
                    assert_eq!($with(n, 1e5, 1e-4), 6);
                    assert_eq!(read().to_bits(), before);
                }
                for (n, re, ed, status) in [
                    (1, 0.0, 1e-4, 257),
                    (1, 1e5, 4.0, 2),
                    (5, 1e5, -1.0, 257),
                    (1, <$ty>::NAN, 0.0, 257),
                    (1, 1e5, <$ty>::INFINITY, 513),
                ] {
                    assert_eq!($direct(n, re, ed), status);
                    assert_eq!(read().to_bits(), before);
                }
                assert_eq!($with(1, 0.0, 1e-4), 513);
                assert_eq!(read().to_bits(), before);
                parity!($ty, read, $auto(0.0, 0.0), $cauto(0.0, 0.0));
                parity!(
                    $ty,
                    read,
                    $darcy(-1.0, 10.0, 0.1, 1000.0, 2.0),
                    $cdarcy(-1.0, 10.0, 0.1, 1000.0, 2.0)
                );
                parity!(
                    $ty,
                    read,
                    $dp(10.0, 1000.0, 0.0, 0.1, 0.0, 1.0),
                    $cdp(10.0, 1000.0, 0.0, 0.1, 0.0, 1.0)
                );
            }
        };
    }
    precision_tests!(
        parity_f64,
        f64,
        1,
        f64_out,
        rm_friction_wasm_direct,
        rm_friction_wasm_friction_factor,
        rm_friction_wasm_friction_factor_with,
        rm_friction_wasm_darcy_weisbach,
        rm_friction_wasm_one_phase_dp,
        rm_friction_friction_factor,
        rm_friction_friction_factor_with,
        rm_friction_darcy_weisbach,
        rm_friction_one_phase_dp
    );
    precision_tests!(
        parity_f32,
        f32,
        2,
        f32_out,
        rm_friction_wasm_direct_f32,
        rm_friction_wasm_friction_factor_f32,
        rm_friction_wasm_friction_factor_with_f32,
        rm_friction_wasm_darcy_weisbach_f32,
        rm_friction_wasm_one_phase_dp_f32,
        rm_friction_friction_factor_f32,
        rm_friction_friction_factor_with_f32,
        rm_friction_darcy_weisbach_f32,
        rm_friction_one_phase_dp_f32
    );

    macro_rules! duct_parity {
        ($ty:ty, $field:ident, $wasm:ident, $c:ident, [$($arg:expr),+]) => {{
            let mut expected: $ty = 0.0;
            // SAFETY: expected is an aligned, writable local value.
            let status = unsafe { capi::$c($($arg,)+ &mut expected) };
            // SAFETY: LOCK serializes every test that accesses the buffers.
            let before = unsafe { (*BUFFERS.0.get()).$field }.to_bits();
            assert_eq!($wasm($($arg),+), status);
            // SAFETY: LOCK serializes every test that accesses the buffers.
            let after = unsafe { (*BUFFERS.0.get()).$field }.to_bits();
            assert_eq!(after, if status == 0 { expected.to_bits() } else { before });
            status
        }};
    }

    #[test]
    fn duct_exports_equal_the_c_api_bit_for_bit() {
        let _guard = LOCK.lock().unwrap();
        for (a, b) in [(0.5, 1.0), (0.9, 2.0), (0.25, 0.75), (0.1, 3.0)] {
            let statuses = [
                duct_parity!(
                    f64,
                    f64_out,
                    rm_friction_wasm_rectangular_laminar_product,
                    rm_friction_rectangular_laminar_product,
                    [a]
                ),
                duct_parity!(
                    f64,
                    f64_out,
                    rm_friction_wasm_annular_laminar_product,
                    rm_friction_annular_laminar_product,
                    [a]
                ),
                duct_parity!(
                    f64,
                    f64_out,
                    rm_friction_wasm_rectangular_hydraulic_diameter,
                    rm_friction_rectangular_hydraulic_diameter,
                    [a, b]
                ),
                duct_parity!(
                    f64,
                    f64_out,
                    rm_friction_wasm_annular_hydraulic_diameter,
                    rm_friction_annular_hydraulic_diameter,
                    [a, b]
                ),
            ];
            assert_eq!(statuses, [0; 4]);
        }
    }

    #[test]
    fn duct_f32_exports_equal_the_c_api_bit_for_bit() {
        let _guard = LOCK.lock().unwrap();
        for (a, b) in [(0.5, 1.0), (0.9, 2.0), (0.25, 0.75), (0.1, 3.0)] {
            let statuses = [
                duct_parity!(
                    f32,
                    f32_out,
                    rm_friction_wasm_rectangular_laminar_product_f32,
                    rm_friction_rectangular_laminar_product_f32,
                    [a]
                ),
                duct_parity!(
                    f32,
                    f32_out,
                    rm_friction_wasm_annular_laminar_product_f32,
                    rm_friction_annular_laminar_product_f32,
                    [a]
                ),
                duct_parity!(
                    f32,
                    f32_out,
                    rm_friction_wasm_rectangular_hydraulic_diameter_f32,
                    rm_friction_rectangular_hydraulic_diameter_f32,
                    [a, b]
                ),
                duct_parity!(
                    f32,
                    f32_out,
                    rm_friction_wasm_annular_hydraulic_diameter_f32,
                    rm_friction_annular_hydraulic_diameter_f32,
                    [a, b]
                ),
            ];
            assert_eq!(statuses, [0; 4]);
        }
    }

    #[test]
    fn duct_exports_report_the_c_api_error_code_and_keep_the_buffer() {
        let _guard = LOCK.lock().unwrap();
        for bad in [-1.0, f64::NAN, f64::INFINITY] {
            assert_ne!(
                duct_parity!(
                    f64,
                    f64_out,
                    rm_friction_wasm_rectangular_laminar_product,
                    rm_friction_rectangular_laminar_product,
                    [bad]
                ),
                0
            );
            assert_ne!(
                duct_parity!(
                    f64,
                    f64_out,
                    rm_friction_wasm_rectangular_hydraulic_diameter,
                    rm_friction_rectangular_hydraulic_diameter,
                    [bad, 1.0]
                ),
                0
            );
            assert_ne!(
                duct_parity!(
                    f64,
                    f64_out,
                    rm_friction_wasm_annular_hydraulic_diameter,
                    rm_friction_annular_hydraulic_diameter,
                    [0.5, bad]
                ),
                0
            );
        }
    }

    #[test]
    fn addresses_preserve_low_32_bits() {
        for (address, expected) in [
            (0_usize, 0_u32),
            (0x7fff_ffff, 0x7fff_ffff),
            (0x8000_0000, 0x8000_0000),
            (0xffff_ffff, u32::MAX),
        ] {
            assert_eq!(wasm_address(address as *const u8), expected);
        }
        #[cfg(target_pointer_width = "64")]
        for (address, expected) in [
            (0x0000_0001_0000_0000_usize, 0_u32),
            (0x1234_5678_9abc_def0, 0x9abc_def0),
            (usize::MAX, u32::MAX),
        ] {
            assert_eq!(wasm_address(address as *const u8), expected);
        }
    }

    #[test]
    fn metadata() {
        let _guard = LOCK.lock().unwrap();
        assert_eq!(rm_friction_wasm_method_count(), 34);
        for (n, name) in [
            (0, c"laminar"),
            (33, c"fang_2011"),
            (34, c"unknown"),
            (u32::MAX, c"unknown"),
        ] {
            assert_eq!(text(method_text(n)), name);
            assert_eq!(
                rm_friction_wasm_method_name(n),
                wasm_address(method_text(n))
            );
        }
        for (n, name) in [(0, c"ok"), (1, c"invalid_input"), (6, c"unknown_method")] {
            assert_eq!(text(status_text(n)), name);
            assert_eq!(
                rm_friction_wasm_status_name(n),
                wasm_address(status_text(n))
            );
        }
        assert_eq!(rm_friction_wasm_laminar_transition_pipe(), 2040.0);
        assert_eq!(
            text(version_text()).to_str().unwrap(),
            ricemath_fluid_friction::VERSION
        );
        assert_eq!(rm_friction_wasm_version(), wasm_address(version_text()));
        assert_eq!(rm_friction_wasm_out_ptr(), wasm_address(f64_ptr()));
        assert_eq!(rm_friction_wasm_out_ptr_f32(), wasm_address(f32_ptr()));
    }
}
