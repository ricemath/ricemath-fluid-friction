//! AVX2 lane operations in scalar evaluation order; rejected values remain untouched.
use core::arch::x86_64::*;
use crate::batch::kernel::{self, MODE_BLASIUS, MODE_LAMINAR, MODE_OTHER, OK, SCALAR};

macro_rules! kernels {
    ($t:ty, $n:expr, $fr:ident, $dp:ident, $set:ident, $load:ident, $store:ident,
     $cmp:ident, $and:ident, $andnot:ident, $or:ident, $blend:ident, $div:ident,
     $mul:ident, $sqrt:ident, $mask:ident) => {
        /// # Safety
        /// The caller must ensure that AVX2 is available.
        #[target_feature(enable = "avx2")]
        pub(super) unsafe fn $fr(re: &[$t], ed: &[$t], mode: u8, value: &mut [$t], code: &mut [u8]) {
            let zero = $set(0.0);
            let inf = $set(<$t>::INFINITY);
            let sign = $set(-0.0);
            let mut done = 0;
            let lanes = re.chunks_exact($n).zip(ed.chunks_exact($n))
                .zip(value.chunks_exact_mut($n).zip(code.chunks_exact_mut($n)));
            for ((re, ed), (value, code)) in lanes {
                // SAFETY: each chunk contains exactly one full vector of readable elements.
                let r = unsafe { $load(re.as_ptr()) };
                // SAFETY: each chunk contains exactly one full vector of readable elements.
                let e = unsafe { $load(ed.as_ptr()) };
                let positive = $cmp::<_CMP_GT_OQ>(r, zero);
                let finite = $cmp::<_CMP_LT_OQ>($andnot(sign, r), inf);
                let valid = $and($and(positive, finite), $and(
                    $cmp::<_CMP_GE_OQ>(e, zero), $cmp::<_CMP_LT_OQ>($andnot(sign, e), inf)));
                let laminar = if mode == MODE_LAMINAR { $cmp::<_CMP_EQ_OQ>(zero, zero) }
                    else { $cmp::<_CMP_LT_OQ>(r, $set(2040.0)) };
                let value_mask = if mode == MODE_BLASIUS { valid } else { $and(valid, laminar) };
                let lam = $div($set(64.0), r);
                let result = if mode == MODE_BLASIUS {
                    $blend($div($set(0.3164), $sqrt($sqrt(r))), lam, laminar)
                } else { lam };
                let accepted = $and(value_mask, $and($cmp::<_CMP_GT_OQ>(result, zero),
                    $cmp::<_CMP_LT_OQ>($andnot(sign, result), inf)));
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
            kernel::friction_lanes(re.get(done..).unwrap_or_default(), ed.get(done..).unwrap_or_default(),
                mode, value.get_mut(done..).unwrap_or_default(), code.get_mut(done..).unwrap_or_default());
        }
        /// # Safety
        /// The caller must ensure that AVX2 is available.
        #[target_feature(enable = "avx2")]
        pub(super) unsafe fn $dp(fd: &[$t], l: &[$t], d: &[$t], rho: &[$t], v: &[$t], value: &mut [$t], code: &mut [u8]) {
            let zero = $set(0.0);
            let inf = $set(<$t>::INFINITY);
            let sign = $set(-0.0);
            let mut done = 0;
            let lanes = fd.chunks_exact($n).zip(l.chunks_exact($n)).zip(d.chunks_exact($n))
                .zip(rho.chunks_exact($n)).zip(v.chunks_exact($n))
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
                let result = $div($mul($mul($mul($div($mul(f, length), diameter), density), velocity), velocity), $set(2.0));
                let accepted = $and(valid, $and($cmp::<_CMP_GT_OQ>(result, zero),
                    $cmp::<_CMP_LT_OQ>($andnot(sign, result), inf)));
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
            kernel::darcy_weisbach_lanes(fd.get(done..).unwrap_or_default(), l.get(done..).unwrap_or_default(),
                d.get(done..).unwrap_or_default(), rho.get(done..).unwrap_or_default(), v.get(done..).unwrap_or_default(),
                value.get_mut(done..).unwrap_or_default(), code.get_mut(done..).unwrap_or_default());
        }
    };
}
kernels!(f64, 4, friction_lanes_f64, darcy_weisbach_lanes_f64, _mm256_set1_pd,
    _mm256_loadu_pd, _mm256_storeu_pd, _mm256_cmp_pd, _mm256_and_pd, _mm256_andnot_pd,
    _mm256_or_pd, _mm256_blendv_pd, _mm256_div_pd, _mm256_mul_pd, _mm256_sqrt_pd, _mm256_movemask_pd);
kernels!(f32, 8, friction_lanes_f32, darcy_weisbach_lanes_f32, _mm256_set1_ps,
    _mm256_loadu_ps, _mm256_storeu_ps, _mm256_cmp_ps, _mm256_and_ps, _mm256_andnot_ps,
    _mm256_or_ps, _mm256_blendv_ps, _mm256_div_ps, _mm256_mul_ps, _mm256_sqrt_ps, _mm256_movemask_ps);
