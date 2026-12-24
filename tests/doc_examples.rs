//! Executable README and guide examples, with checks for the documented root API.

use ricemath_fluid_friction::duct_laminar::{
    annular_hydraulic_diameter, annular_laminar_product, rectangular_hydraulic_diameter,
    rectangular_laminar_product,
};
use ricemath_fluid_friction::{
    Error, Method, alshul_1952, avci_karagoz_2009, barr_1981, blasius, brkic_2011_1, brkic_2011_2,
    buzzelli_2008, chen_1979, churchill_1973, churchill_1977, clamond, colebrook, darcy_weisbach,
    eck_1973, fang_2011, friction_factor, friction_factor_with, haaland, jain_1976, laminar,
    manadilli_1997, moody, one_phase_dp, papaevangelo_2010, prandtl_von_karman_nikuradse,
    rao_kumar_2007, romeo_2002, round_1980, serghides_1, serghides_2, shacham_1980,
    sonnad_goudar_2006, swamee_jain_1976, tsal_1989, von_karman, wood_1966, zigrang_sylvester_1,
    zigrang_sylvester_2,
};

// The uncertain forms are on docs/pages/functions.md; the README keeps the plain calls.
fn is_uncertain_form(name: &str) -> bool {
    name.ends_with("_u") || name.ends_with("_propagate")
}

// Given the root re-exports, when reading the README index, then every function has a list item.
// Given README.md, when its tables are read, then none has four or more columns.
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
            if name.starts_with(char::is_lowercase) && !is_uncertain_form(name) {
                let start = format!("\n- [`{name}`](#{name}): returns ");
                let item = readme
                    .split_once(&start)
                    .and_then(|(_, rest)| rest.lines().next())
                    .unwrap_or_default();
                let note = format!("/spec/{name}.yaml)");
                assert!(
                    item.contains("; inputs ") && item.ends_with(&note) && !item.contains(".."),
                    "{name}: {item}"
                );
                assert!(readme.contains(&format!("\n### `{name}`\n")), "{name}");
            }
        }
    }
    // A table row with three or fewer columns has at most four unescaped pipes.
    for line in readme.lines().filter(|l| l.trim_start().starts_with('|')) {
        assert!(
            line.matches('|').count() - line.matches("\\|").count() <= 4,
            "{line}"
        );
    }
    let headings: Vec<_> = readme
        .lines()
        .filter(|line| line.starts_with("## "))
        .collect();
    assert_eq!(
        headings,
        [
            "## Install",
            "## Quick start",
            "## Functions",
            "## Errors",
            "## Number types",
            "## Numbers with an uncertainty",
            "## Accuracy",
            "## Sources",
            "## Release notes",
            "## Help",
        ]
    );
}

type One = fn(f64) -> Result<f64, Error>;
type Two = fn(f64, f64) -> Result<f64, Error>;
type Five = fn(f64, f64, f64, f64, f64) -> Result<f64, Error>;
type Six = fn(f64, f64, f64, f64, f64, f64) -> Result<f64, Error>;

const ONE: [(&str, One); 6] = [
    ("rectangular_laminar_product", rectangular_laminar_product),
    ("annular_laminar_product", annular_laminar_product),
    ("laminar", laminar),
    ("blasius", blasius),
    ("prandtl_von_karman_nikuradse", prandtl_von_karman_nikuradse),
    ("von_karman", von_karman),
];

const TWO: [(&str, Two); 33] = [
    (
        "rectangular_hydraulic_diameter",
        rectangular_hydraulic_diameter,
    ),
    ("annular_hydraulic_diameter", annular_hydraulic_diameter),
    ("colebrook", colebrook),
    ("clamond", clamond),
    ("friction_factor", friction_factor),
    ("moody", moody),
    ("alshul_1952", alshul_1952),
    ("wood_1966", wood_1966),
    ("churchill_1973", churchill_1973),
    ("eck_1973", eck_1973),
    ("jain_1976", jain_1976),
    ("swamee_jain_1976", swamee_jain_1976),
    ("churchill_1977", churchill_1977),
    ("chen_1979", chen_1979),
    ("round_1980", round_1980),
    ("shacham_1980", shacham_1980),
    ("barr_1981", barr_1981),
    ("zigrang_sylvester_1", zigrang_sylvester_1),
    ("zigrang_sylvester_2", zigrang_sylvester_2),
    ("haaland", haaland),
    ("serghides_1", serghides_1),
    ("serghides_2", serghides_2),
    ("tsal_1989", tsal_1989),
    ("manadilli_1997", manadilli_1997),
    ("romeo_2002", romeo_2002),
    ("sonnad_goudar_2006", sonnad_goudar_2006),
    ("rao_kumar_2007", rao_kumar_2007),
    ("buzzelli_2008", buzzelli_2008),
    ("avci_karagoz_2009", avci_karagoz_2009),
    ("papaevangelo_2010", papaevangelo_2010),
    ("brkic_2011_1", brkic_2011_1),
    ("brkic_2011_2", brkic_2011_2),
    ("fang_2011", fang_2011),
];

const FIVE: (&str, Five) = ("darcy_weisbach", darcy_weisbach);
const SIX: (&str, Six) = ("one_phase_dp", one_phase_dp);

/// Calls the function that a README example names, with the numbers that the example gives.
fn call_example(name: &str, args: &[&str]) -> Result<f64, Error> {
    let number = |text: &str| {
        text.trim()
            .trim_end_matches("_f64")
            .parse::<f64>()
            .unwrap_or(f64::NAN)
    };
    let n: Vec<f64> = args.iter().map(|a| number(a)).collect();
    let at = |i: usize| n.get(i).copied().unwrap_or(f64::NAN);
    if name == "friction_factor_with" {
        let wanted = args
            .first()
            .and_then(|a| a.trim().strip_prefix("Method::"))
            .unwrap_or("");
        let method = Method::ALL
            .iter()
            .copied()
            .find(|m| format!("{m:?}") == wanted);
        let method = method.unwrap_or_else(|| panic!("unknown method {wanted:?}"));
        return friction_factor_with(method, at(1), at(2));
    }
    if let Some((_, f)) = ONE.iter().find(|(x, _)| *x == name) {
        return f(at(0));
    }
    if let Some((_, f)) = TWO.iter().find(|(x, _)| *x == name) {
        return f(at(0), at(1));
    }
    if name == FIVE.0 {
        return (FIVE.1)(at(0), at(1), at(2), at(3), at(4));
    }
    assert_eq!(name, SIX.0, "unknown function {name}");
    (SIX.1)(at(0), at(1), at(2), at(3), at(4), at(5))
}

/// Runs one README example block and returns what its `println!` prints.
fn run_example(code: &str) -> String {
    let call = code
        .lines()
        .map(str::trim)
        .find(|l| l.starts_with("let ") && l.ends_with(';'))
        .unwrap_or_else(|| panic!("no call in {code}"));
    let (_, call) = call.rsplit_once(" = ").unwrap_or_default();
    let call = call.trim_end_matches(';').trim_end_matches('?');
    let (name, rest) = call.split_once('(').unwrap_or_default();
    let args: Vec<&str> = rest.trim_end_matches(')').split(',').collect();
    match call_example(name, &args) {
        Err(error) => error.to_string(),
        Ok(value) => {
            let line = code
                .lines()
                .map(str::trim)
                .find(|l| l.starts_with("println!(\"") && l.contains(":."))
                .unwrap_or_else(|| panic!("no println in {code}"));
            let template = line
                .trim_start_matches("println!(\"")
                .split('"')
                .next()
                .unwrap_or_default();
            let (head, tail) = template.split_once('{').unwrap_or_default();
            let (spec, tail) = tail.split_once('}').unwrap_or_default();
            let digits: usize = spec
                .rsplit_once(":.")
                .map_or(0, |(_, d)| d.parse().unwrap_or(0));
            format!("{head}{value:.digits$}{tail}")
        }
    }
}

/// Returns each README example as (section, code, printed text): a Rust block with a call, then its text block.
fn readme_examples(readme: &str) -> Vec<(String, String, String)> {
    let mut found = Vec::new();
    let mut section = String::new();
    let mut open: Option<(String, String)> = None;
    let mut last_code: Option<(String, String)> = None;
    for line in readme.lines() {
        let text = line.trim_start();
        if let Some((kind, body)) = open.as_mut() {
            if text == "```" {
                let (kind, body) = (kind.clone(), body.clone());
                open = None;
                if kind == "rust" && body.lines().any(|l| l.trim().starts_with("let ")) {
                    last_code = Some((section.clone(), body));
                } else if kind == "text" {
                    if let Some((sec, code)) = last_code.take() {
                        found.push((sec, code, body.trim_end().to_string()));
                    }
                }
            } else {
                body.push_str(text);
                body.push('\n');
            }
        } else if let Some(kind) = text.strip_prefix("```") {
            open = Some((kind.to_string(), String::new()));
        } else if line.starts_with('#') {
            section = line
                .trim_start_matches('#')
                .trim()
                .trim_matches('`')
                .to_string();
        }
    }
    found
}

// Given the README examples, when each example block runs, then it prints the block after it.
#[test]
fn readme_examples_print_the_shown_result() {
    let examples = readme_examples(include_str!("../README.md"));
    // Two quick start programs and one example for each of the 42 functions.
    assert_eq!(examples.len(), 2 + 42, "{}", examples.len());
    for (section, code, shown) in &examples {
        assert_eq!(&run_example(code), shown, "{section}");
    }
    for statement in include_str!("../src/lib.rs").split(';') {
        let Some((_, export)) = statement.split_once("pub use ") else {
            continue;
        };
        for name in export.rsplit('{').next().unwrap_or_default().split(',') {
            let name = name.trim().trim_end_matches('}');
            let name = name.rsplit("::").next().unwrap_or_default();
            if name.starts_with(char::is_lowercase) && !is_uncertain_form(name) {
                assert!(
                    examples.iter().any(|(sec, _, _)| sec == name),
                    "no example for {name}"
                );
            }
        }
    }
}

// Prints the README results for the page writer. Run it with --ignored --nocapture.
#[test]
#[ignore = "prints the README results for the page writer"]
fn print_readme_example_results() {
    for (section, code, _) in readme_examples(include_str!("../README.md")) {
        println!("RESULT\t{section}\t{}", run_example(&code));
    }
}

// Given the README, when its Rust blocks are read, then programs match tested copies.
#[test]
fn readme_rust_blocks_match_executable_tests() {
    let readme = include_str!("../README.md");
    let tests = include_str!("doc_examples.rs");
    let mut programs = 0;
    for block in readme.split("```rust\n").skip(1) {
        let body = block.split("```").next().unwrap_or_default();
        let indent = body.len() - body.trim_start().len();
        let indent = &body[..indent];
        let body: Vec<_> = body
            .lines()
            .map(|l| l.strip_prefix(indent).unwrap_or(l))
            .collect();
        let body = body.join("\n");
        if body.starts_with("pub fn ") {
            continue;
        }
        if body.contains("fn main") {
            programs += 1;
            let copied: String = body
                .lines()
                .map(|l| {
                    if l.is_empty() {
                        "\n".to_string()
                    } else {
                        format!("    {l}\n")
                    }
                })
                .collect();
            assert!(tests.contains(&copied), "{body}");
        } else if !body.contains("let ") {
            assert!(tests.contains(&body), "{body}");
        }
    }
    assert_eq!(programs, 2);
}

mod import_line {
    use ricemath_fluid_friction::{friction_factor, one_phase_dp};

    #[test]
    fn imports() {
        assert!(friction_factor(1e5_f64, 1e-4).is_ok());
        assert!(one_phase_dp(10.0_f64, 1000.0, 1e-5, 0.1, 0.0, 1.0).is_ok());
    }
}

mod quick_start_result {
    use ricemath_fluid_friction::{Error, friction_factor};

    fn main() -> Result<(), Error> {
        let fd = friction_factor(1e5_f64, 1e-4)?;
        println!("{fd:.6}");
        Ok(())
    }

    #[test]
    fn runs() {
        assert!(main().is_ok());
    }
}

mod quick_start_error {
    use ricemath_fluid_friction::{Error, friction_factor};

    fn main() {
        let result: Result<f64, Error> = friction_factor(-1.0, 1e-4);
        match result {
            Ok(fd) => println!("{fd:.6}"),
            Err(error) => println!("{error}"),
        }
    }

    #[test]
    fn runs() {
        main();
    }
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
fn pipe_friction_factor_from_reynolds_number_block_1() -> Result<(), Error> {
    use ricemath_fluid_friction::friction_factor;
    let re = 1e5_f64; // Reynolds number, dimensionless
    let ed = 1e-4; // absolute roughness / diameter, dimensionless
    let fd = friction_factor(re, ed)?;
    assert!(fd.is_finite() && fd > 0.0);
    println!("Darcy friction factor = {fd}");
    Ok(())
}

#[test]
fn choose_pipe_friction_correlation_block_1() -> Result<(), Error> {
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
fn darcy_weisbach_pipe_pressure_drop_block_1() -> Result<(), Error> {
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
fn colebrook_pipe_friction_factor_block_1() -> Result<(), Error> {
    use ricemath_fluid_friction::colebrook;
    let re = 1e5_f64; // Reynolds number, dimensionless
    let ed = 1e-4; // absolute roughness / diameter, dimensionless
    let fd = colebrook(re, ed)?;
    assert!(fd.is_finite() && fd > 0.0);
    println!("Colebrook Darcy friction factor = {fd}");
    Ok(())
}

#[test]
fn numbers_with_an_uncertainty_block_1() -> Result<(), Box<dyn core::error::Error>> {
    use ricemath_fluid_friction::uncertain::Measured;
    use ricemath_fluid_friction::{colebrook, colebrook_u};
    let plain = colebrook(1e5, 1e-4)?;
    let re = Measured::new(1e5, 1e3)?; // Reynolds number and its standard deviation
    let ed = Measured::new(1e-4, 1e-5)?; // relative roughness and its standard deviation
    let measured = colebrook_u(re, ed)?;
    assert_eq!(plain, measured.value);
    assert_eq!(format!("{plain}"), "0.018513866077471644");
    assert_eq!(
        format!("{measured}"),
        "0.018513866077471644 +/- 0.0000613793877096469"
    );
    println!("plain: {plain}");
    println!("uncertain: {measured}");
    Ok(())
}

#[test]
fn numbers_with_an_uncertainty_block_2() -> Result<(), Box<dyn core::error::Error>> {
    use ricemath_fluid_friction::colebrook_u;
    use ricemath_fluid_friction::uncertain::Measured;
    let re = Measured::new(1e5, 1e3)?;
    let ed = Measured::new(3.65, 0.05)?; // 2 standard deviations pass the limit 3.7
    let r = colebrook_u(re, ed)?;
    let warning = r.warning.ok_or("no warning")?;
    assert_eq!(format!("{warning}"), "near_limit: ed");
    println!("warning: {warning}");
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
        .split("### Guides\n")
        .nth(1)
        .ok_or("missing README task groups")?
        .split("\n## ")
        .next()
        .ok_or("missing README tasks")?;
    for link in tasks.split("blob/main/docs/guide/").skip(1) {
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
    assert!(readme.contains("/blob/main/docs/guide/index.md)"));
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
        let is_readme = path.ends_with("README.md");
        // The Languages line names pages of other rows; the page check tests its text.
        let page = page
            .lines()
            .filter(|l| !l.starts_with("**Languages:**") && !l.starts_with("**[justanyone.com]"))
            .filter(|l| !l.starts_with("Copyright (c)"))
            .collect::<Vec<_>>()
            .join("\n");
        for link in page.split("](").skip(1) {
            let target = link.split(')').next().ok_or("unclosed link")?;
            if is_readme {
                // README links are absolute or inside the page; an absolute link names a file here.
                let base = "https://github.com/ricemath/ricemath-fluid-friction/blob/main/";
                if let Some(file) = target.strip_prefix(base) {
                    let file = file.split('#').next().unwrap_or_default();
                    assert!(root.join(file).is_file(), "README: {target}");
                } else {
                    assert!(
                        target.starts_with('#') || target.starts_with("https://"),
                        "README: {target}"
                    );
                }
                continue;
            }
            assert!(
                parent.join(target).is_file(),
                "{}: {target}",
                path.display()
            );
        }
        if is_readme {
            continue;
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
    assert!(readme.contains("the 28 explicit correlations"));
    assert!(readme.contains("the locator `missing`"));
    assert!(plan.contains("`publish = false` until the owner publishes"));
}
