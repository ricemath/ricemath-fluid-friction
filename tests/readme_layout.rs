//! Checks the narrow-column layout of README.md (the crates.io page): no table of four or more
//! columns, and no Rust code line longer than 72 characters.

const README: &str = include_str!("../README.md");

/// Rust lines that the commits name as unbreakable: none today.
const ALLOW: &[&str] = &[];

fn columns(line: &str) -> usize {
    let t = line.trim().trim_start_matches('|').trim_end_matches('|');
    t.split('|').count()
}

/// Returns one message per table with four or more columns.
fn wide_tables(text: &str) -> Vec<String> {
    let lines: Vec<&str> = text.lines().collect();
    let mut out = Vec::new();
    let mut in_fence = false;
    for (i, line) in lines.iter().enumerate() {
        if line.trim_start().starts_with("```") {
            in_fence = !in_fence;
            continue;
        }
        if !in_fence && line.starts_with('|') {
            let prev_is_row = i > 0 && lines[i - 1].starts_with('|');
            if !prev_is_row && columns(line) >= 4 {
                out.push(format!(
                    "table at line {} has {} columns",
                    i + 1,
                    columns(line)
                ));
            }
        }
    }
    out
}

/// Returns one message per Rust code line longer than 72 characters and not on the allow-list.
fn long_rust_lines(text: &str) -> Vec<String> {
    let mut out = Vec::new();
    let mut fence: Option<bool> = None;
    for (i, line) in text.lines().enumerate() {
        let t = line.trim_start();
        if t.starts_with("```") {
            fence = match fence {
                Some(_) => None,
                None => Some(t.starts_with("```rust")),
            };
            continue;
        }
        let n = line.chars().count();
        if fence == Some(true) && n > 72 && !ALLOW.contains(&line.trim()) {
            out.push(format!("line {} is {} characters", i + 1, n));
        }
    }
    out
}

// Given README.md, when the layout check runs, then no table is wide and no Rust line is long.
#[test]
fn readme_fits_the_narrow_column() {
    assert_eq!(wide_tables(README), Vec::<String>::new());
    assert_eq!(long_rust_lines(README), Vec::<String>::new());
}

// Given a copy with a table of four columns, when checked, then the check names the table.
#[test]
fn four_column_table_is_found() {
    let text = format!("{README}\n| a | b | c | d |\n|---|---|---|---|\n| 1 | 2 | 3 | 4 |\n");
    let found = wide_tables(&text);
    assert_eq!(found.len(), 1, "{found:?}");
    assert!(found[0].contains("4 columns"));
}

// Given a copy with a 73-character Rust line, when checked, then the check names the line.
#[test]
fn long_rust_line_is_found() {
    let long = "x".repeat(73);
    let text = format!("{README}\n```rust\n{long}\n```\n");
    let found = long_rust_lines(&text);
    assert_eq!(found.len(), 1, "{found:?}");
    assert!(found[0].contains("73 characters"));
}
