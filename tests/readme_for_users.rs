//! Checks that README.md, the crates.io page of the crate, is written for Rust users.

const README: &str = include_str!("../README.md");

fn heading_position(heading: &str) -> Option<usize> {
    README.lines().position(|line| line == heading)
}

// Given the head, when README.md is read, then the first line is the crate name.
#[test]
fn first_line_is_the_crate_name() {
    assert_eq!(README.lines().next(), Some("# ricemath-fluid-friction"));
}

// Given the head, when README.md is read, then a plain description comes before the first section.
#[test]
fn description_comes_before_the_first_section() {
    let intro = README
        .split("\n## ")
        .next()
        .unwrap_or_default()
        .lines()
        .skip(1)
        .find(|line| !line.trim().is_empty())
        .unwrap_or_default();
    assert!(intro.starts_with("This crate calculates"), "{intro}");
}

// Given the head, when README.md is read, then Install, Example and Citations come in this order.
#[test]
fn main_headings_are_in_order() {
    let install = heading_position("## Install");
    let example = heading_position("## Example");
    let citations = heading_position("## Citations and licence");
    assert!(install.is_some() && example.is_some() && citations.is_some());
    assert!(install < example && example < citations);
    let other = heading_position("## Other languages");
    if other.is_some() {
        assert!(example < other && other < citations);
    }
}

// Given the head, when the Install section is read, then it has the cargo add command.
#[test]
fn install_has_cargo_add() {
    let install = README
        .split("\n## Install\n")
        .nth(1)
        .and_then(|rest| rest.split("\n## ").next())
        .unwrap_or_default();
    assert!(install.contains("cargo add ricemath-fluid-friction"));
    assert!(install.contains("ricemath-fluid-friction = \"0.1\""));
}

// Given the head, when README.md is searched, then it has no text about the work on the repository.
#[test]
fn no_factory_text() {
    for text in [
        "factory-progress",
        "Factory progress",
        "dev-0",
        "Commits main..",
        "owner",
        "Nothing is published",
        "publish = false",
        "path/to/",
        "ready for the",
    ] {
        assert!(!README.contains(text), "README contains {text:?}");
    }
}

// Given the head, when Other languages is read, then each language has a header, a status and a link.
#[test]
fn each_language_has_header_status_and_link() {
    let other = README
        .split("\n## Other languages\n")
        .nth(1)
        .and_then(|rest| rest.split("\n## ").next())
        .unwrap_or_default();
    let languages = [
        ("### Python", "docs/python.md"),
        ("### C", "docs/c-api.md"),
        ("### WebAssembly and JavaScript", "docs/wasm.md"),
        ("### Go", "docs/go.md"),
        ("### Perl", "docs/perl.md"),
        ("### Excel (Office add-in)", "docs/excel.md"),
        ("### Excel (XLL add-in)", "docs/excel-xll.md"),
        ("### MATLAB and Octave", "docs/matlab.md"),
    ];
    let headers: Vec<_> = other.lines().filter(|l| l.starts_with("### ")).collect();
    let expected: Vec<_> = languages.iter().map(|(header, _)| *header).collect();
    assert_eq!(headers, expected);
    for (section, (header, doc)) in other.split("\n### ").skip(1).zip(languages) {
        let status = section
            .lines()
            .find_map(|line| line.strip_prefix("Status: "))
            .unwrap_or_default();
        assert!(
            ["complete, not yet published.", "partial."].contains(&status),
            "{header}: {status:?}"
        );
        assert!(section.contains(&format!("]({doc})")), "{header}");
    }
}
