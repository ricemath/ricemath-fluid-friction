//! Checks of the Perl measured-input layer that need no Perl run: the wiring, the error classes and
//! the order of the usage page.

use std::fs;

fn read(path: &str) -> String {
    fs::read_to_string(format!("{}/{path}", env!("CARGO_MANIFEST_DIR"))).expect("file readable")
}

#[test]
fn perl_plain_path_inspects_records_only_for_references() {
    let module = read("perl/lib/Math/RiceMath/FluidFriction.pm");
    let check = module.find("has_reference(@_)").expect("reference check");
    let plain = module.find("->call( @_, \\$out )").expect("plain call");
    assert!(check < plain, "reference check comes before the plain call");
    assert!(module.contains("expects $count arguments"));
}

#[test]
fn perl_measured_layer_uses_the_c_propagate_functions() {
    let measured = read("perl/lib/Math/RiceMath/FluidFriction/Measured.pm");
    assert!(measured.contains("_propagate$suffix"));
    assert!(measured.contains("near_limit: input"));
    assert!(measured.contains("std_dev must be finite and not negative"));
    assert!(measured.contains("correlation between inputs would be lost"));
    assert!(measured.contains("no measured form"));
    let errors = read("perl/lib/Math/RiceMath/FluidFriction/Error.pm");
    for class in ["BadStdDev", "BadCorrelation", "Unavailable"] {
        assert!(errors.contains(class), "{class}");
    }
    assert!(read("perl/MANIFEST").contains("FluidFriction/Measured.pm"));
}

#[test]
fn perl_page_shows_plain_usage_before_measured_inputs() {
    let page = read("docs/perl.md");
    let quick = page.find("## Quick start").expect("quick start");
    let measured = page.find("## Measured inputs").expect("measured section");
    assert!(quick < measured);
    assert!(!page[..measured].contains("std_dev"));
    let section = &page[measured..];
    assert!(section.contains("plain call is unchanged"));
    assert!(section.contains("independent"));
    assert!(section.contains("gradient"));
    assert!(section.contains("colebrook( 1e5, 1e-4 )"));
}
