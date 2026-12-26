//! Every function with a section in `docs/pages/functions.md` is in the validation report or in
//! `NOT_IN_REPORT` with a reason.

use std::collections::BTreeSet;
use std::fs;
use std::path::Path;

/// Functions with a section but no entry in `docs/validation-report.json`, each with its reason.
/// A name here that is also in the report is an error. Any open fault is written here with the
/// words "open fault" and its numbers; there is none now.
const NOT_IN_REPORT: &[(&str, &str)] = &[
    (
        "name",
        "Method::name returns the text name of a method; it has no reference rows, only a property test",
    ),
    (
        "pipe_pressure_drop",
        "composite record of existing functions; its parts are in the report, its own checks are the worked examples and bit-equality tests in tests/whole_task.rs",
    ),
];

/// A `_u` or `_propagate` function wraps its plain function; it has no reference rows of its own.
const WRAPPER_SUFFIXES: [&str; 2] = ["_u", "_propagate"];
const WRAPPER_REASON: &str =
    "wrapper of the plain function: uncertainty or propagation, no reference rows of its own";

fn read(path: &str) -> String {
    let path = Path::new(env!("CARGO_MANIFEST_DIR")).join(path);
    // A missing file gives an empty text, which the tests below reject.
    fs::read_to_string(&path).unwrap_or_default()
}

fn documented() -> BTreeSet<String> {
    let mut names = BTreeSet::new();
    let mut fenced = false;
    for line in read("docs/pages/functions.md").lines() {
        if line.starts_with("```") {
            fenced = !fenced;
        } else if !fenced {
            if let Some(name) = line.strip_prefix("### ") {
                names.insert(name.trim().to_owned());
            }
        }
    }
    names
}

fn in_report() -> BTreeSet<String> {
    read("docs/validation-report.json")
        .lines()
        .filter_map(|line| line.split_once("\"function\":\"")?.1.split_once('"'))
        .map(|(name, _)| name.to_owned())
        .collect()
}

fn is_wrapper(name: &str) -> bool {
    WRAPPER_SUFFIXES.iter().any(|s| name.ends_with(s))
}

fn uncovered(documented: &BTreeSet<String>, report: &BTreeSet<String>) -> Vec<String> {
    documented
        .iter()
        .filter(|n| !report.contains(*n) && !is_wrapper(n))
        .filter(|n| {
            !NOT_IN_REPORT
                .iter()
                .any(|(name, why)| name == n && !why.is_empty())
        })
        .cloned()
        .collect()
}

#[test]
fn every_documented_function_is_in_the_report_or_listed() {
    let (documented, report) = (documented(), in_report());
    assert!(!report.is_empty(), "report not read");
    assert!(documented.len() > 40, "functions.md sections not found");
    assert_eq!(uncovered(&documented, &report), Vec::<String>::new());
}

#[test]
fn a_listed_function_is_not_in_the_report() {
    let report = in_report();
    for (name, why) in NOT_IN_REPORT {
        assert!(!why.is_empty(), "{name}: reason missing");
        assert!(
            !report.contains(*name),
            "{name} is in the report and in NOT_IN_REPORT"
        );
    }
    assert!(WRAPPER_REASON.starts_with("wrapper"));
}

#[test]
fn a_missing_function_is_found() {
    let documented: BTreeSet<String> = ["alpha".to_owned()].into();
    assert_eq!(uncovered(&documented, &BTreeSet::new()), ["alpha"]);
    assert_eq!(uncovered(&documented, &documented), Vec::<String>::new());
}

#[test]
fn readmes_state_no_stale_entry_count() {
    for file in ["README.md", "python/README.md"] {
        assert!(!read(file).contains("has 36 entries"), "{file}");
    }
}
