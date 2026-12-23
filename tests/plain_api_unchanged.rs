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
fn plain_signatures_and_result_bits_are_unchanged() -> Result<(), Box<dyn core::error::Error>> {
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
