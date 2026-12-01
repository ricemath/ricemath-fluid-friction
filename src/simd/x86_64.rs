//! AVX2 lane operations in scalar evaluation order; rejected values remain untouched.
use crate::batch::kernel::{self, MODE_BLASIUS, MODE_LAMINAR, OK, SCALAR};
use core::arch::x86_64 as arch;
const PRESSURE: u8 = 3;
macro_rules! wrapper {
    ($name:ident, $run:ident, $input:expr, $mode:expr, $value:ident, $code:ident, $($arg:ident: $ty:ty),+) => {
        /// # Safety
        /// The caller must ensure that AVX2 is available.
        #[target_feature(enable = "avx2")]
        pub(super) unsafe fn $name($($arg: $ty),+) {
            // SAFETY: the caller guarantees AVX2; all arguments are bounded slices.
            unsafe { $run($input, $mode, $value, $code) };
        }
    };
}
macro_rules! kernels {
    ($t:ty, $n:expr, $run:ident, $fr:ident, $dp:ident, $set:ident, $load:ident, $store:ident,
     $cmp:ident, $and:ident, $andnot:ident, $blend:ident, $div:ident,
     $mul:ident, $sqrt:ident, $mask:ident) => {
        wrapper! { $fr, $run, [re, ed, re, re, re], mode, value, code,
        re: &[$t], ed: &[$t], mode: u8, value: &mut [$t], code: &mut [u8] }
        wrapper! { $dp, $run, [fd, l, d, rho, v], PRESSURE, value, code,
        fd: &[$t], l: &[$t], d: &[$t], rho: &[$t], v: &[$t], value: &mut [$t], code: &mut [u8] }
        /// # Safety
        /// The caller must ensure that AVX2 is available.
        #[target_feature(enable = "avx2")]
        unsafe fn $run(input: [&[$t]; 5], mode: u8, value: &mut [$t], code: &mut [u8]) {
            let (zero, inf, sign) = (
                arch::$set(0.0),
                arch::$set(<$t>::INFINITY),
                arch::$set(-0.0),
            );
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
                let finite = |x| arch::$cmp::<{ arch::_CMP_LT_OQ }>(arch::$andnot(sign, x), inf);
                let positive =
                    |x| arch::$and(finite(x), arch::$cmp::<{ arch::_CMP_GT_OQ }>(x, zero));
                let (valid, result) = if mode == PRESSURE {
                    let mut valid =
                        arch::$and(finite(e), arch::$cmp::<{ arch::_CMP_GE_OQ }>(e, zero));
                    for x in [a, b, c, d] {
                        valid = arch::$and(valid, positive(x));
                    }
                    let result = arch::$div(arch::$mul(a, b), c);
                    let result = arch::$mul(arch::$mul(arch::$mul(result, d), e), e);
                    let result = arch::$div(result, arch::$set(2.0));
                    (valid, result)
                } else {
                    let valid = arch::$and(
                        positive(a),
                        arch::$and(finite(b), arch::$cmp::<{ arch::_CMP_GE_OQ }>(b, zero)),
                    );
                    let laminar = if mode == MODE_LAMINAR {
                        arch::$cmp::<{ arch::_CMP_EQ_OQ }>(zero, zero)
                    } else {
                        arch::$cmp::<{ arch::_CMP_LT_OQ }>(a, arch::$set(2040.0))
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
                        arch::$blend(turbulent, lam, laminar)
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
                    arch::$store(value.as_mut_ptr(), arch::$blend(previous, result, accepted))
                };
                let bits = arch::$mask(accepted);
                for (lane, code) in code.iter_mut().enumerate() {
                    *code = if bits & (1 << lane) != 0 { OK } else { SCALAR };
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
kernels! { f64, 4, run_f64, friction_lanes_f64, darcy_weisbach_lanes_f64,
_mm256_set1_pd, _mm256_loadu_pd, _mm256_storeu_pd, _mm256_cmp_pd, _mm256_and_pd, _mm256_andnot_pd,
_mm256_blendv_pd, _mm256_div_pd, _mm256_mul_pd, _mm256_sqrt_pd, _mm256_movemask_pd }
kernels! { f32, 8, run_f32, friction_lanes_f32, darcy_weisbach_lanes_f32,
_mm256_set1_ps, _mm256_loadu_ps, _mm256_storeu_ps, _mm256_cmp_ps, _mm256_and_ps, _mm256_andnot_ps,
_mm256_blendv_ps, _mm256_div_ps, _mm256_mul_ps, _mm256_sqrt_ps, _mm256_movemask_ps }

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
                if !std::is_x86_feature_detected!("avx2") {
                    std::println!("SKIPPED: no avx2");
                    return;
                }
                let mut seed = 0x1234_5678_9abc_def0_u64;
                let mut inputs: [Vec<$t>; 5] = core::array::from_fn(|_| Vec::new());
                let special = [
                    -0.0,
                    <$t>::from_bits(1),
                    <$t>::MAX,
                    <$t>::NAN,
                    <$t>::INFINITY,
                    <$t>::from_bits(<$t as crate::Float>::from_f64(2040.0).to_bits() - 1),
                    2040.0,
                    <$t>::from_bits(<$t as crate::Float>::from_f64(2040.0).to_bits() + 1),
                    1.0,
                ];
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
                            <$t as crate::Float>::from_f64(
                                1.0 + f64::from(u32::from_le_bytes([
                                    raw[0], raw[1], raw[2], raw[3],
                                ])) / f64::from(u32::MAX)
                                    * 99_999_999.0,
                            )
                        };
                        input.push(if i < special.len() * special.len() {
                            special[(i / special.len() + i * column) % special.len()]
                        } else {
                            x
                        });
                    }
                }
                let [re, ed, d, rho, v] = &inputs;
                for width in 1..=17 {
                    for offset in (0..100_000).step_by(width) {
                        let end = (offset + width).min(100_000);
                        let [re, ed, d, rho, v] = [re, ed, d, rho, v].map(|x| &x[offset..end]);
                        let n = end - offset;
                        let (mut a, mut b) = (vec![-7.0; n], vec![-7.0; n]);
                        let (mut ac, mut bc) = (vec![99; n], vec![99; n]);
                        for mode in [MODE_LAMINAR, MODE_BLASIUS, kernel::MODE_OTHER] {
                            kernel::friction_lanes(&re[..n], &ed[..n], mode, &mut a, &mut ac);
                            // SAFETY: AVX2 was detected above; all inputs are valid slices.
                            unsafe { $fr(&re[..n], &ed[..n], mode, &mut b, &mut bc) };
                            assert_eq!(ac, bc);
                            assert!(a.iter().zip(&b).all(|(x, y)| x.to_bits() == y.to_bits()));
                        }
                        kernel::darcy_weisbach_lanes(
                            &re[..n],
                            &ed[..n],
                            &d[..n],
                            &rho[..n],
                            &v[..n],
                            &mut a,
                            &mut ac,
                        );
                        // SAFETY: AVX2 was detected above; all inputs are valid slices.
                        unsafe {
                            $dp(
                                &re[..n],
                                &ed[..n],
                                &d[..n],
                                &rho[..n],
                                &v[..n],
                                &mut b,
                                &mut bc,
                            )
                        };
                        assert_eq!(ac, bc);
                        assert!(a.iter().zip(&b).all(|(x, y)| x.to_bits() == y.to_bits()));
                    }
                }
            }
        };
    }
    parity!(
        parity_f64,
        f64,
        u64,
        friction_lanes_f64,
        darcy_weisbach_lanes_f64
    );
    parity!(
        parity_f32,
        f32,
        u32,
        friction_lanes_f32,
        darcy_weisbach_lanes_f32
    );
}
