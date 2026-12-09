//! The float trait of the crate: the operations that the correlations need, for `f32` and `f64`.
//!
//! Design point F1 (`PLAN.md`): the trait is sealed, so only `f32` and `f64` implement it.
//! Every function that is not exact in IEEE 754 arithmetic (`sqrt`, `cbrt`, `ln`, `ln_1p`,
//! `log10`, `exp`, `powf`) goes through the crate `libm`, so a function gives the same bits on
//! every platform.

use core::fmt::{Debug, Display};
use core::ops::{Add, Div, Mul, Neg, Sub};

mod private {
    pub trait Sealed: Sized {
        fn friction_lanes(input: [&[Self]; 2], mode: u8, value: &mut [Self], code: &mut [u8]);
        fn darcy_weisbach_lanes(input: [&[Self]; 5], value: &mut [Self], code: &mut [u8]);
    }
    macro_rules! seal {
        ($t:ty, $fr:ident, $dp:ident) => {
            impl Sealed for $t {
                fn friction_lanes(x: [&[Self]; 2], m: u8, y: &mut [Self], c: &mut [u8]) {
                    let [re, ed] = x;
                    #[cfg(feature = "simd")]
                    crate::simd::$fr(re, ed, m, y, c);
                    #[cfg(not(feature = "simd"))]
                    crate::batch::kernel::friction_lanes(re, ed, m, y, c);
                }
                fn darcy_weisbach_lanes(input: [&[Self]; 5], value: &mut [Self], code: &mut [u8]) {
                    let [fd, l, d, rho, v] = input;
                    #[cfg(feature = "simd")]
                    crate::simd::$dp(fd, l, d, rho, v, value, code);
                    #[cfg(not(feature = "simd"))]
                    crate::batch::kernel::darcy_weisbach_lanes(fd, l, d, rho, v, value, code);
                }
            }
        };
    }
    seal!(f64, friction_lanes_f64, darcy_weisbach_lanes_f64);
    seal!(f32, friction_lanes_f32, darcy_weisbach_lanes_f32);
}

/// A binary floating-point type that the functions accept: `f32` or `f64`.
///
/// The trait is sealed: other crates cannot implement it.
pub trait Float:
    Copy
    + Debug
    + Display
    + PartialOrd
    + Add<Output = Self>
    + Sub<Output = Self>
    + Mul<Output = Self>
    + Div<Output = Self>
    + Neg<Output = Self>
    + private::Sealed
{
    /// 0.
    const ZERO: Self;
    /// 1.
    const ONE: Self;
    /// The machine epsilon (the distance from 1 to the next larger value).
    const EPSILON: Self;
    /// The number of significand bits, the hidden bit included (24 or 53).
    const MANTISSA_DIGITS: u32;

    /// The value nearest to `v`.
    #[must_use]
    fn from_f64(v: f64) -> Self;
    /// The value as `f64` (exact).
    fn to_f64(self) -> f64;
    /// The absolute value.
    #[must_use]
    fn abs(self) -> Self;
    /// The square root (libm).
    #[must_use]
    fn sqrt(self) -> Self;
    /// The cube root (libm).
    #[must_use]
    fn cbrt(self) -> Self;
    /// The natural logarithm (libm).
    #[must_use]
    fn ln(self) -> Self;
    /// `ln(1 + self)`, exact also for small `self` (libm).
    #[must_use]
    fn ln_1p(self) -> Self;
    /// The base-10 logarithm (libm).
    #[must_use]
    fn log10(self) -> Self;
    /// `e` raised to the power `self` (libm).
    #[must_use]
    fn exp(self) -> Self;
    /// `self` raised to the power `e` (libm).
    #[must_use]
    fn powf(self, e: Self) -> Self;
    /// True for NaN.
    fn is_nan(self) -> bool;
    /// True when the value is neither infinite nor NaN.
    fn is_finite(self) -> bool;
}

// Encode round-to-nearest, ties-to-even directly so narrowing needs no lossy cast.
// The significand includes its hidden bit; the discarded bits determine rounding.
fn narrow(v: f64) -> f32 {
    let bits = v.to_bits();
    let [_, _, _, _, a, b, c, d] = bits.to_le_bytes();
    let high = u32::from_le_bytes([a, b, c, d]);
    let sign = high & 0x8000_0000;
    let exponent = (high >> 20) & 0x7ff;
    let fraction = bits & 0x000f_ffff_ffff_ffff;
    if exponent == 0x7ff {
        let payload = if fraction == 0 {
            0
        } else {
            // Preserve the leading payload bits and quiet signaling NaNs.
            let [low, _, _, _, _, _, _, _] = (bits >> 29).to_le_bytes();
            ((high & 0x000f_ffff) << 3) | u32::from(low & 7) | 0x0040_0000
        };
        return f32::from_bits(sign | 0x7f80_0000 | payload);
    }
    if exponent > 1150 {
        return f32::from_bits(sign | 0x7f80_0000);
    }
    if exponent < 873 {
        return f32::from_bits(sign);
    }
    let shift = if exponent < 897 { 926 - exponent } else { 29 };
    let significand = fraction | (1 << 52);
    let retained = significand >> shift;
    let discarded = significand & ((1 << shift) - 1);
    let halfway = 1 << (shift - 1);
    let round_up = discarded > halfway || (discarded == halfway && retained & 1 != 0);
    let rounded = retained + u64::from(round_up);
    let [a, b, c, d, _, _, _, _] = rounded.to_le_bytes();
    let rounded = u32::from_le_bytes([a, b, c, d]);
    let biased = exponent.saturating_sub(897) << 23;
    f32::from_bits(sign | (biased + rounded))
}

macro_rules! impl_float {
    ($t:ty, $bits:ty, $from:path, $to:path, $sqrt:path, $cbrt:path, $ln:path, $ln1p:path, $log10:path, $exp:path, $pow:path) => {
        impl Float for $t {
            const ZERO: Self = 0.0;
            const ONE: Self = 1.0;
            const EPSILON: Self = <$t>::EPSILON;
            const MANTISSA_DIGITS: u32 = <$t>::MANTISSA_DIGITS;

            #[inline]
            fn from_f64(v: f64) -> Self {
                $from(v)
            }
            #[inline]
            fn to_f64(self) -> f64 {
                $to(self)
            }
            #[inline]
            fn abs(self) -> Self {
                <$t>::from_bits(self.to_bits() & !(1 << (<$bits>::BITS - 1)))
            }
            #[inline]
            fn sqrt(self) -> Self {
                $sqrt(self)
            }
            #[inline]
            fn cbrt(self) -> Self {
                $cbrt(self)
            }
            #[inline]
            fn ln(self) -> Self {
                $ln(self)
            }
            #[inline]
            fn ln_1p(self) -> Self {
                $ln1p(self)
            }
            #[inline]
            fn log10(self) -> Self {
                $log10(self)
            }
            #[inline]
            fn exp(self) -> Self {
                $exp(self)
            }
            #[inline]
            fn powf(self, e: Self) -> Self {
                $pow(self, e)
            }
            #[inline]
            fn is_nan(self) -> bool {
                <$t>::is_nan(self)
            }
            #[inline]
            fn is_finite(self) -> bool {
                <$t>::is_finite(self)
            }
        }
    };
}

impl_float!(
    f32,
    u32,
    narrow,
    f64::from,
    libm::sqrtf,
    libm::cbrtf,
    libm::logf,
    libm::log1pf,
    libm::log10f,
    libm::expf,
    libm::powf
);
impl_float!(
    f64,
    u64,
    core::convert::identity,
    core::convert::identity,
    libm::sqrt,
    libm::cbrt,
    libm::log,
    libm::log1p,
    libm::log10,
    libm::exp,
    libm::pow
);

#[cfg(test)]
mod tests {
    use super::Float;

    #[test]
    fn libm_functions_are_used() {
        assert_eq!(Float::sqrt(4.0_f64), 2.0);
        assert_eq!(Float::cbrt(27.0_f32), 3.0);
        assert_eq!(Float::powf(2.0_f32, 10.0), 1024.0);
        assert_eq!(Float::log10(1000.0_f64), 3.0);
        assert_eq!(Float::ln(1.0_f64), 0.0);
        assert_eq!(Float::exp(0.0_f32), 1.0);
        assert_eq!(Float::ln_1p(0.0_f64), 0.0);
        assert_eq!(Float::abs(-0.0_f64).to_bits(), 0);
        assert_eq!(Float::abs(-2.5_f32), 2.5);
    }

    #[test]
    fn narrowing_rounds_ties_and_preserves_special_values() {
        for exponent in 0..255_u32 {
            for fraction in [0, 1, 0x003f_ffff, 0x007f_fffe] {
                let bits = (exponent << 23) | fraction;
                let lo = f64::from(f32::from_bits(bits));
                let hi = f64::from(f32::from_bits(bits + 1));
                let mid = lo.midpoint(hi);
                let even = bits + (bits & 1);
                for (input, expected) in [
                    (lo, bits),
                    (f64::from_bits(mid.to_bits() - 1), bits),
                    (mid, even),
                    (f64::from_bits(mid.to_bits() + 1), bits + 1),
                    (hi, bits + 1),
                ] {
                    assert_eq!(<f32 as Float>::from_f64(input).to_bits(), expected);
                    assert_eq!(
                        <f32 as Float>::from_f64(-input).to_bits(),
                        expected | 0x8000_0000
                    );
                }
            }
        }
        for value in [0.0_f32, -0.0, f32::INFINITY, f32::NEG_INFINITY] {
            assert_eq!(
                <f32 as Float>::from_f64(f64::from(value)).to_bits(),
                value.to_bits()
            );
        }
        for bits in [0x7ff0_0000_0000_0001, 0xfff8_1234_5678_9abc] {
            assert!(<f32 as Float>::from_f64(f64::from_bits(bits)).is_nan());
        }
        assert_eq!(<f32 as Float>::from_f64(f64::MAX), f32::INFINITY);
        assert_eq!(<f32 as Float>::from_f64(-f64::MAX), f32::NEG_INFINITY);
        assert_eq!(<f32 as Float>::from_f64(f64::MIN_POSITIVE).to_bits(), 0);
    }

    #[test]
    fn narrowing_keeps_the_quiet_bit_of_a_nan() {
        // The f64 quiet bit lands on f32 bit 22, the same bit as the quiet mask: the default
        // quiet NaN must stay the default quiet NaN (an XOR would clear it and give infinity).
        for (input, expected) in [
            (f64::NAN, f32::NAN.to_bits()),
            (-f64::NAN, (-f32::NAN).to_bits()),
            (f64::from_bits(0x7ff8_0000_2000_0000), 0x7fc0_0001),
        ] {
            assert_eq!(<f32 as Float>::from_f64(input).to_bits(), expected);
        }
    }

    #[test]
    fn conversions_and_flags() {
        assert_eq!(<f32 as Float>::from_f64(0.1), 0.1_f32);
        assert_eq!(Float::to_f64(0.5_f32), 0.5);
        assert!(Float::is_nan(f64::NAN));
        assert!(!Float::is_finite(f32::INFINITY));
        assert_eq!(<f64 as Float>::MANTISSA_DIGITS, 53);
    }
}
