//! Safe per-type dispatch to the scalar reference or AVX2 kernels.
use crate::batch::kernel;
#[cfg(target_arch = "x86_64")]
mod x86_64;

fn vector_enabled() -> bool {
    #[cfg(all(target_arch = "x86_64", feature = "std"))]
    {
        static ENABLED: std::sync::OnceLock<bool> = std::sync::OnceLock::new();
        *ENABLED.get_or_init(|| {
            std::env::var("RICEMATH_FLUID_FRICTION_BATCH_KERNEL").as_deref() != Ok("scalar")
                && std::is_x86_feature_detected!("avx2")
                && std::is_x86_feature_detected!("fma")
        })
    }
    #[cfg(not(all(target_arch = "x86_64", feature = "std")))]
    {
        cfg!(all(target_arch = "x86_64", target_feature = "avx2"))
    }
}

pub(crate) fn kernel_name() -> &'static str {
    if vector_enabled() {
        "x86-64-v3 avx2"
    } else {
        "scalar"
    }
}

macro_rules! dispatch {
    ($t:ty, $fr:ident, $dp:ident) => {
        pub(crate) fn $fr(re: &[$t], ed: &[$t], mode: u8, value: &mut [$t], code: &mut [u8]) {
            #[cfg(target_arch = "x86_64")]
            if vector_enabled() {
                // SAFETY: dispatch checked AVX2 support; kernels use bounded slice chunks.
                unsafe { x86_64::$fr(re, ed, mode, value, code) };
                return;
            }
            kernel::friction_lanes(re, ed, mode, value, code);
        }
        pub(crate) fn $dp(
            fd: &[$t],
            l: &[$t],
            d: &[$t],
            rho: &[$t],
            v: &[$t],
            value: &mut [$t],
            code: &mut [u8],
        ) {
            #[cfg(target_arch = "x86_64")]
            if vector_enabled() {
                // SAFETY: dispatch checked AVX2 support; kernels use bounded slice chunks.
                unsafe { x86_64::$dp(fd, l, d, rho, v, value, code) };
                return;
            }
            kernel::darcy_weisbach_lanes(fd, l, d, rho, v, value, code);
        }
    };
}
dispatch!(f64, friction_lanes_f64, darcy_weisbach_lanes_f64);
dispatch!(f32, friction_lanes_f32, darcy_weisbach_lanes_f32);
