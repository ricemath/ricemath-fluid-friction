//! Given / When / Then tests for the excel-xll uncertainty coverage check, its gate step and
//! the user page `docs/excel-xll.md`. `std` only; the real `excel-xll/` is never changed.

use std::fs;
use std::path::PathBuf;
use std::process::Command;

#[allow(dead_code)]
#[path = "tool_present/mod.rs"]
mod tool_present;
use tool_present::tool_present;

fn root() -> PathBuf {
    PathBuf::from(env!("CARGO_MANIFEST_DIR"))
}

fn checker(xll_dir: &std::path::Path) -> (Option<i32>, String) {
    let out = Command::new("python3")
        .arg("-I")
        .arg(root().join("tools/check_xll_uncertain.py"))
        .arg("--xll")
        .arg(xll_dir)
        .current_dir(root())
        .output()
        .expect("python3 runs");
    (
        out.status.code(),
        String::from_utf8_lossy(&out.stdout).into_owned(),
    )
}

/// Scenario: the gate runs the coverage check.
#[test]
fn gate_runs_the_coverage_check_and_it_passes() {
    // Given the text of tools/gate.sh
    let gate = fs::read_to_string(root().join("tools/gate.sh")).expect("gate.sh");
    // When the test looks for the check step
    let line = gate
        .lines()
        .find(|l| l.contains("check_xll_uncertain.py"))
        .expect("gate runs the checker");
    // Then it does not hide the exit code, and the checker exits 0 on the real excel-xll/
    assert!(!line.contains("||") && !line.contains('|') && !line.trim_start().starts_with('#'));
    assert!(gate.contains("set -euo pipefail"));
    if !tool_present("python3", "--version") {
        return;
    }
    let (code, out) = checker(&root().join("excel-xll"));
    assert_eq!(code, Some(0), "missing: {out}");
}

/// Scenario: a removed form fails the gate step.
#[test]
fn removed_form_fails_the_check_step() {
    // Given a temporary copy of excel-xll/ with one _U form removed
    let tmp = std::env::temp_dir().join(format!("xll_uncertain_gate_{}", std::process::id()));
    let _ = fs::remove_dir_all(&tmp);
    fs::create_dir_all(&tmp).expect("temp dir");
    for entry in fs::read_dir(root().join("excel-xll/src")).expect("src dir") {
        let path = entry.expect("entry").path();
        if path.is_file() {
            let text = fs::read_to_string(&path).expect("read");
            let text = text.replace(
                "ff_annular_laminar_product_u",
                "ff_annular_laminar_product_x",
            );
            fs::write(tmp.join(path.file_name().expect("name")), text).expect("write");
        }
    }
    // When the check runs on the copy
    if !tool_present("python3", "--version") {
        let _ = fs::remove_dir_all(&tmp);
        return;
    }
    let (code, out) = checker(&tmp);
    let _ = fs::remove_dir_all(&tmp);
    // Then it exits with a status that is not 0 and prints the name
    assert_ne!(code, Some(0));
    assert_eq!(out.lines().collect::<Vec<_>>(), ["annular_laminar_product"]);
}

/// Scenario: the user page names each uncertain function.
#[test]
fn user_page_names_each_uncertain_function() {
    // Given the _U procedures in excel-xll/src/xll.c
    let xll = fs::read_to_string(root().join("excel-xll/src/xll.c")).expect("xll.c");
    let table = fs::read_to_string(root().join("excel-xll/src/udf_table.h")).expect("table");
    let page = fs::read_to_string(root().join("docs/excel-xll.md")).expect("page");
    // When the test reads the page
    // Then each explicit _U function is on it (the method rows are checked by the harness)
    for name in ["rectangular_laminar_product", "annular_laminar_product"] {
        assert!(
            xll.contains(&format!("ff_{name}_u(")),
            "{name} missing in xll.c"
        );
        assert!(table.contains(&format!("\"ff_{name}_u\"")));
        assert!(
            page.contains(&format!("`ff_{name}_u`")),
            "{name} not on page"
        );
        assert!(page.contains(&format!("`{}_U`", name.to_uppercase())));
    }
    // And the plain and the uncertainty example are shown (the harness checks the digits)
    assert!(page.contains("RECTANGULAR_LAMINAR_PRODUCT(A3) -> 62.1922245864"));
    assert!(page.contains("RECTANGULAR_LAMINAR_PRODUCT_U(A3,B3) -> 62.1922245864, 0.273306339035"));
}
