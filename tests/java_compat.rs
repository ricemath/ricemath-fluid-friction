//! Checks that the Java compatibility proofs exist, are run by the gate and are written in the README.

fn read(path: &str) -> String {
    std::fs::read_to_string(format!("{}/{path}", env!("CARGO_MANIFEST_DIR"))).unwrap()
}

#[test]
fn gate_runs_the_reference_replay() {
    let gate = read("tools/gate.sh");
    assert!(gate.contains("PropagateTest ReferenceReplayTest"));
    assert!(gate.contains("javac --release 22 -Xlint:all -Werror"));
}

#[test]
fn replay_reads_the_reference_table() {
    let t = read("java/src/test/java/com/ricemath/fluidfriction/ReferenceReplayTest.java");
    assert!(t.contains("uncertain_reference.tsv"));
    assert!(t.contains("doubleToRawLongBits"));
    assert!(t.contains("Propagate"));
}

#[test]
fn readme_puts_the_plain_example_first() {
    let r = read("java/README.md");
    let example = r.find("## Example").unwrap();
    let measured = r.find("## Measured inputs").unwrap();
    assert!(measured > example);
    let opening = r[example..measured].to_lowercase();
    assert!(!opening.contains("uncertain") && !opening.contains("deviation"));
    assert!(r.contains("Plain calls do not change."));
}
