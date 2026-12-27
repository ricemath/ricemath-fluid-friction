//! Linux only: the shared library has a SONAME of its short name, and a program linked with the
//! full path of the file records only that short name.
#![cfg(all(test, target_os = "linux"))]

use std::path::{Path, PathBuf};
use std::process::Command;

const CRATE: &str = "ricemath-fluid-friction-capi";
const SHORT: &str = "libricemath_fluid_friction_capi.so";

fn target_dir() -> PathBuf {
    match std::env::var_os("CARGO_TARGET_DIR") {
        Some(dir) => PathBuf::from(dir),
        None => Path::new(env!("CARGO_MANIFEST_DIR")).join("../target"),
    }
}

// Starts `cargo build` itself, so that an old file in target/ is never read.
fn build_shared_library() -> PathBuf {
    let status = Command::new(env!("CARGO"))
        .args(["build", "--offline", "-p", CRATE])
        .status()
        .expect("cargo build starts");
    assert!(status.success(), "cargo build -p {CRATE} failed");
    let path = target_dir().join("debug").join(SHORT);
    assert!(path.is_file(), "missing {}", path.display());
    path
}

fn readelf_dynamic(path: &Path) -> String {
    let out = Command::new("readelf")
        .arg("-d")
        .arg(path)
        .output()
        .expect("readelf runs");
    assert!(out.status.success(), "readelf -d {} failed", path.display());
    String::from_utf8_lossy(&out.stdout).into_owned()
}

fn bracketed(line: &str, marker: &str) -> Option<String> {
    let rest = line.split(marker).nth(1)?;
    let start = rest.find('[')? + 1;
    let end = rest.find(']')?;
    Some(rest[start..end].to_owned())
}

// Given a Linux build of the shared library, when it is read, then its SONAME is lib<name>.so.
#[test]
fn soname_is_the_short_name() {
    let lib = build_shared_library();
    let text = readelf_dynamic(&lib);
    let soname: Vec<String> = text
        .lines()
        .filter_map(|l| bracketed(l, "Library soname:"))
        .collect();
    assert_eq!(soname, vec![SHORT.to_owned()], "{text}");
}

// Given a program linked with the full path of the library, when its NEEDED list is read,
// then the library is listed by its short name only.
#[test]
fn program_needs_the_short_name() {
    let lib = build_shared_library();
    let dir = target_dir().join("soname-test");
    std::fs::create_dir_all(&dir).expect("test folder");
    let source = dir.join("main.c");
    std::fs::write(&source, "int main(void) { return 0; }\n").expect("write source");
    let program = dir.join("linked-by-full-path");
    let status = Command::new("cc")
        .arg(&source)
        .arg(&lib)
        .arg("-Wl,--no-as-needed")
        .arg("-o")
        .arg(&program)
        .status()
        .expect("cc runs");
    assert!(status.success(), "link with the full path failed");
    let text = readelf_dynamic(&program);
    let needed: Vec<String> = text
        .lines()
        .filter_map(|l| bracketed(l, "Shared library:"))
        .collect();
    assert!(needed.contains(&SHORT.to_owned()), "{text}");
    assert!(
        needed.iter().all(|n| !n.contains('/')),
        "a NEEDED entry holds a folder: {needed:?}"
    );
}
