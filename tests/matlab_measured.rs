//! Checks of the MATLAB measured-input layer that need no Octave run: the wiring and the page order.

use std::fs;

fn read(path: &str) -> String {
    fs::read_to_string(format!("{}/{path}", env!("CARGO_MANIFEST_DIR"))).expect("file readable")
}

#[test]
fn matlab_gateway_checks_structs_only_in_the_measured_path() {
    let core = read("matlab/src/mex_core.c");
    let numeric = core.find("evaluate(&bindings[i]").expect("numeric call");
    let check = core
        .find("has_struct(bindings[i].count")
        .expect("struct check");
    assert!(check < numeric);
    assert!(core.contains("ricemath:fluidfriction:near_limit"));
    assert!(core.contains("std_dev must be finite and at least 0"));
    assert!(core.contains("not a struct array"));
    assert!(read("matlab/generated/ricemath_fluidfriction_mex_table.h").contains("_propagate"));
}

#[test]
fn matlab_page_shows_plain_usage_before_measured_inputs() {
    let page = read("docs/matlab.md");
    let quick = page.find("## Quick start").expect("quick start");
    let measured = page.find("## Measured inputs").expect("measured section");
    assert!(quick < measured);
    assert!(!page[..measured].contains("std_dev"));
    let section = &page[measured..];
    assert!(section.contains("is unchanged"));
    assert!(section.contains("independent"));
    assert!(section.contains("gradient"));
    assert!(section.contains("near_limit"));
    assert!(section.contains("cannot be recognized"));
}
