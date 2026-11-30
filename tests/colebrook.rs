//! `colebrook` against every fixture row (routes O, X and P; see `tests/common/mod.rs`), and the
//! residual of the Colebrook equation at the computed value.

mod common;

use ricemath_fluid_friction::colebrook::colebrook;

#[test]
fn colebrook_replays_the_f64_fixtures() {
    let report = common::replay::<f64, _>("colebrook", colebrook);
    assert_eq!(report.rows, 278);
    eprintln!("colebrook f64: {report:?}");
}

#[test]
fn colebrook_replays_the_f32_fixtures() {
    let report = common::replay::<f32, _>("colebrook", colebrook);
    assert_eq!(report.rows, 276);
    eprintln!("colebrook f32: {report:?}");
}

/// Route P: the residual `r = y + 2 log10(ed/3.7 + 2.51 y / re)`, `y = 1/sqrt(fd)`, computed in
/// f64 at the value of the function, is at most `2 * k * eps * y` (k of the fixture row).
#[test]
fn residual_of_the_equation_is_small() {
    let rows = common::read_friction("friction.tsv");
    let mut checked = 0;
    for row in rows.iter().filter(|r| r.function == "colebrook") {
        let (re, ed) = (row.re.unwrap(), row.ed.unwrap());
        let fd = colebrook(re, ed).unwrap();
        let y = 1.0 / libm::sqrt(fd);
        let r = y + 2.0 * libm::log10(ed / 3.7 + 2.51 * y / re);
        assert!(
            r.abs() <= 2.0 * row.k * f64::EPSILON * y,
            "re = {re}, ed = {ed}: residual {r:e}"
        );
        checked += 1;
    }
    assert_eq!(checked, 278);
}
