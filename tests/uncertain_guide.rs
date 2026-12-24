//! scratch
use ricemath_fluid_friction::uncertain::Measured;
use ricemath_fluid_friction::{colebrook, colebrook_u};
#[test]
fn s() {
    let re = Measured::new(1e5_f64, 1e3).unwrap();
    let ed = Measured::new(1e-4_f64, 1e-5).unwrap();
    println!("A {}", colebrook(1e5, 1e-4).unwrap());
    println!("B {}", colebrook_u(re, ed).unwrap());
    let ed2 = Measured::new(1e-4_f64, 0.0).unwrap();
    println!("C {}", colebrook_u(re, ed2).unwrap());
    let ed3 = Measured::new(3.65_f64, 0.05).unwrap();
    println!("D {:?}", colebrook_u(re, ed3));
    let bad = Measured::new(1e5_f64, -1.0);
    println!("E {:?}", bad);
}
