//! Executable README and guide examples, with checks for the documented root API.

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
    let headings: Vec<_> = readme
        .lines()
        .filter(|line| line.starts_with("## "))
        .collect();
    assert_eq!(
        headings,
        [
            "## Factory progress",
            "## What you can compute",
            "## Install and compute a pipe friction factor",
            "## Find a function and its units",
            "## Handle errors and choose float or no_std support",
            "## Interpret accuracy and validation",
            "## Batch API and SIMD",
            "## Use C, JavaScript, WebAssembly or Go",
            "## Python",
            "## Citations and licence",
        ]
    );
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
        let mut copied = String::new();
        for line in body.lines() {
            copied.push_str("    ");
            copied.push_str(line);
            copied.push('\n');
        }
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
    assert_ne!(categories.len(), 0);
    for category in categories {
        assert!(matches!(category, "science" | "mathematics" | "no-std"));
    }
    assert!((10..=20).contains(&array(metadata, "search_phrases").len()));
}

// Given guide pages, when checked, then their sections, links and executable blocks are complete.
#[test]
fn guide_pages_have_sections_and_matching_rust_tests() -> Result<(), Box<dyn core::error::Error>> {
    let root = std::path::Path::new(env!("CARGO_MANIFEST_DIR"));
    let tests = include_str!("doc_examples.rs");
    for name in [
        "pipe-friction-factor-from-reynolds-number",
        "choose-pipe-friction-correlation",
        "darcy-weisbach-pipe-pressure-drop",
        "colebrook-pipe-friction-factor",
    ] {
        let path = root.join("docs/guide").join(format!("{name}.md"));
        let page = std::fs::read_to_string(&path)?;
        assert!(page.lines().count() <= 70, "{}", path.display());
        for section in [
            "## Inputs",
            "## Errors",
            "## Accuracy",
            "## Pitfalls",
            "## Related",
        ] {
            assert!(page.contains(section), "{}: {section}", path.display());
        }
        let blocks: Vec<_> = page.split("```rust\n").skip(1).collect();
        assert!(!blocks.is_empty(), "{}", path.display());
        for block in blocks {
            let body = block.split("```").next().unwrap_or_default().trim_end();
            let mut copied = String::new();
            for line in body.lines() {
                copied.push_str("    ");
                copied.push_str(line);
                copied.push('\n');
            }
            assert!(
                tests.contains(&copied),
                "{}: uncopied block",
                path.display()
            );
        }
        for link in page.split("](").skip(1) {
            let target = link.split(')').next().unwrap_or_default();
            assert!(!target.contains("://"), "external link: {target}");
            let Some(parent) = path.parent() else {
                return Err("guide has no parent".into());
            };
            assert!(parent.join(target).is_file(), "missing link: {target}");
        }
    }
    Ok(())
}

#[test]
fn pipe_friction_factor_from_reynolds_number_block_1() -> Result<(), ricemath_fluid_friction::Error>
{
    use ricemath_fluid_friction::friction_factor;
    let re = 1e5_f64; // Reynolds number, dimensionless
    let ed = 1e-4; // absolute roughness / diameter, dimensionless
    let fd = friction_factor(re, ed)?;
    assert!(fd.is_finite() && fd > 0.0);
    println!("Darcy friction factor = {fd}");
    Ok(())
}

#[test]
fn choose_pipe_friction_correlation_block_1() -> Result<(), ricemath_fluid_friction::Error> {
    use ricemath_fluid_friction::{Method, friction_factor_with};
    let re = 1e5_f64; // Reynolds number, dimensionless
    let ed = 1e-4; // absolute roughness / diameter, dimensionless
    for method in [Method::Clamond, Method::Haaland, Method::SwameeJain1976] {
        let fd = friction_factor_with(method, re, ed)?;
        assert!(fd.is_finite() && fd > 0.0);
        println!("{method:?}: Darcy friction factor = {fd}");
    }
    Ok(())
}

#[test]
fn darcy_weisbach_pipe_pressure_drop_block_1() -> Result<(), ricemath_fluid_friction::Error> {
    use ricemath_fluid_friction::{darcy_weisbach, friction_factor, one_phase_dp};
    let m = 10.0_f64; // mass flow, kg/s
    let rho = 1000.0; // density, kg/m³
    let mu = 1e-5; // dynamic viscosity, Pa·s
    let d = 0.1; // inside diameter, m
    let roughness = 0.0; // absolute roughness, m
    let l = 1.0; // pipe length, m
    let dp = one_phase_dp(m, rho, mu, d, roughness, l)?;
    let v = m / (core::f64::consts::PI / 4.0 * d * d * rho);
    let re = rho * v * d / mu;
    let fd = friction_factor(re, roughness / d)?;
    let supplied = darcy_weisbach(fd, l, d, rho, v)?;
    assert_eq!(dp, supplied);
    assert!((dp - 63.434).abs() < 0.001);
    println!("Mass-flow pressure drop = {dp} Pa; supplied-factor drop = {supplied} Pa");
    Ok(())
}

#[test]
fn colebrook_pipe_friction_factor_block_1() -> Result<(), ricemath_fluid_friction::Error> {
    use ricemath_fluid_friction::colebrook;
    let re = 1e5_f64; // Reynolds number, dimensionless
    let ed = 1e-4; // absolute roughness / diameter, dimensionless
    let fd = colebrook(re, ed)?;
    assert!(fd.is_finite() && fd > 0.0);
    println!("Colebrook Darcy friction factor = {fd}");
    Ok(())
}

// Given README task groups, when opening the guide index, then every page and question map is present.
#[test]
fn guide_index_covers_readme_tasks_and_all_pages() -> Result<(), Box<dyn core::error::Error>> {
    let root = std::path::Path::new(env!("CARGO_MANIFEST_DIR"));
    let index = std::fs::read_to_string(root.join("docs/guide/index.md"))?;
    let readme = include_str!("../README.md");
    for entry in std::fs::read_dir(root.join("docs/guide"))? {
        let path = entry?.path();
        if path.extension().is_some_and(|ext| ext == "md") {
            let name = path
                .file_name()
                .ok_or("missing filename")?
                .to_string_lossy();
            if name != "index.md" {
                assert!(index.contains(&format!("]({name})")), "unindexed: {name}");
            }
        }
    }
    let tasks = readme
        .split("## What you can compute\n")
        .nth(1)
        .ok_or("missing README task groups")?
        .split("\n## ")
        .next()
        .ok_or("missing README tasks")?;
    for link in tasks.split("](docs/guide/").skip(1) {
        let target = link.split(')').next().ok_or("missing link target")?;
        if target != "index.md" {
            assert!(index.contains(&format!("]({target})")), "{target}");
        }
    }
    assert!(index.contains("## Which function do I need?"));
    for term in [
        "Reynolds",
        "Colebrook-White",
        "Haaland",
        "mass flow",
        "head loss",
    ] {
        assert!(index.contains(term), "missing question or synonym: {term}");
    }
    assert!(readme.contains("](docs/guide/index.md)"));
    Ok(())
}

// Given README and every guide, when following local links and Rust blocks, then files and tests exist.
#[test]
fn readme_and_all_guide_links_and_rust_blocks_resolve() -> Result<(), Box<dyn core::error::Error>> {
    let root = std::path::Path::new(env!("CARGO_MANIFEST_DIR"));
    let mut paths = vec![root.join("README.md")];
    for entry in std::fs::read_dir(root.join("docs/guide"))? {
        let path = entry?.path();
        if path.extension().is_some_and(|ext| ext == "md") {
            paths.push(path);
        }
    }
    let tests = include_str!("doc_examples.rs");
    for path in paths {
        let page = std::fs::read_to_string(&path)?;
        let parent = path.parent().ok_or("page has no parent")?;
        for link in page.split("](").skip(1) {
            let target = link.split(')').next().ok_or("unclosed link")?;
            assert!(
                parent.join(target).is_file(),
                "{}: {target}",
                path.display()
            );
        }
        for block in page.split("```rust\n").skip(1) {
            let (body, _) = block.split_once("```").ok_or("unclosed Rust block")?;
            let mut copied = String::new();
            for line in body.lines() {
                copied.push_str("    ");
                copied.push_str(line);
                copied.push('\n');
            }
            assert!(
                tests.contains(&copied),
                "{}: uncopied Rust block",
                path.display()
            );
        }
    }
    Ok(())
}

// Given the binding documents, when they are read, then the release scope agrees with PLAN.md.
#[test]
fn release_scope_agrees_with_plan() {
    let plan = include_str!("../PLAN.md");
    let dispatch = include_str!("../src/dispatch.rs");
    let readme = include_str!("../README.md");
    assert!(plan.contains("28 explicit"));
    assert!(plan.contains("laminar below Re = 2040"));
    assert!(dispatch.contains("LAMINAR_TRANSITION_PIPE: f64 = 2040.0"));
    assert!(readme.contains("`publish = false`"));
    assert!(readme.contains("the 28 explicit correlations"));
    assert!(readme.contains("the locator `missing`"));
    assert!(plan.contains("`publish = false` until the owner publishes"));
}
