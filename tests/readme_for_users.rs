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
        .find(|line| !line.trim().is_empty() && !line.starts_with("**Languages:**"))
        .unwrap_or_default();
    assert!(intro.starts_with("Water, oil and air"), "{intro}");
}

// Given the head, when README.md is read, then the sections come in the planned order.
#[test]
fn main_headings_are_in_order() {
    let names = [
        "## Install",
        "## Quick start",
        "## Functions",
        "## Errors",
        "## Number types",
        "## Accuracy",
        "## Sources",
        "## Release notes",
        "## Help",
    ];
    let places: Vec<_> = names.iter().map(|name| heading_position(name)).collect();
    assert!(places.iter().all(Option::is_some), "{places:?}");
    assert!(places.is_sorted(), "{places:?}");
    assert_eq!(heading_position("## Other languages"), None);
}

// Given the head, when README.md is read, then the Languages line comes before Install.
#[test]
fn languages_line_comes_before_install() {
    let languages = README.lines().position(|l| l.starts_with("**Languages:**"));
    assert!(languages.is_some() && languages < heading_position("## Install"));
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

// Given the head, when README.md is read, then it ends with the footer and has dated release notes.
#[test]
fn footer_and_release_notes_are_present() {
    assert!(README.contains("https://justanyone.com"));
    assert!(README.contains("Copyright (c) 2026 Kevin J. Rice"));
    assert!(README.contains("MIT licence"));
    assert!(README.trim_end().ends_with("<!-- user-page -->"));
    let notes = README
        .split("\n## Release notes\n")
        .nth(1)
        .and_then(|rest| rest.split("\n## ").next())
        .unwrap_or_default();
    let newest_first = [
        "### Unreleased",
        "### 0.1.1 - 2026-12-08",
        "### 0.1.0 - 2026-12-08",
    ];
    let places: Vec<_> = newest_first.iter().map(|h| notes.find(h)).collect();
    assert!(
        places.iter().all(Option::is_some) && places.is_sorted(),
        "{places:?}"
    );
}

// Given the head, when README.md is read, then no progress table or banned text is left.
#[test]
fn no_progress_status_or_banned_text() {
    for text in [
        "not yet published",
        "Status:",
        "## Other languages",
        "fixture",
        "route O",
        "PLAN.md",
    ] {
        assert!(!README.contains(text), "README contains {text:?}");
    }
}

// Given the head, when each function section is read, then it has the planned parts in order.
#[test]
fn each_function_section_has_every_part() {
    let functions = README
        .split("\n## Functions\n")
        .nth(1)
        .and_then(|rest| rest.split("\n## ").next())
        .unwrap_or_default();
    let mut count = 0;
    for section in functions.split("\n### `").skip(1) {
        count += 1;
        let parts = [
            "**In plain words:**",
            "**Call:**",
            "**Inputs:**",
            "**Result:**",
            "**Errors:**",
            "**Example:**",
            "**Method:**",
        ];
        let places: Vec<_> = parts.iter().map(|p| section.find(p)).collect();
        let name = section.split('`').next().unwrap_or_default();
        assert!(
            places.iter().all(Option::is_some) && places.is_sorted(),
            "{name}: {places:?}"
        );
        assert!(
            section.contains("| Name | Type | Unit | Meaning | Limits |"),
            "{name}"
        );
    }
    assert_eq!(count, 38);
}
