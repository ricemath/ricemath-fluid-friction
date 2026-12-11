//! Scratch probe.
use ricemath_fluid_friction::colebrook;
#[test]
fn dump() {
    let mut res = vec![];
    for k in -8..=300 {
        res.push(10f64.powf(f64::from(k)));
    }
    for k in 1..=8 {
        res.push(10f64.powf(f64::from(k) * 0.37));
    }
    let mut eds = vec![3.300_000_1, 3.31, 3.5, 3.6, 3.69, 3.699, 3.699_999_9];
    for k in 1..=15 {
        eds.push(3.7 * (1.0 - 10f64.powi(-k)));
    }
    for &re in &res {
        for &ed in &eds {
            let r = colebrook(re, ed);
            println!("D {re:e} {ed:e} {:?}", r.map(f64::to_bits));
        }
    }
}
