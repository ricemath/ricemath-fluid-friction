//! Coverage check `tools/check_xll_uncertain.py`: runs it on temporary copies of the header and of
//! excel-xll/ and checks the exit status and the printed names.
use std::fs;
use std::path::PathBuf;
use std::process::Command;

const HDR: &str = "int32_t rm_friction_alpha_u(a);\nint32_t rm_friction_alpha_f32_u(a);\n\
int32_t rm_friction_beta_propagate(a);\nint32_t rm_friction_beta_propagate_f32(a);\n";

fn scratch(tag: &str, xll_src: &str) -> (PathBuf, PathBuf) {
    let d = std::env::temp_dir().join(format!("xllcov_{}_{tag}", std::process::id()));
    let _ = fs::remove_dir_all(&d);
    fs::create_dir_all(d.join("xll")).unwrap();
    fs::write(d.join("h.h"), HDR).unwrap();
    fs::write(d.join("xll/a.c"), xll_src).unwrap();
    (d.join("h.h"), d.join("xll"))
}

#[allow(dead_code)]
#[path = "tool_present/mod.rs"]
mod tool_present;
use tool_present::tool_present;

fn run(h: &PathBuf, x: &PathBuf, extra: &[&str]) -> (bool, String) {
    let root = env!("CARGO_MANIFEST_DIR");
    let o = Command::new("python3")
        .arg(format!("{root}/tools/check_xll_uncertain.py"))
        .arg("--header")
        .arg(h)
        .arg("--xll")
        .arg(x)
        .args(extra)
        .output()
        .expect("python3 runs");
    (
        o.status.success(),
        String::from_utf8_lossy(&o.stdout).into_owned(),
    )
}

#[test]
fn a_missing_form_is_reported() {
    if !tool_present("python3", "--version") {
        return;
    }
    let (h, x) = scratch("miss", "XLL_EXPORT r ff_alpha_u(double a);\n");
    let (ok, out) = run(&h, &x, &[]);
    assert!(!ok);
    assert_eq!(out.trim(), "beta");
}

#[test]
fn the_f32_form_counts_with_its_f64_form() {
    if !tool_present("python3", "--version") {
        return;
    }
    let (h, x) = scratch(
        "f32",
        "XLL_EXPORT r ff_alpha_u(double a);\nr ff_beta_u(double b);\n",
    );
    let (ok, out) = run(&h, &x, &[]);
    assert!(ok, "{out}");
    assert_eq!(out, "");
}

#[test]
fn an_exception_needs_a_real_reason() {
    if !tool_present("python3", "--version") {
        return;
    }
    let (h, x) = scratch("exc", "r ff_alpha_u(double a);\n");
    for reason in ["", "Not written yet"] {
        let arg = format!("beta={reason}");
        let (ok, out) = run(&h, &x, &["--exception", &arg]);
        assert!(!ok);
        assert!(out.contains("beta"));
    }
    let (ok, _) = run(
        &h,
        &x,
        &["--exception", "beta=helper without a numeric result"],
    );
    assert!(ok);
}

#[test]
fn the_real_tree_has_only_second_half_forms_missing() {
    if !tool_present("python3", "--version") {
        return;
    }
    // Only the second half may still be missing; a later task adds it and the gate check.
    let later = ["annular_laminar_product", "rectangular_laminar_product"];
    let root = PathBuf::from(env!("CARGO_MANIFEST_DIR"));
    let (ok, out) = run(
        &root.join("capi/include/ricemath_fluid_friction_uncertain.h"),
        &root.join("excel-xll"),
        &[],
    );
    assert!(
        ok || out.lines().all(|l| later.contains(&l)),
        "missing: {out}"
    );
}
