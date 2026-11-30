//! Checks of the fixture files themselves: both types hold the same functions, every function
//! of the plan has rows, and every row with a value is finite and positive.

mod common;

const FUNCTIONS: [&str; 35] = [
    "laminar",
    "colebrook",
    "clamond",
    "blasius",
    "prandtl_von_karman_nikuradse",
    "von_karman",
    "moody",
    "alshul_1952",
    "wood_1966",
    "churchill_1973",
    "eck_1973",
    "jain_1976",
    "swamee_jain_1976",
    "churchill_1977",
    "chen_1979",
    "round_1980",
    "shacham_1980",
    "barr_1981",
    "zigrang_sylvester_1",
    "zigrang_sylvester_2",
    "haaland",
    "serghides_1",
    "serghides_2",
    "tsal_1989",
    "manadilli_1997",
    "romeo_2002",
    "sonnad_goudar_2006",
    "rao_kumar_2007",
    "buzzelli_2008",
    "avci_karagoz_2009",
    "papaevangelo_2010",
    "brkic_2011_1",
    "brkic_2011_2",
    "fang_2011",
    "friction_factor",
];

#[test]
fn both_files_hold_the_functions_of_the_plan() {
    for file in ["friction.tsv", "friction_f32.tsv"] {
        let rows = common::read_friction(file);
        let mut names: Vec<&str> = rows.iter().map(|r| r.function.as_str()).collect();
        names.dedup();
        let mut want = FUNCTIONS.to_vec();
        want.sort_unstable();
        names.sort_unstable();
        names.dedup();
        assert_eq!(names, want, "{file}");
        for r in &rows {
            if let Some(o) = r.o {
                assert!(o.is_finite() && o > 0.0, "{file}: {r:?}");
            }
            assert!(r.k >= 16.0, "{file}: {r:?}");
        }
    }
}

#[test]
fn pressure_files_have_rows() {
    assert_eq!(common::read_pressure::<f64>().len(), 129);
    assert_eq!(common::read_pressure::<f32>().len(), 129);
}
