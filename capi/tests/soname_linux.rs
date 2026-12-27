//! Linux only: the shared library has a SONAME of its short name, and a program linked with the
//! full path of the file records only that short name.
#![cfg(all(test, target_os = "linux"))]

use std::io;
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

fn failed(what: &str) -> io::Error {
    io::Error::other(what.to_owned())
}

// Starts `cargo build` itself, so that an old file in target/ is never read.
fn build_shared_library() -> io::Result<PathBuf> {
    let status = Command::new(env!("CARGO"))
        .args(["build", "--offline", "-p", CRATE])
        .status()?;
    if !status.success() {
        return Err(failed("cargo build of the C library failed"));
    }
    let path = target_dir().join("debug").join(SHORT);
    if !path.is_file() {
        return Err(failed(&format!("missing {}", path.display())));
    }
    Ok(path)
}

fn readelf_dynamic(path: &Path) -> io::Result<String> {
    let out = Command::new("readelf").arg("-d").arg(path).output()?;
    if !out.status.success() {
        return Err(failed(&format!("readelf -d {} failed", path.display())));
    }
    Ok(String::from_utf8_lossy(&out.stdout).into_owned())
}

fn bracketed(line: &str, marker: &str) -> Option<String> {
    let rest = line.split(marker).nth(1)?;
    let start = rest.find('[')? + 1;
    let end = rest.find(']')?;
    Some(rest[start..end].to_owned())
}

// Given a Linux build of the shared library, when it is read, then its SONAME is lib<name>.so.
#[test]
fn soname_is_the_short_name() -> io::Result<()> {
    let lib = build_shared_library()?;
    let text = readelf_dynamic(&lib)?;
    let soname: Vec<String> = text
        .lines()
        .filter_map(|l| bracketed(l, "Library soname:"))
        .collect();
    assert_eq!(soname, vec![SHORT.to_owned()], "{text}");
    Ok(())
}

// Given a program linked with the full path of the library, when its NEEDED list is read,
// then the library is listed by its short name only.
#[test]
fn program_needs_the_short_name() -> io::Result<()> {
    let lib = build_shared_library()?;
    let dir = target_dir().join("soname-test");
    std::fs::create_dir_all(&dir)?;
    let source = dir.join("main.c");
    std::fs::write(&source, "int main(void) { return 0; }\n")?;
    let program = dir.join("linked-by-full-path");
    let status = Command::new("cc")
        .arg(&source)
        .arg("-Wl,--no-as-needed")
        .arg(&lib)
        .arg("-o")
        .arg(&program)
        .status()?;
    if !status.success() {
        return Err(failed("link with the full path failed"));
    }
    let text = readelf_dynamic(&program)?;
    let needed: Vec<String> = text
        .lines()
        .filter_map(|l| bracketed(l, "Shared library:"))
        .collect();
    assert!(needed.contains(&SHORT.to_owned()), "{text}");
    assert!(
        needed.iter().all(|n| !n.contains('/')),
        "a NEEDED entry holds a folder: {needed:?}"
    );
    Ok(())
}
