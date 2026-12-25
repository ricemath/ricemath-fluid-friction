//! Fortran measured generics: the generated parts are current, the program fortran/test/measured.f90
//! passes against the C library and the reference table, and the user page follows the page standard.
//! The compile and run part is skipped when `gfortran` or the built C library is missing.

use std::path::{Path, PathBuf};
use std::process::Command;

fn root() -> PathBuf {
    PathBuf::from(env!("CARGO_MANIFEST_DIR"))
}

#[path = "tool_present/mod.rs"]
mod tool_present;

fn tool_exists(name: &str) -> bool {
    tool_present::tool_present(name, "--version")
}

#[test]
fn generated_parts_are_current() {
    if !tool_exists("python3") {
        return;
    }
    let st = Command::new("python3")
        .arg(root().join("tools/fortran/gen_measured.py"))
        .arg("--check")
        .status()
        .unwrap();
    assert!(st.success(), "run tools/fortran/gen_measured.py");
}

#[test]
fn measured_program_passes() {
    let r = root();
    let lib = r.join("target/release");
    let has_lib = lib.join("libricemath_fluid_friction_capi.so").exists()
        || lib.join("libricemath_fluid_friction_capi.a").exists();
    if !tool_exists("gfortran") || !has_lib {
        use std::io::Write;
        let _ = writeln!(
            std::io::stderr(),
            "skipped: gfortran or the built C library is missing"
        );
        return;
    }
    let out_dir = r.join("target/fortran-measured");
    std::fs::create_dir_all(&out_dir).unwrap();
    let exe = out_dir.join("measured");
    let build = Command::new("gfortran")
        .args(["-O1", "-g", "-fcheck=all", "-fbacktrace", "-J"])
        .arg(&out_dir)
        .arg("-o")
        .arg(&exe)
        .args([
            "fortran/src/ricemath_fluid_friction_c.f90",
            "fortran/src/ricemath_fluid_friction.f90",
            "fortran/test/measured_dispatch.f90",
            "fortran/test/measured.f90",
        ])
        .arg("-L")
        .arg(&lib)
        .arg("-lricemath_fluid_friction_capi")
        .current_dir(&r)
        .output()
        .unwrap();
    assert!(
        build.status.success(),
        "{}",
        String::from_utf8_lossy(&build.stderr)
    );
    let run = Command::new(&exe)
        .env("LD_LIBRARY_PATH", &lib)
        .env("RICEMATH_FIXTURES", r.join("tests/fixtures"))
        .current_dir(r.join("fortran"))
        .output()
        .unwrap();
    let text =
        String::from_utf8_lossy(&run.stdout).to_string() + &String::from_utf8_lossy(&run.stderr);
    assert!(run.status.success(), "{text}");
    assert!(text.contains("measured: all checks passed"), "{text}");
}

#[test]
fn page_has_plain_introduction_and_measured_section() {
    let page = std::fs::read_to_string(Path::new(&root()).join("fortran/README.md")).unwrap();
    let intro_start = page.find("## In plain words").unwrap();
    let section = page.find("## Measured inputs and uncertainty").unwrap();
    let intro_end = page[intro_start + 1..].find("\n## ").unwrap() + intro_start;
    let intro = &page[intro_start..intro_end];
    assert!(!intro.to_lowercase().contains("uncertain") && !intro.contains("standard deviation"));
    assert!(section > intro_end);
    let body = &page[section..];
    for needle in [
        "colebrook(1.0e5_c_double, 1.0e-4_c_double, f)",
        "measured(1.0e5_c_double, 100.0_c_double)",
        "note_text",
        "Plain calls do not change",
    ] {
        assert!(body.contains(needle), "{needle}");
    }
}
