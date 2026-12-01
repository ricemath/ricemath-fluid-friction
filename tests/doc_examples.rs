//! Executable README examples and checks for the documented root API.

// Given the root re-exports, when reading the README index, then every function has a row.
#[test]
fn readme_indexes_every_root_function() {
    let readme = include_str!("../README.md");
    let lib = include_str!("../src/lib.rs");
    for statement in lib.split(';') {
        let Some((_, export)) = statement.split_once("pub use ") else {
            continue;
        };
        let items = export.split_once("::{").map_or_else(
            || export.rsplit("::").next().unwrap_or_default(),
            |(_, items)| items.trim_end().trim_end_matches('}'),
        );
        for name in items.split(',').map(str::trim).filter(|s| !s.is_empty()) {
            if name.starts_with(char::is_lowercase) {
                assert!(readme.contains(&format!("| `{name}` |")), "{name}");
            }
        }
    }
    assert!(readme.contains("| Function | Returns | Main inputs | Note |"));
}

// Given a README Rust block, when compiled here, then the copied example stays identical.
#[test]
fn readme_rust_blocks_match_executable_tests() {
    let readme = include_str!("../README.md");
    let tests = include_str!("doc_examples.rs");
    let blocks: Vec<_> = readme.split("```rust\n").skip(1).collect();
    assert_eq!(blocks.len(), 1);
    for block in blocks {
        let body = block.split("```").next().unwrap_or_default().trim_end();
        let copied = body
            .lines()
            .map(|line| format!("    {line}\n"))
            .collect::<String>();
        assert!(tests.contains(&copied));
    }
}

#[test]
fn readme_quick_start_block_1() -> Result<(), ricemath_fluid_friction::Error> {
    use ricemath_fluid_friction::{friction_factor, one_phase_dp};
    let re = 1e5_f64; // Reynolds number (dimensionless)
    let ed = 1e-4; // absolute roughness / diameter (dimensionless)
    let fd = friction_factor(re, ed)?; // Darcy friction factor
    assert!(fd.is_finite() && fd > 0.0);
    // Mass flow kg/s, density kg/m³, viscosity Pa·s, diameter m,
    // absolute roughness m, length m; pressure drop is in Pa.
    let dp = one_phase_dp(10.0_f64, 1000.0, 1e-5, 0.1, 0.0, 1.0)?;
    assert!(dp.is_finite() && dp > 0.0);
    Ok(())
}

fn value<'a>(text: &'a str, key: &str) -> &'a str {
    text.split_once(&format!("{key} = "))
        .map_or("", |(_, rest)| rest)
        .lines()
        .next()
        .unwrap_or_default()
        .trim_matches('"')
}

fn array<'a>(text: &'a str, key: &str) -> Vec<&'a str> {
    text.split_once(&format!("{key} = ["))
        .and_then(|(_, rest)| rest.split_once(']'))
        .map_or("", |(items, _)| items)
        .split(',')
        .map(|s| s.trim().trim_matches('"'))
        .filter(|s| !s.is_empty())
        .collect()
}

// Given package and repository metadata, when parsed, then search fields meet their limits.
#[test]
fn metadata_has_bounded_search_fields() {
    let cargo = include_str!("../Cargo.toml");
    let metadata = include_str!("../docs/metadata.toml");
    let description = value(cargo, "description");
    assert!(!description.is_empty() && description.len() <= 200);
    let description = value(metadata, "description");
    assert!(!description.is_empty() && description.len() <= 350);
    for (text, key, limit) in [(cargo, "keywords", 5), (metadata, "topics", 20)] {
        let items = array(text, key);
        assert!(!items.is_empty() && items.len() <= limit);
        for item in items {
            assert!(item.bytes().all(|b| b.is_ascii_lowercase() || b == b'-'));
        }
    }
    let categories = array(cargo, "categories");
    assert!(!categories.is_empty());
    for category in categories {
        assert!(matches!(category, "science" | "mathematics" | "no-std"));
    }
    assert!((10..=20).contains(&array(metadata, "search_phrases").len()));
}
