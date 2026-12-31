//! Plain-call compatibility pins. Regenerate deliberately with:
//! `cargo bench --offline --locked -j 2 --bench plain_calls -- --pin > tests/data/plain_api.txt`
//! Tests only read the data. These are compatibility bits, not independent accuracy oracles.
mod plain_api_support;

use plain_api_support::{Rows, signatures, snapshot};
use std::{fs, path::Path};

fn require_pins(pinned: &Rows, actual: &Rows) -> Result<(), String> {
    for (name, expected) in pinned {
        match actual.get(name) {
            Some(value) if value == expected => (),
            Some(value) => return Err(format!("{name}: changed: {expected} -> {value}")),
            None => return Err(format!("{name}: missing")),
        }
    }
    Ok(())
}

#[test]
fn libm_version_is_exactly_pinned() -> Result<(), Box<dyn core::error::Error>> {
    // Given Cargo.toml, when the libm dependency is read, then it pins the shared exact version.
    let root = Path::new(env!("CARGO_MANIFEST_DIR"));
    let manifest = fs::read_to_string(root.join("Cargo.toml"))?;
    let line = manifest
        .lines()
        .find(|line| line.trim_start().starts_with("libm ="))
        .ok_or("missing libm dependency")?;
    assert_eq!(
        line.split_once('=')
            .ok_or("malformed libm dependency")?
            .1
            .trim(),
        "\"=0.2.16\""
    );
    Ok(())
}

#[test]
fn plain_signatures_and_result_bits_are_unchanged() -> Result<(), Box<dyn core::error::Error>> {
    // Given recorded pins, when plain calls and declarations are read, then each pin is unchanged.
    let root = Path::new(env!("CARGO_MANIFEST_DIR"));
    let text = fs::read_to_string(root.join("tests/data/plain_api.txt"))?;
    let mut pinned = Rows::new();
    for line in text.lines().filter(|line| !line.starts_with('#')) {
        let (key, value) = line.split_once('\t').ok_or("malformed pin")?;
        assert!(
            pinned.insert(key.to_owned(), value.to_owned()).is_none(),
            "duplicate {key}"
        );
    }
    assert!(!pinned.is_empty(), "missing plain API pins");
    require_pins(&pinned, &snapshot(root)?)?;
    Ok(())
}

#[test]
fn changed_or_missing_pins_name_the_function_and_additions_are_allowed() -> Result<(), String> {
    // Given changed or missing pins, when checked, then the error names the function.
    let pinned = Rows::from([("bits:laminar:f64:0".into(), "1234".into())]);
    let changed = Rows::from([("bits:laminar:f64:0".into(), "1235".into())]);
    for actual in [changed, Rows::new()] {
        let error = require_pins(&pinned, &actual)
            .err()
            .ok_or("accepted mutation")?;
        assert!(error.contains("laminar"));
    }
    let signatures = Rows::from([("rust:laminar".into(), "pub fn laminar(re: T)".into())]);
    assert!(require_pins(&signatures, &Rows::new()).is_err());
    let changed_signature = Rows::from([("rust:laminar".into(), "pub fn laminar(re: f64)".into())]);
    let error = require_pins(&signatures, &changed_signature)
        .err()
        .ok_or("accepted signature mutation")?;
    assert!(error.contains("laminar"));
    let mut extended = pinned.clone();
    extended.insert("new_function".into(), "new signature".into());
    require_pins(&pinned, &extended)
}

#[test]
fn uncertainty_table_covers_every_public_function() -> Result<(), Box<dyn core::error::Error>> {
    let root = Path::new(env!("CARGO_MANIFEST_DIR"));
    // Given the scope page, when compared with public declarations, then every function has a decision.
    let doc = fs::read_to_string(root.join("docs/uncertainty-scope.md"))?;
    for key in signatures(root)?.keys() {
        let row = format!("| `{key}` |");
        let line = doc
            .lines()
            .find(|line| line.starts_with(&row))
            .ok_or_else(|| format!("missing scope row {key}"))?;
        assert!(
            line.contains("| in scope |") || line.contains("| out: "),
            "missing scope decision: {key}"
        );
    }
    Ok(())
}

#[test]
fn baseline_samples_every_scalar_in_both_precisions() -> Result<(), Box<dyn core::error::Error>> {
    let root = Path::new(env!("CARGO_MANIFEST_DIR"));
    let current = snapshot(root)?;
    let pinned = fs::read_to_string(root.join("tests/data/plain_api.txt"))?;
    for (key, signature) in signatures(root)? {
        if key.starts_with("rust:") && signature.contains("-> Result<T, Error>") {
            let name = key.rsplit("::").next().ok_or("missing function name")?;
            for ty in ["f64", "f32"] {
                let prefix = format!("bits:{ty}:{name}:");
                let count = current
                    .keys()
                    .filter(|key| key.starts_with(&prefix))
                    .count();
                // New functions need no bit pin yet; every baseline scalar has three samples.
                if pinned
                    .lines()
                    .any(|line| line.starts_with(&format!("{key}\t")))
                {
                    assert!(count >= 3, "{name}: missing {ty} scalar samples");
                    assert!(
                        pinned
                            .lines()
                            .filter(|line| line.starts_with(&prefix))
                            .count()
                            >= 3,
                        "{name}: incomplete {ty} baseline"
                    );
                }
            }
        }
    }
    Ok(())
}
