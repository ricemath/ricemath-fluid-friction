//! Runs the self-test of `tools/gate_scope.py`: the rules for each language must hold on `tools/gate.sh`.
use std::path::Path;
use std::process::Command;

#[test]
fn gate_scope_self_test_passes() {
    let root = Path::new(env!("CARGO_MANIFEST_DIR"));
    let script = root.join("tools/gate_scope.py");
    if !script.exists() {
        eprintln!("skip: tools/gate_scope.py is not in this package (crate package has no tools/)");
        return;
    }
    let python = match Command::new("python3").arg("--version").output() {
        Ok(out) if out.status.success() => "python3",
        _ => {
            eprintln!("skip: python3 is not installed");
            return;
        }
    };
    let out = Command::new(python)
        .args(["-I"])
        .arg(&script)
        .arg("--self-test")
        .current_dir(root)
        .output()
        .expect("run gate_scope.py --self-test");
    let text = String::from_utf8_lossy(&out.stdout);
    assert!(out.status.success(), "gate_scope self-test failed:\n{text}");
    assert!(
        text.contains("gate_scope self-test: ok"),
        "unexpected output:\n{text}"
    );
}

#[test]
fn merge_without_review_base_uses_whole_gate() {
    let root = Path::new(env!("CARGO_MANIFEST_DIR"));
    let script = root.join("tools/gate_scope.py");
    if !script.exists() {
        return;
    }
    // Given no review base, when invoked for a merge, then the whole gate is selected.
    let out = Command::new("python3")
        .arg("-I")
        .arg(script)
        .arg("target/gate-scope-unused.sh")
        .env_remove("SKYBUILD_REVIEW_BASE")
        .current_dir(root)
        .output()
        .expect("run gate_scope.py without a review base");
    assert_eq!(out.status.code(), Some(3));
    assert_eq!(out.stdout.len(), 0);
}
