//! Builds the C99 harness `measured.c` against the static library and runs it: both precisions,
//! reference replay, notes, errors that keep outputs, and four threads.
use std::path::{Path, PathBuf};
use std::process::Command;

#[allow(dead_code)]
#[path = "tool_present/mod.rs"]
mod tool_present;
use tool_present::tool_present;

fn root() -> PathBuf {
    Path::new(env!("CARGO_MANIFEST_DIR")).join("..")
}

fn target_dir() -> PathBuf {
    std::env::var_os("CARGO_TARGET_DIR").map_or_else(|| root().join("target"), PathBuf::from)
}

#[test]
#[cfg(all(unix, not(target_env = "musl")))]
fn c99_measured_harness_passes() {
    let lib = ["release", "debug"]
        .iter()
        .map(|p| {
            target_dir()
                .join(p)
                .join("libricemath_fluid_friction_capi.a")
        })
        .find(|p| p.exists());
    let lib = lib.expect(
        "build the static library first: cargo build --release -p ricemath-fluid-friction-capi",
    );
    if !tool_present("cc", "--version") {
        return;
    }
    let out = target_dir().join("capi-test-measured");
    let cc = Command::new("cc")
        .args(["-std=c99", "-Wall", "-Wextra", "-Werror", "-pedantic", "-I"])
        .arg(root().join("capi/include"))
        .arg("-I")
        .arg(root().join("capi/tests"))
        .arg(root().join("capi/tests/measured.c"))
        .arg(&lib)
        .args(["-ldl", "-lpthread", "-lm", "-o"])
        .arg(&out)
        .output()
        .expect("cc runs");
    assert!(
        cc.status.success(),
        "{}",
        String::from_utf8_lossy(&cc.stderr)
    );
    let run = Command::new(&out)
        .arg(root().join("tests/data/uncertain_reference.tsv"))
        .output()
        .expect("harness runs");
    assert!(
        run.status.success(),
        "{}",
        String::from_utf8_lossy(&run.stdout)
    );
}

#[test]
#[cfg(unix)]
fn generated_files_are_current() {
    if !tool_present("python3", "--version") {
        return;
    }
    let st = Command::new("python3")
        .arg(root().join("tools/capi/gen_measured.py"))
        .arg("--check")
        .status()
        .expect("python3 runs");
    assert!(st.success());
}
