#![doc = "Validation pages agree with the specifications, fixtures and measured report."]

use core::fmt::Write as _;
use ricemath_fluid_friction::Float;
use std::collections::BTreeSet;
use std::fs;
use std::path::{Path, PathBuf};

fn root() -> &'static Path {
    Path::new(env!("CARGO_MANIFEST_DIR"))
}

fn read(path: impl AsRef<Path>) -> String {
    let path = root().join(path);
    fs::read_to_string(&path).unwrap_or_else(|e| panic!("{}: {e}", path.display()))
}

// The specs use single-line scalars and indented formula blocks, not general YAML.
fn scalar(value: &str) -> &str {
    let value = value.trim();
    value
        .strip_prefix('"')
        .and_then(|v| v.strip_suffix('"'))
        .unwrap_or(value)
}

fn field<'a>(text: &'a str, key: &str) -> &'a str {
    text.lines()
        .find_map(|line| line.strip_prefix(&format!("{key}: ")).map(scalar))
        .unwrap_or_else(|| panic!("missing spec key {key}"))
}

fn specs() -> Vec<String> {
    let mut specs: Vec<_> = fs::read_dir(root().join("spec"))
        .expect("spec directory")
        .map(|entry| entry.expect("spec entry").path())
        .filter(|path| path.extension().is_some_and(|ext| ext == "yaml"))
        .map(read)
        .collect();
    specs.sort_by(|a, b| field(a, "name").cmp(field(b, "name")));
    assert!(!specs.is_empty(), "no specifications");
    specs
}

fn page_path(spec: &str) -> PathBuf {
    let folder = if field(spec, "module") == "duct_laminar" {
        "docs/expansion/validation"
    } else {
        "docs/validation"
    };
    PathBuf::from(format!("{folder}/{}.md", field(spec, "name")))
}

fn section<'a>(page: &'a str, heading: &str) -> &'a str {
    page.split_once(&format!("## {heading}\n"))
        .unwrap_or_else(|| panic!("missing section {heading}"))
        .1
        .split("\n## ")
        .next()
        .expect("section body")
}

fn table(page: &str, path: &Path) -> Vec<Vec<String>> {
    let rows: Vec<Vec<String>> = section(page, "Fixture rows")
        .lines()
        .filter(|line| line.starts_with('|'))
        .map(|line| {
            line.trim_matches('|')
                .split('|')
                .map(|s| s.trim().to_owned())
                .collect()
        })
        .collect();
    assert_eq!(
        rows.len(),
        4,
        "{}: table header and two types",
        path.display()
    );
    assert_eq!(
        rows[0],
        [
            "type",
            "fixture file",
            "fixture rows",
            "in-range rows",
            "report values"
        ],
        "{}",
        path.display()
    );
    for row in &rows {
        assert_eq!(row.len(), 5, "{}: table columns", path.display());
    }
    assert_eq!(rows[2][0], "f64", "{}: f64 row", path.display());
    assert_eq!(rows[3][0], "f32", "{}: f32 row", path.display());
    rows.into_iter().skip(2).collect()
}

#[test]
fn every_spec_has_a_page() {
    for spec in specs() {
        let path = page_path(&spec);
        let page = read(&path);
        assert!(
            page.lines()
                .any(|line| line == format!("Signature: {}", field(&spec, "signature"))),
            "{}: signature",
            path.display()
        );
        assert_eq!(
            page.lines().next(),
            Some(format!("# {}", field(&spec, "name")).as_str()),
            "{}: title",
            path.display()
        );
        let headings: Vec<_> = page
            .lines()
            .filter(|line| line.starts_with("## "))
            .collect();
        assert_eq!(
            headings,
            [
                "## Sources",
                "## Validation routes",
                "## Fixture rows",
                "## Limits"
            ],
            "{}: sections",
            path.display()
        );
    }
}

#[test]
fn every_public_function_has_a_page() {
    let lib = read("src/lib.rs");
    let mut names = BTreeSet::new();
    for statement in lib.split(';') {
        let Some((_, export)) = statement.split_once("pub use ") else {
            continue;
        };
        let items = export.split_once("::{").map_or_else(
            || export.rsplit("::").next().expect("export name"),
            |(_, items)| items.trim_end().trim_end_matches('}'),
        );
        for name in items.split(',').map(str::trim).filter(|s| !s.is_empty()) {
            if ![
                "Float",
                "Error",
                "Method",
                "LAMINAR_TRANSITION_PIPE",
                "ExactNumber",
                "Fraction",
            ]
            .contains(&name)
            {
                names.insert(name);
            }
        }
    }
    assert!(!names.is_empty(), "no public function exports found");
    for name in names {
        // A `_u`, `_u_f32` or `_propagate` function without a spec of its own has the page of
        // its plain function, as in tools/check_specs.py.
        let own = format!("spec/{name}.yaml");
        let plain = ["_u_f32", "_u", "_propagate"]
            .iter()
            .find_map(|s| name.strip_suffix(s))
            .map_or_else(|| own.clone(), |p| format!("spec/{p}.yaml"));
        let spec = read(if root().join(&own).is_file() {
            own
        } else {
            plain
        });
        let path = page_path(&spec);
        assert!(root().join(&path).is_file(), "missing {}", path.display());
    }
}

#[test]
fn sources_match_specs() {
    for spec in specs() {
        let path = page_path(&spec);
        let page = read(&path);
        let mut expected = Vec::new();
        for line in spec
            .split_once("citations:\n")
            .expect("citations")
            .1
            .lines()
            .take_while(|line| line.starts_with(' '))
        {
            let line = line.trim().trim_start_matches("- ");
            let (key, value) = line.split_once(": ").expect("citation field");
            if key == "work" {
                continue; // the register key of the work (tools/bibliography.py); not on the page
            }
            assert!(
                ["source", "locator", "read", "via"].contains(&key),
                "unexpected citation key {key}"
            );
            if key == "source" {
                expected.push(format!("- source: {}", scalar(value)));
            } else {
                let bullet = expected.last_mut().expect("source before citation fields");
                write!(bullet, "; {key}: {}", scalar(value)).unwrap();
            }
        }
        let actual: Vec<_> = section(&page, "Sources")
            .lines()
            .filter(|line| !line.is_empty())
            .collect();
        assert_eq!(actual, expected, "{}: citations", path.display());
    }
}

#[test]
fn routes_match_specs() {
    for spec in specs() {
        let path = page_path(&spec);
        let page = read(&path);
        let mut expected = Vec::new();
        for line in spec
            .split_once("validation:\n")
            .expect("validation")
            .1
            .lines()
            .take_while(|line| line.starts_with(' '))
        {
            let line = line.trim();
            if let Some(route) = line.strip_prefix("- route: ") {
                expected.push(format!("- Route {}:", scalar(route)));
            } else if let Some(what) = line.strip_prefix("what: ") {
                write!(
                    expected.last_mut().expect("route before what"),
                    " {}",
                    scalar(what)
                )
                .unwrap();
            } else if let Some(test) = line.strip_prefix("test: ") {
                write!(
                    expected.last_mut().expect("route before test"),
                    " (test: {})",
                    scalar(test)
                )
                .unwrap();
            } else {
                panic!("{}: unexpected validation field {line}", path.display());
            }
        }
        let actual: Vec<_> = section(&page, "Validation routes")
            .lines()
            .filter(|line| !line.is_empty())
            .collect();
        assert_eq!(actual, expected, "{}: routes", path.display());
    }
}

#[test]
fn row_counts_match_fixtures() {
    for spec in specs() {
        let path = page_path(&spec);
        let page = read(&path);
        let fixture = field(&spec, "fixture");
        for row in table(&page, &path) {
            let ty = &row[0];
            let base = if fixture == "pressure" {
                "pressure"
            } else {
                "friction"
            };
            let suffix = if ty == "f32" { "_f32" } else { "" };
            let duct = field(&spec, "module") == "duct_laminar";
            let file = if duct {
                "tests/data/duct_laminar.tsv".to_owned()
            } else {
                format!("tests/fixtures/{base}{suffix}.tsv")
            };
            assert_eq!(row[1], file, "{} {ty}: fixture file", path.display());
            let data = read(&file);
            let mut lines = data
                .lines()
                .filter(|line| !line.is_empty() && !line.starts_with('#'));
            let header: Vec<_> = lines.next().expect("fixture header").split('\t').collect();
            let function = header.iter().position(|s| *s == "function");
            let in_range = header.iter().position(|s| *s == "in_range");
            let mut count = 0;
            let mut in_count = 0;
            for line in lines {
                let fields: Vec<_> = line.split('\t').collect();
                assert_eq!(fields.len(), header.len(), "{file}: columns");
                if duct && ty == "f32" {
                    let a: f64 = fields[1].parse().unwrap();
                    let b: f64 = fields[2].parse().unwrap();
                    if f64::from(<f32 as Float>::from_f64(a)).to_bits() != a.to_bits()
                        || f64::from(<f32 as Float>::from_f64(b)).to_bits() != b.to_bits()
                    {
                        continue;
                    }
                }
                if fixture == "pressure"
                    || fixture == "all"
                    || fields[function.expect("function column")] == fixture
                {
                    count += 1;
                    if in_range.is_some_and(|i| fields[i] == "1") {
                        in_count += 1;
                    }
                }
            }
            assert!(count > 0, "{} {ty}: no fixture rows", path.display());
            assert_eq!(
                row[2],
                count.to_string(),
                "{} {ty}: fixture rows",
                path.display()
            );
            let expected = if ["pressure", "all"].contains(&fixture) {
                "-".to_owned()
            } else {
                in_count.to_string()
            };
            assert_eq!(row[3], expected, "{} {ty}: in-range rows", path.display());
        }
    }
}

// The report writer emits flat objects with unescaped string identifiers and numbers.
// Preserve numeric spellings and key order instead of round-tripping through floats.
fn report_values(report: &str, name: &str, ty: &str) -> String {
    let mut matches = Vec::new();
    for object in report.split('{').skip(1) {
        let body = object.split_once('}').expect("report object end").0;
        let fields: Vec<_> = body
            .split(',')
            .map(|pair| {
                let (key, value) = pair.split_once(':').expect("report field");
                (scalar(key), scalar(value))
            })
            .collect();
        if fields.contains(&("function", name)) && fields.contains(&("type", ty)) {
            matches.push(
                fields
                    .iter()
                    .filter(|(key, _)| !["function", "type"].contains(key))
                    .map(|(key, value)| format!("{key}={value}"))
                    .collect::<Vec<_>>()
                    .join(", "),
            );
        }
    }
    assert!(matches.len() <= 1, "duplicate report entry for {name} {ty}");
    matches
        .pop()
        .unwrap_or_else(|| "no report entry".to_owned())
}

#[test]
fn report_values_match() {
    let report = read("docs/validation-report.json");
    for spec in specs() {
        let path = page_path(&spec);
        let page = read(&path);
        for row in table(&page, &path) {
            let ty = &row[0];
            assert_eq!(
                row[4],
                report_values(&report, field(&spec, "name"), ty),
                "{} {ty}: report values",
                path.display()
            );
        }
    }
}

#[test]
fn no_page_without_spec() {
    let expected: BTreeSet<_> = specs().iter().map(|spec| page_path(spec)).collect();
    let mut actual: BTreeSet<_> = fs::read_dir(root().join("docs/validation"))
        .expect("docs/validation directory")
        .map(|entry| {
            let entry = entry.expect("validation page entry");
            assert!(
                entry.file_type().expect("page type").is_file(),
                "expected a page file: {}",
                entry.path().display()
            );
            PathBuf::from("docs/validation").join(entry.file_name())
        })
        .collect();
    actual.extend(
        fs::read_dir(root().join("docs/expansion/validation"))
            .expect("duct validation directory")
            .map(|entry| {
                PathBuf::from("docs/expansion/validation").join(entry.unwrap().file_name())
            }),
    );
    assert_eq!(
        actual, expected,
        "validation pages must match spec names exactly"
    );
}
