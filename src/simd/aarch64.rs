//! NEON lane operations in scalar evaluation order.
use crate::batch::kernel::{self, MODE_BLASIUS, MODE_LAMINAR};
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
                for width in 1..=9 {
                    for offset in (0..100_000).step_by(width) {
                        let end = (offset + width).min(100_000);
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
