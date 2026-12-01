//! AVX2 lane operations in scalar evaluation order; rejected values remain untouched.
use crate::batch::kernel::{self, MODE_BLASIUS, MODE_LAMINAR, OK, SCALAR};
use core::arch::x86_64::{
    _CMP_EQ_OQ, _CMP_GE_OQ, _CMP_GT_OQ, _CMP_LT_OQ, _mm256_and_pd, _mm256_and_ps, _mm256_andnot_pd,
    _mm256_andnot_ps, _mm256_blendv_pd, _mm256_blendv_ps, _mm256_cmp_pd, _mm256_cmp_ps,
    _mm256_div_pd, _mm256_div_ps, _mm256_loadu_pd, _mm256_loadu_ps, _mm256_movemask_pd,
    _mm256_movemask_ps, _mm256_mul_pd, _mm256_mul_ps, _mm256_set1_pd, _mm256_set1_ps,
    _mm256_sqrt_pd, _mm256_sqrt_ps, _mm256_storeu_pd, _mm256_storeu_ps,
};

macro_rules! kernels {
    ($t:ty, $n:expr, $fr:ident, $dp:ident, $set:ident, $load:ident, $store:ident,
     $cmp:ident, $and:ident, $andnot:ident, $blend:ident, $div:ident,
     $mul:ident, $sqrt:ident, $mask:ident) => {
        /// # Safety
        /// The caller must ensure that AVX2 is available.
        #[target_feature(enable = "avx2")]
        pub(super) unsafe fn $fr(
            re: &[$t],
            ed: &[$t],
            mode: u8,
            value: &mut [$t],
            code: &mut [u8],
        ) {
            let zero = $set(0.0);
            let inf = $set(<$t>::INFINITY);
            let sign = $set(-0.0);
            let mut done = 0;
            let lanes = re
                .chunks_exact($n)
                .zip(ed.chunks_exact($n))
                .zip(value.chunks_exact_mut($n).zip(code.chunks_exact_mut($n)));
            for ((re, ed), (value, code)) in lanes {
                // SAFETY: each chunk contains exactly one full vector of readable elements.
                let r = unsafe { $load(re.as_ptr()) };
                // SAFETY: each chunk contains exactly one full vector of readable elements.
                let e = unsafe { $load(ed.as_ptr()) };
                let positive = $cmp::<_CMP_GT_OQ>(r, zero);
                let finite = $cmp::<_CMP_LT_OQ>($andnot(sign, r), inf);
                let valid = $and(
                    $and(positive, finite),
                    $and(
                        $cmp::<_CMP_GE_OQ>(e, zero),
                        $cmp::<_CMP_LT_OQ>($andnot(sign, e), inf),
                    ),
                );
                let laminar = if mode == MODE_LAMINAR {
                    $cmp::<_CMP_EQ_OQ>(zero, zero)
                } else {
                    $cmp::<_CMP_LT_OQ>(r, $set(2040.0))
                };
                let value_mask = if mode == MODE_BLASIUS {
                    valid
                } else {
                    $and(valid, laminar)
                };
                let lam = $div($set(64.0), r);
                let result = if mode == MODE_BLASIUS {
                    $blend($div($set(0.3164), $sqrt($sqrt(r))), lam, laminar)
                } else {
                    lam
                };
                let accepted = $and(
                    value_mask,
                    $and(
                        $cmp::<_CMP_GT_OQ>(result, zero),
                        $cmp::<_CMP_LT_OQ>($andnot(sign, result), inf),
                    ),
                );
                // SAFETY: the output chunk contains one full vector of initialized elements.
                let previous = unsafe { $load(value.as_ptr()) };
                // SAFETY: the output chunk contains one full vector of writable elements.
                unsafe { $store(value.as_mut_ptr(), $blend(previous, result, accepted)) };
                let bits = $mask(accepted);
                for (lane, code) in code.iter_mut().enumerate() {
                    *code = if bits & (1 << lane) != 0 { OK } else { SCALAR };
                }
                done += $n;
            }
            kernel::friction_lanes(
                re.get(done..).unwrap_or_default(),
                ed.get(done..).unwrap_or_default(),
                mode,
                value.get_mut(done..).unwrap_or_default(),
                code.get_mut(done..).unwrap_or_default(),
            );
        }
        /// # Safety
        /// The caller must ensure that AVX2 is available.
        #[target_feature(enable = "avx2")]
        pub(super) unsafe fn $dp(
            fd: &[$t],
            l: &[$t],
            d: &[$t],
            rho: &[$t],
            v: &[$t],
            value: &mut [$t],
            code: &mut [u8],
        ) {
            let zero = $set(0.0);
            let inf = $set(<$t>::INFINITY);
            let sign = $set(-0.0);
            let mut done = 0;
            let lanes = fd
                .chunks_exact($n)
                .zip(l.chunks_exact($n))
                .zip(d.chunks_exact($n))
                .zip(rho.chunks_exact($n))
                .zip(v.chunks_exact($n))
                .zip(value.chunks_exact_mut($n).zip(code.chunks_exact_mut($n)));
            for (((((fd, l), d), rho), v), (value, code)) in lanes {
                // SAFETY: each chunk contains exactly one full vector of readable elements.
                let f = unsafe { $load(fd.as_ptr()) };
                // SAFETY: each chunk contains exactly one full vector of readable elements.
                let length = unsafe { $load(l.as_ptr()) };
                // SAFETY: each chunk contains exactly one full vector of readable elements.
                let diameter = unsafe { $load(d.as_ptr()) };
                // SAFETY: each chunk contains exactly one full vector of readable elements.
                let density = unsafe { $load(rho.as_ptr()) };
                // SAFETY: each chunk contains exactly one full vector of readable elements.
                let velocity = unsafe { $load(v.as_ptr()) };
                let mut valid = $cmp::<_CMP_GE_OQ>(velocity, zero);
                for x in [f, length, diameter, density, velocity] {
                    valid = $and(valid, $cmp::<_CMP_LT_OQ>($andnot(sign, x), inf));
                }
                for x in [f, length, diameter, density] {
                    valid = $and(valid, $cmp::<_CMP_GT_OQ>(x, zero));
                }
                let result = $div(
                    $mul(
                        $mul($mul($div($mul(f, length), diameter), density), velocity),
                        velocity,
                    ),
                    $set(2.0),
                );
                let accepted = $and(
                    valid,
                    $and(
                        $cmp::<_CMP_GT_OQ>(result, zero),
                        $cmp::<_CMP_LT_OQ>($andnot(sign, result), inf),
                    ),
                );
                // SAFETY: the output chunk contains one full vector of initialized elements.
                let previous = unsafe { $load(value.as_ptr()) };
                // SAFETY: the output chunk contains one full vector of writable elements.
                unsafe { $store(value.as_mut_ptr(), $blend(previous, result, accepted)) };
                let bits = $mask(accepted);
                for (lane, code) in code.iter_mut().enumerate() {
                    *code = if bits & (1 << lane) != 0 { OK } else { SCALAR };
                }
                done += $n;
            }
            kernel::darcy_weisbach_lanes(
                fd.get(done..).unwrap_or_default(),
                l.get(done..).unwrap_or_default(),
                d.get(done..).unwrap_or_default(),
                rho.get(done..).unwrap_or_default(),
                v.get(done..).unwrap_or_default(),
                value.get_mut(done..).unwrap_or_default(),
                code.get_mut(done..).unwrap_or_default(),
            );
        }
    };
}
kernels!(
    f64,
    4,
    friction_lanes_f64,
    darcy_weisbach_lanes_f64,
    _mm256_set1_pd,
    _mm256_loadu_pd,
    _mm256_storeu_pd,
    _mm256_cmp_pd,
    _mm256_and_pd,
    _mm256_andnot_pd,
    _mm256_blendv_pd,
    _mm256_div_pd,
    _mm256_mul_pd,
    _mm256_sqrt_pd,
    _mm256_movemask_pd
);
kernels!(
    f32,
    8,
    friction_lanes_f32,
    darcy_weisbach_lanes_f32,
    _mm256_set1_ps,
    _mm256_loadu_ps,
    _mm256_storeu_ps,
    _mm256_cmp_ps,
    _mm256_and_ps,
    _mm256_andnot_ps,
    _mm256_blendv_ps,
    _mm256_div_ps,
    _mm256_mul_ps,
    _mm256_sqrt_ps,
    _mm256_movemask_ps
);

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
                for n in (1..=17).chain([100_000]) {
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
