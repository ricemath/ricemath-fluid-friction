//! NEON lane operations in scalar evaluation order; rejected values remain untouched.
use crate::batch::kernel::{self, MODE_BLASIUS, MODE_LAMINAR, OK, SCALAR};
use core::arch::aarch64 as arch;
const PRESSURE: u8 = 3;
macro_rules! wrapper {
    ($name:ident, $run:ident, $input:expr, $mode:expr, $value:ident, $code:ident, $($arg:ident: $ty:ty),+) => {
        /// # Safety
        /// The caller must ensure that NEON is available.
        #[target_feature(enable = "neon")]
        pub(super) unsafe fn $name($($arg: $ty),+) {
            // SAFETY: the caller guarantees NEON; all arguments are bounded slices.
            unsafe { $run($input, $mode, $value, $code) };
        }
    };
}
macro_rules! kernels {
    ($t:ty, $n:expr, $run:ident, $fr:ident, $dp:ident, $set:ident, $load:ident, $store:ident,
     $gt:ident, $ge:ident, $lt:ident, $and:ident, $abs:ident, $blend:ident, $div:ident,
     $mul:ident, $sqrt:ident, $flags:expr) => {
        wrapper! { $fr, $run, [re, ed, re, re, re], mode, value, code,
        re: &[$t], ed: &[$t], mode: u8, value: &mut [$t], code: &mut [u8] }
        wrapper! { $dp, $run, [fd, l, d, rho, v], PRESSURE, value, code,
        fd: &[$t], l: &[$t], d: &[$t], rho: &[$t], v: &[$t], value: &mut [$t], code: &mut [u8] }
        /// # Safety
        /// The caller must ensure that NEON is available.
        #[target_feature(enable = "neon")]
        unsafe fn $run(input: [&[$t]; 5], mode: u8, value: &mut [$t], code: &mut [u8]) {
            let (zero, inf) = (arch::$set(0.0), arch::$set(<$t>::INFINITY));
            let mut chunks = input.map(|x| x.chunks_exact($n));
            let mut done = 0;
            for (value, code) in value.chunks_exact_mut($n).zip(code.chunks_exact_mut($n)) {
                let [Some(a), Some(b), Some(c), Some(d), Some(e)] =
                    chunks.each_mut().map(Iterator::next)
                else {
                    break;
                };
                let [a, b, c, d, e] = [a, b, c, d, e].map(|chunk| {
                    // SAFETY: each exact chunk contains a full vector of readable elements.
                    unsafe { arch::$load(chunk.as_ptr()) }
                });
                // NEON absolute value clears the sign bit, including for NaNs.
                let finite = |x| arch::$lt(arch::$abs(x), inf);
                let positive = |x| arch::$and(finite(x), arch::$gt(x, zero));
                let (valid, result) = if mode == PRESSURE {
                    let mut valid = arch::$and(finite(e), arch::$ge(e, zero));
                    for x in [a, b, c, d] {
                        valid = arch::$and(valid, positive(x));
                    }
                    let result = arch::$div(arch::$mul(a, b), c);
                    let result = arch::$mul(arch::$mul(arch::$mul(result, d), e), e);
                    (valid, arch::$div(result, arch::$set(2.0)))
                } else {
                    let valid = arch::$and(positive(a), arch::$and(finite(b), arch::$ge(b, zero)));
                    let laminar = if mode == MODE_LAMINAR {
                        arch::$ge(zero, zero)
                    } else {
                        arch::$lt(a, arch::$set(2040.0))
                    };
                    let lam = arch::$div(arch::$set(64.0), a);
                    let blasius = mode == MODE_BLASIUS;
                    let valid = if blasius {
                        valid
                    } else {
                        arch::$and(valid, laminar)
                    };
                    let result = if blasius {
                        let turbulent = arch::$div(arch::$set(0.3164), arch::$sqrt(arch::$sqrt(a)));
                        arch::$blend(laminar, lam, turbulent)
                    } else {
                        lam
                    };
                    (valid, result)
                };
                let accepted = arch::$and(valid, positive(result));
                // SAFETY: the output chunk contains a full vector of initialized elements.
                let previous = unsafe { arch::$load(value.as_ptr()) };
                // SAFETY: the output chunk contains a full vector of writable elements.
                unsafe {
                    arch::$store(value.as_mut_ptr(), arch::$blend(accepted, result, previous))
                };
                for (flag, code) in ($flags)(accepted).into_iter().zip(code) {
                    *code = if flag != 0 { OK } else { SCALAR };
                }
                done += $n;
            }
            let [a, b, c, d, e] = input.map(|x| x.get(done..).unwrap_or_default());
            let (value, code) = (
                value.get_mut(done..).unwrap_or_default(),
                code.get_mut(done..).unwrap_or_default(),
            );
            if mode == PRESSURE {
                kernel::darcy_weisbach_lanes(a, b, c, d, e, value, code);
            } else {
                kernel::friction_lanes(a, b, mode, value, code);
            }
        }
    };
}
kernels! { f64, 2, run_f64, friction_lanes_f64, darcy_weisbach_lanes_f64,
vdupq_n_f64, vld1q_f64, vst1q_f64, vcgtq_f64, vcgeq_f64, vcltq_f64, vandq_u64,
vabsq_f64, vbslq_f64, vdivq_f64, vmulq_f64, vsqrtq_f64,
|m| [arch::vgetq_lane_u64::<0>(m), arch::vgetq_lane_u64::<1>(m)] }
kernels! { f32, 4, run_f32, friction_lanes_f32, darcy_weisbach_lanes_f32,
vdupq_n_f32, vld1q_f32, vst1q_f32, vcgtq_f32, vcgeq_f32, vcltq_f32, vandq_u32,
vabsq_f32, vbslq_f32, vdivq_f32, vmulq_f32, vsqrtq_f32,
|m| [arch::vgetq_lane_u32::<0>(m), arch::vgetq_lane_u32::<1>(m),
     arch::vgetq_lane_u32::<2>(m), arch::vgetq_lane_u32::<3>(m)] }
#[cfg(test)]
mod tests {
    #[cfg(not(feature = "std"))]
    extern crate std;
    use super::*;
    use std::{vec, vec::Vec};
    macro_rules! parity {
        ($test:ident, $t:ty, $bits:ty, $fr:ident, $dp:ident) => {
            #[test]
            fn $test() {
                let mut seed = 0x1234_5678_9abc_def0_u64;
                let mut inputs: [Vec<$t>; 5] = core::array::from_fn(|_| Vec::new());
                let t = <$t as crate::Float>::from_f64(2040.0).to_bits();
                let special = [
                    -0.0,
                    0.0,
                    -1.0,
                    <$t>::NEG_INFINITY,
                    <$t>::from_bits(1),
                    <$t>::MAX,
                    <$t>::NAN,
                    <$t>::INFINITY,
                ];
                let special = [
                    special.as_slice(),
                    &[<$t>::from_bits(t - 1), 2040.0, <$t>::from_bits(t + 1), 1.0],
                ]
                .concat();
                for (column, input) in inputs.iter_mut().enumerate() {
                    for i in 0..100_000 {
                        seed ^= seed << 13;
                        seed ^= seed >> 7;
                        seed ^= seed << 17;
                        let raw = seed.to_le_bytes();
                        let bits = <$bits>::from_le_bytes(core::array::from_fn(|j| raw[j]));
                        let x = if i % 2 == 0 {
                            <$t>::from_bits(bits)
                        } else {
                            let raw = u32::from_le_bytes(raw[..4].try_into().unwrap());
                            let fraction = f64::from(raw) / f64::from(u32::MAX);
                            <$t as crate::Float>::from_f64(1.0 + fraction * 99_999_999.0)
                        };
                        input.push(if i < special.len() * special.len() {
                            special[(i / special.len() + i * column) % special.len()]
                        } else {
                            x
                        });
                    }
                }
                let [re, ed, d, rho, v] = &inputs;
                // Replay the full random corpus, then short chunks covering specials and tails.
                for width in [100_000, 1, 2, 3, 4, 5, 6, 7, 8, 9] {
                    let limit = if width == 100_000 { 100_000 } else { 512 };
                    for offset in (0..limit).step_by(width) {
                        let end = (offset + width).min(limit);
                        let [re, ed, d, rho, v] = [re, ed, d, rho, v].map(|x| &x[offset..end]);
                        let n = end - offset;
                        let (mut a, mut b) = (vec![-7.0; n], vec![-7.0; n]);
                        let (mut ac, mut bc) = (vec![99; n], vec![99; n]);
                        for mode in [MODE_LAMINAR, MODE_BLASIUS, kernel::MODE_OTHER] {
                            kernel::friction_lanes(re, ed, mode, &mut a, &mut ac);
                            // SAFETY: this module requires NEON; all inputs are valid slices.
                            unsafe { $fr(re, ed, mode, &mut b, &mut bc) };
                            assert_eq!(ac, bc);
                            assert!(a.iter().zip(&b).all(|(x, y)| x.to_bits() == y.to_bits()));
                        }
                        kernel::darcy_weisbach_lanes(re, ed, d, rho, v, &mut a, &mut ac);
                        // SAFETY: this module requires NEON; all inputs are valid slices.
                        unsafe { $dp(re, ed, d, rho, v, &mut b, &mut bc) };
                        assert_eq!(ac, bc);
                        assert!(a.iter().zip(&b).all(|(x, y)| x.to_bits() == y.to_bits()));
                    }
                }
            }
        };
    }
    parity! { parity_f64, f64, u64, friction_lanes_f64, darcy_weisbach_lanes_f64 }
    parity! { parity_f32, f32, u32, friction_lanes_f32, darcy_weisbach_lanes_f32 }
}
