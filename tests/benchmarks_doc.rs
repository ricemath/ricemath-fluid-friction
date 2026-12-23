//! Checks the published benchmark format without measuring time.
use std::fs;

const COMMAND: &str = "cargo bench --offline --locked --bench batch -- --write docs/benchmarks.md --note \"$(rustc -V)\"";

#[test]
fn measured_document_has_all_cases() -> Result<(), Box<dyn core::error::Error>> {
    // Given the measured document, when parsed, then all sixteen cases have positive timings.
    let root = std::path::Path::new(env!("CARGO_MANIFEST_DIR"));
    let doc = fs::read_to_string(root.join("docs/benchmarks.md"))?;
    assert!(doc.starts_with("# Benchmarks of the batch API\n"));
    assert!(doc.contains(COMMAND));
    assert!(doc.lines().any(|line| line.starts_with("Machine: ")));
    assert!(doc.contains("| set | type | lanes | scalar loop ns/lane | batch scalar kernel ns/lane | batch SIMD kernel ns/lane | SIMD speed-up |"));
    let rows: Vec<Vec<&str>> = doc
        .lines()
        .filter(|line| {
            ["blasius", "laminar", "clamond", "darcy_weisbach"]
                .iter()
                .any(|set| line.starts_with(&format!("| {set} |")))
        })
        .map(|line| line.split('|').map(str::trim).collect())
        .collect();
    assert_eq!(rows.len(), 16);
    for set in ["blasius", "laminar", "clamond", "darcy_weisbach"] {
        for ty in ["f64", "f32"] {
            for lanes in ["1000", "100000"] {
                let cases: Vec<_> = rows
                    .iter()
                    .filter(|row| row.get(1..4) == Some([set, ty, lanes].as_slice()))
                    .collect();
                assert_eq!(cases.len(), 1, "case {set} {ty} {lanes}");
                let row = cases.first().ok_or("missing case")?;
                assert_eq!(row.len(), 9);
                for cell in row.get(4..8).ok_or("missing measurements")? {
                    let number: f64 = cell.trim_end_matches('x').parse()?;
                    assert!(number.is_finite() && number > 0.0);
                }
            }
        }
    }
    Ok(())
}

#[test]
fn harness_uses_batch_entry_points_and_kernel_override() -> Result<(), Box<dyn core::error::Error>>
{
    // Given the harness source, when inspected, then every batch API and override is present.
    let source = fs::read_to_string(
        std::path::Path::new(env!("CARGO_MANIFEST_DIR")).join("benches/batch.rs"),
    )?;
    for name in [
        "friction_factor_with_batch",
        "friction_factor_batch",
        "darcy_weisbach_batch",
        "RICEMATH_FLUID_FRICTION_BATCH_KERNEL",
    ] {
        assert!(source.contains(name), "missing {name}");
    }
    Ok(())
}

#[test]
fn plain_scalar_timings_cover_both_precisions() -> Result<(), Box<dyn core::error::Error>> {
    let doc = fs::read_to_string(
        std::path::Path::new(env!("CARGO_MANIFEST_DIR")).join("docs/benchmarks.md"),
    )?;
    for function in ["friction_factor", "clamond", "darcy_weisbach"] {
        for ty in ["f64", "f32"] {
            let prefix = format!("| `{function}` | {ty} |");
            let row = doc
                .lines()
                .find(|line| line.starts_with(&prefix))
                .ok_or("missing plain timing")?;
            let timing: f64 = row
                .trim_start_matches(&prefix)
                .trim()
                .trim_end_matches('|')
                .trim()
                .parse()?;
            assert!(timing.is_finite() && timing > 0.0);
        }
    }
    Ok(())
}
