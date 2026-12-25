//! Checks for the optional uncertainty header in the C release and its page section.
use std::path::{Path, PathBuf};
use std::process::Command;

#[path = "tool_present/mod.rs"]
mod tool_present;
use tool_present::tool_present;

fn root() -> PathBuf {
    Path::new(env!("CARGO_MANIFEST_DIR")).to_path_buf()
}

fn read(relative: &str) -> String {
    std::fs::read_to_string(root().join(relative)).expect("file is readable")
}

fn target_dir() -> PathBuf {
    std::env::var_os("CARGO_TARGET_DIR").map_or_else(|| root().join("target"), PathBuf::from)
}

// Given the release workflow, when read, then both headers are staged, listed and compiled.
#[test]
fn workflow_packages_both_headers() {
    let text = read(".github/workflows/c-release.yml");
    for required in [
        "LIB_HEADER: ricemath_fluid_friction.h\n",
        "LIB_HEADER_UNCERTAIN: ricemath_fluid_friction_uncertain.h\n",
        "capi/include/\"$LIB_HEADER\" capi/include/\"$LIB_HEADER_UNCERTAIN\"",
        "grep -q \"include/$LIB_HEADER_UNCERTAIN\" listing.txt",
        "capi/examples/measured.c",
        "capi/tests/uncertain_headers.cpp",
    ] {
        assert!(text.contains(required), "missing: {required}");
    }
    assert!(!text.contains("cargo publish"));
}

// Given the C page, when read, then the plain part is first and the propagation form is last.
#[test]
fn page_orders_plain_then_uncertainty_then_arrays() {
    let text = read("docs/c-api.md");
    let at = |needle: &str| {
        text.find(needle)
            .unwrap_or_else(|| panic!("missing {needle}"))
    };
    let section = at("\n## Numbers with an uncertainty\n");
    assert_eq!(
        text.matches("\n## Numbers with an uncertainty\n").count(),
        1
    );
    for plain in [
        "\n## Install\n",
        "\n## Errors\n",
        "\n## Number types\n",
        "\n### Example program\n",
    ] {
        assert!(at(plain) < section, "{plain} must come first");
    }
    let arrays = at("\n### Lower-level form: arrays\n");
    assert!(section < arrays);
    assert!(!text[section + 10..arrays].contains("\n## "));
    let tail = &text[arrays + 10..];
    assert!(
        !tail.contains("\n### "),
        "the array form is the last subsection"
    );
    for word in [
        "near_limit",
        "unavailable",
        "std_dev",
        "row-major",
        "exact input",
        "out_grad",
    ] {
        assert!(text[section..].contains(word), "missing {word}");
    }
}

// Given the page example, when compiled against the packaged headers and run, then the measured
// value equals the plain value and the note is read for the warning input.
#[test]
#[cfg(all(unix, not(target_env = "musl")))]
fn page_example_compiles_and_reads_note() {
    if !tool_present("cc", "--version") {
        return;
    }
    let text = read("docs/c-api.md");
    let marker = "<!-- measured example, compiled by tests/c_release_uncertain.rs -->\n```c\n";
    let start = text.find(marker).expect("example marker") + marker.len();
    let code = &text[start..start + text[start..].find("\n```").expect("fence end")];
    let lib = ["release", "debug"]
        .iter()
        .map(|p| {
            target_dir()
                .join(p)
                .join("libricemath_fluid_friction_capi.a")
        })
        .find(|p| p.exists());
    let Some(lib) = lib else {
        use std::io::Write;
        let _ = writeln!(
            std::io::stderr(),
            "static library not built; compile step skipped"
        );
        return;
    };
    let stage = target_dir().join("c-release-uncertain");
    let include = stage.join("include");
    std::fs::create_dir_all(&include).expect("stage dir");
    for header in [
        "ricemath_fluid_friction.h",
        "ricemath_fluid_friction_uncertain.h",
    ] {
        std::fs::copy(
            root().join("capi/include").join(header),
            include.join(header),
        )
        .expect("header copy");
    }
    let source = stage.join("example.c");
    std::fs::write(&source, code).expect("write example");
    let exe = stage.join("example");
    let cc = Command::new("cc")
        .args(["-std=c99", "-Wall", "-Wextra", "-Werror", "-pedantic", "-I"])
        .arg(&include)
        .arg(&source)
        .arg(&lib)
        .args(["-ldl", "-lpthread", "-lm", "-o"])
        .arg(&exe)
        .output()
        .expect("cc runs");
    assert!(
        cc.status.success(),
        "{}",
        String::from_utf8_lossy(&cc.stderr)
    );
    let run = Command::new(&exe).output().expect("example runs");
    assert!(run.status.success());
    let out = String::from_utf8_lossy(&run.stdout).to_string();
    let lines: Vec<&str> = out.lines().collect();
    assert_eq!(lines.len(), 2, "{out}");
    for line in &lines {
        let words: Vec<&str> = line.split_whitespace().collect();
        assert_eq!(
            words[1], words[3],
            "plain and measured value differ: {line}"
        );
    }
    assert!(!lines[0].contains("note:"), "{}", lines[0]);
    assert!(lines[1].ends_with("note: near_limit"), "{}", lines[1]);
}
