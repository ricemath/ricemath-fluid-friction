//! Given / When / Then tests for the Go uncertainty coverage check, the gate wiring and the
//! user page `docs/go.md`. They use `std` only and never change the real `go/` directory.

use std::fs;
use std::path::{Path, PathBuf};
use std::process::Command;

#[path = "tool_present/mod.rs"]
mod tool_present;
use tool_present::tool_present;

fn root() -> PathBuf {
    PathBuf::from(env!("CARGO_MANIFEST_DIR"))
}

fn checker(header_dir: &Path, go_dir: &Path) -> (Option<i32>, String) {
    let out = Command::new("python3")
        .arg("-I")
        .arg(root().join("tools/check_go_uncertain_coverage.py"))
        .arg(header_dir)
        .arg(go_dir)
        .output()
        .expect("python3 runs");
    (
        out.status.code(),
        String::from_utf8_lossy(&out.stdout).into_owned(),
    )
}

/// Scenario: removed form fails the coverage test.
#[test]
fn removed_form_fails_the_coverage_test() {
    if !tool_present("python3", "--version") {
        return;
    }
    // Given a temporary copy of go/ with one uncertainty form removed
    let tmp = std::env::temp_dir().join(format!("go_uncertain_gate_{}", std::process::id()));
    let _ = fs::remove_dir_all(&tmp);
    fs::create_dir_all(&tmp).expect("temp dir");
    for entry in fs::read_dir(root().join("go")).expect("go dir") {
        let path = entry.expect("entry").path();
        if path.extension().is_some_and(|e| e == "go") {
            let text = fs::read_to_string(&path).expect("read");
            let text = text.replace("HaalandU", "HaalandUx");
            fs::write(tmp.join(path.file_name().expect("name")), text).expect("write");
        }
    }
    let header_dir = root().join("capi/include");
    // When the checker runs on the copy and the real C header
    let (code, out) = checker(&header_dir, &tmp);
    let (real_code, real_out) = checker(&header_dir, &root().join("go"));
    let _ = fs::remove_dir_all(&tmp);
    // Then it exits 1 and prints the name of that function
    assert_eq!(code, Some(1), "output: {out}");
    assert_eq!(out.lines().collect::<Vec<_>>(), ["haaland"]);
    assert_eq!(real_code, Some(0), "real go/ output: {real_out}");
}

/// Scenario: gate runs the coverage test.
#[test]
fn gate_runs_the_coverage_test() {
    // Given the text of tools/gate.sh
    let gate = fs::read_to_string(root().join("tools/gate.sh")).expect("gate.sh");
    // When the test examines the gate steps
    let line = gate
        .lines()
        .find(|l| l.contains("check_go_uncertain_coverage.py") && !l.contains("test_check"))
        .expect("gate runs the checker");
    // Then the gate runs the checker and does not ignore its exit code
    assert!(!line.contains("||"), "exit code ignored: {line}");
    assert!(!line.contains('|'), "pipe may hide the exit code: {line}");
    assert!(!line.trim_start().starts_with('#'));
    assert!(
        gate.lines()
            .any(|l| l.contains("tools/test_check_go_uncertain_coverage.py"))
    );
    assert!(
        gate.contains("set -e") || gate.contains("set -euo"),
        "gate must stop on error"
    );
}

fn page_and_names() -> (String, Vec<String>) {
    let page = fs::read_to_string(root().join("docs/go.md")).expect("docs/go.md");
    let out = Command::new("python3")
        .args(["-I", "-c"])
        .arg(
            "import sys;sys.path.insert(0,'tools');import check_go_uncertain_coverage as c;\
             print('\\n'.join(c.go_name(n) for n in sorted(c.c_functions(c.ROOT/'capi/include'))))",
        )
        .current_dir(root())
        .output()
        .expect("python3 runs");
    assert!(out.status.success());
    let names = String::from_utf8_lossy(&out.stdout)
        .lines()
        .map(str::to_owned)
        .collect();
    (page, names)
}

/// Scenario: user page names each function.
#[test]
fn user_page_names_each_function() {
    if !tool_present("python3", "--version") {
        return;
    }
    // Given the C header list and docs/go.md
    let (page, names) = page_and_names();
    assert!(names.len() >= 40);
    // When the test compares them
    let missing: Vec<_> = names
        .iter()
        .filter(|n| {
            !page.contains(&format!("`{n}U`")) || !page.contains(&format!("`{n}Propagate`"))
        })
        .collect();
    // Then each function with a Go uncertainty form is named on the page
    assert!(missing.is_empty(), "not on the page: {missing:?}");
}

/// Scenario: page examples run.
#[test]
fn page_examples_run() {
    if !tool_present("go", "version") {
        return;
    }
    // Given the plain and the uncertainty example of docs/go.md (marked in
    // go/uncertain_example_test.go) and the page text check in go/uncertain_docs_test.go
    // When they compile and run offline with the local package
    let out = Command::new("go")
        .args([
            "test",
            "-count=1",
            "-run",
            "TestDocsGoUncertaintySection|ExampleColebrookU",
        ])
        .arg("./")
        .current_dir(root().join("go"))
        .env("GOPROXY", "off")
        .output();
    let Ok(out) = out else {
        use std::io::Write;
        let _ = writeln!(std::io::stderr(), "go not installed: skipped");
        return;
    };
    // Then both exit 0 and print the results that the page shows
    assert!(
        out.status.success(),
        "{}{}",
        String::from_utf8_lossy(&out.stdout),
        String::from_utf8_lossy(&out.stderr)
    );
}
