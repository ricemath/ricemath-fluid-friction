//! Safe per-type dispatch with the established architecture labels.
//!
//! Architecture paths share the safe lane implementation and its scalar operation order.
//! Labels describe dispatch selection; vectorization is left to the compiler.
use crate::batch::kernel;
#[cfg(all(target_arch = "aarch64", target_feature = "neon"))]
mod aarch64;
#[cfg(target_arch = "x86_64")]
mod x86_64;
fn vector_enabled() -> bool {
    #[cfg(all(any(target_arch = "x86_64", target_arch = "aarch64"), feature = "std"))]
    {
        static ENABLED: std::sync::OnceLock<bool> = std::sync::OnceLock::new();
        *ENABLED.get_or_init(|| {
            #[cfg(target_arch = "x86_64")]
            let supported =
                std::is_x86_feature_detected!("avx2") && std::is_x86_feature_detected!("fma");
            #[cfg(target_arch = "aarch64")]
            let supported = cfg!(target_feature = "neon");
            std::env::var("RICEMATH_FLUID_FRICTION_BATCH_KERNEL").as_deref() != Ok("scalar")
                && supported
        })
    }
    #[cfg(not(all(any(target_arch = "x86_64", target_arch = "aarch64"), feature = "std")))]
    {
        cfg!(any(
            all(target_arch = "x86_64", target_feature = "avx2"),
            all(target_arch = "aarch64", target_feature = "neon")
        ))
    }
}
pub(crate) fn kernel_name() -> &'static str {
    if vector_enabled() {
        if cfg!(target_arch = "aarch64") {
            "aarch64 neon"
        } else {
            "x86-64-v3 avx2"
        }
    } else {
        "scalar"
    }
}
macro_rules! dispatch {
    ($name:ident, $scalar:ident, $($arg:ident: $ty:ty),+) => {
        pub(crate) fn $name($($arg: $ty),+) {
            #[cfg(target_arch = "x86_64")]
            if vector_enabled() {
                x86_64::$name($($arg),+);
                return;
            }
            #[cfg(all(target_arch = "aarch64", target_feature = "neon"))]
            if vector_enabled() {
                aarch64::$name($($arg),+);
                return;
            }
            kernel::$scalar($($arg),+);
        }
    };
}
macro_rules! typed_dispatch {
    ($t:ty, $fr:ident, $dp:ident) => {
        dispatch! { $fr, friction_lanes, re: &[$t], ed: &[$t], mode: u8, value: &mut [$t], code: &mut [u8] }
        dispatch! { $dp, darcy_weisbach_lanes, fd: &[$t], l: &[$t], d: &[$t], rho: &[$t], v: &[$t], value: &mut [$t], code: &mut [u8] }
    };
}
typed_dispatch!(f64, friction_lanes_f64, darcy_weisbach_lanes_f64);
typed_dispatch!(f32, friction_lanes_f32, darcy_weisbach_lanes_f32);

#[cfg(all(test, feature = "std", target_arch = "x86_64"))]
mod tests {
    #[test]
    fn kernel_label_follows_detection_and_override() {
        // The documented rule of `batch_kernel`: AVX2 and FMA both detected, and no override.
        let avx2 = std::is_x86_feature_detected!("avx2");
        let fma = std::is_x86_feature_detected!("fma");
        let scalar =
            std::env::var("RICEMATH_FLUID_FRICTION_BATCH_KERNEL").as_deref() == Ok("scalar");
        let vector = avx2 && fma && !scalar;
        assert_eq!(super::vector_enabled(), vector);
        let expected = if vector { "x86-64-v3 avx2" } else { "scalar" };
        assert_eq!(super::kernel_name(), expected);
    }
}
