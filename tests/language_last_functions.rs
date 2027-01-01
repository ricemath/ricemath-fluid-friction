//! Given the last scalar language gaps, when checked, then every entry has an API or reason.
use std::path::Path;
use std::process::Command;

#[test]
fn last_functions_have_coverage_and_shorter_lists() {
    let root = Path::new(env!("CARGO_MANIFEST_DIR"));
    if !root.join("tools/check_language_functions.py").is_file() {
        eprintln!("SKIPPED: language coverage tool is absent from the package");
        return;
    }
    let output = Command::new("python3")
        .args(["-I", "tools/check_language_functions.py"])
        .current_dir(root)
        .output()
        .unwrap();
    assert!(
        output.status.success(),
        "{}",
        String::from_utf8_lossy(&output.stderr)
    );
    for (language, functions) in [
        (
            "go",
            &[
                "method_count",
                "method_name",
                "pipe_pressure_drop",
                "status_input",
            ][..],
        ),
        ("java", &["pipe_pressure_drop"][..]),
        (
            "matlab",
            &["method_count", "method_name", "pipe_pressure_drop"][..],
        ),
        (
            "perl",
            &["method_count", "method_name", "pipe_pressure_drop"][..],
        ),
        ("r", &["pipe_pressure_drop"][..]),
    ] {
        let path = root.join(format!("tools/language_gaps/{language}.txt"));
        let gaps = std::fs::read_to_string(path).unwrap_or_default();
        for function in functions {
            assert!(
                !gaps.lines().any(|line| line == *function),
                "{language}: {function}"
            );
        }
    }
}
