//! Tests of `tools/bibliography.py --check` on a small sample tree: each failure the check must find.

use std::fs;
use std::path::{Path, PathBuf};
use std::process::Command;

const WORKS: &str = "[p2000]\nkind = \"paper\"\nauthors = [\"Doe, J.\"]\ntitle = \"A paper\"\nyear = 2000\nchecked = \"no\"\n\n[fl]\nkind = \"code\"\nauthors = [\"Roe, R.\"]\ntitle = \"A code\"\nchecked = \"no\"\n";
const FUNCS: &str = "[\"foo\"]\nkind = \"published\"\nmethod = \"docs/methods/m.md#foo\"\nrefs = [ { work = \"p2000\", locator = \"p. 3\", read = \"direct\", role = \"formula\" } ]\n";
const SRC: &str = "/// Gives x.\npub fn foo(x: f64) -> f64 {\n    x\n}\n";


/// True when the package has its `tools/` folder. The unpacked crate file has none: then the
/// test prints one line and ends. When the folder is there, the tool must be there too.
fn tool_dir_present() -> bool {
    let tools = Path::new(env!("CARGO_MANIFEST_DIR")).join("tools");
    if !tools.is_dir() {
        eprintln!("skipped: no tools/ folder in the unpacked crate");
        return false;
    }
    assert!(
        tools.join("bibliography.py").is_file(),
        "tools/ is present but tools/bibliography.py is missing"
    );
    true
}

struct Sample {
    root: PathBuf,
}

impl Sample {
    fn new(name: &str) -> Self {
        let root = std::env::temp_dir().join(format!("bib-sample-{}-{name}", std::process::id()));
        let _ = fs::remove_dir_all(&root);
        let s = Self { root };
        s.put("src/lib.rs", "pub mod m;\n");
        s.put("src/m.rs", SRC);
        s.put(
            "spec/foo.yaml",
            "name: foo\ncitations:\n  - source: \"Doe\"\n    work: p2000\n    read: direct\n",
        );
        s.put("docs/bibliography/works.toml", WORKS);
        s.put("docs/bibliography/functions.toml", FUNCS);
        s.put("docs/bibliography/first-gaps.txt", "foo\nbar\n");
        s.put("docs/missing-citations.txt", "");
        s.put("docs/methods/m.md", "# M\n\n## foo\n\nText.\n");
        s.put("README.md", "# R\n\n## Sources\n\nText.\n");
        let w = s.run("--write");
        assert!(w.0, "write failed: {}", w.1);
        s
    }
    fn put(&self, rel: &str, text: &str) {
        let p = self.root.join(rel);
        let made = p.parent().is_some_and(|d| fs::create_dir_all(d).is_ok());
        assert!(made && fs::write(p, text).is_ok(), "cannot write {rel}");
    }
    fn run(&self, flag: &str) -> (bool, String) {
        let tool = Path::new(env!("CARGO_MANIFEST_DIR")).join("tools/bibliography.py");
        let Ok(out) = Command::new("python3")
            .arg("-I")
            .arg(tool)
            .arg(flag)
            .arg("--root")
            .arg(&self.root)
            .output()
        else {
            return (false, "python3 did not run".to_string());
        };
        (
            out.status.success(),
            String::from_utf8_lossy(&out.stderr).into_owned(),
        )
    }
    fn fails(&self, needle: &str) {
        let (ok, err) = self.run("--check");
        assert!(!ok, "check passed but must fail with {needle}");
        assert!(err.contains(needle), "stderr lacks {needle}: {err}");
    }
}

impl Drop for Sample {
    fn drop(&mut self) {
        let _ = fs::remove_dir_all(&self.root);
    }
}

#[test]
fn sample_passes() {
    if !tool_dir_present() {
        return;
    }
    let s = Sample::new("pass");
    assert!(s.run("--check").0);
}

#[test]
fn new_public_function_without_entry_fails_and_is_named() {
    if !tool_dir_present() {
        return;
    }
    let s = Sample::new("noentry");
    s.put(
        "src/m.rs",
        &format!("{SRC}\npub fn bar(x: f64) -> f64 {{\n    x\n}}\n"),
    );
    s.fails("bar: public function with no entry");
}

#[test]
fn gap_name_not_in_first_gaps_fails() {
    if !tool_dir_present() {
        return;
    }
    let s = Sample::new("firstgaps");
    s.put(
        "src/m.rs",
        &format!("{SRC}\npub fn baz(x: f64) -> f64 {{\n    x\n}}\n"),
    );
    s.put("docs/missing-citations.txt", "baz\tnext part\n");
    s.fails("baz: gap name is not in first-gaps.txt");
}

#[test]
fn function_with_read_none_must_be_in_gap_list() {
    if !tool_dir_present() {
        return;
    }
    let s = Sample::new("readnone");
    s.put(
        "docs/bibliography/functions.toml",
        &FUNCS.replace("\"direct\"", "\"none\""),
    );
    s.put("src/m.rs", SRC);
    s.fails("foo: incomplete");
    s.put("docs/missing-citations.txt", "foo\tnobody read it\n");
    s.put("spec/foo.yaml", "name: foo\n");
    assert!(s.run("--write").0);
    let (ok, err) = s.run("--check");
    assert!(ok, "{err}");
}

#[test]
fn complete_function_in_gap_list_fails() {
    if !tool_dir_present() {
        return;
    }
    let s = Sample::new("completegap");
    s.put("docs/missing-citations.txt", "foo\tnext part\n");
    s.fails("foo: complete function is in docs/missing-citations.txt");
}

#[test]
fn name_not_in_src_fails() {
    if !tool_dir_present() {
        return;
    }
    let s = Sample::new("nosrc");
    s.put(
        "docs/bibliography/functions.toml",
        &format!("{FUNCS}\n[\"ghost\"]\nkind = \"same-as\"\nof = \"foo\"\n"),
    );
    s.fails("ghost: does not exist");
}

#[test]
fn ref_naming_no_work_fails() {
    if !tool_dir_present() {
        return;
    }
    let s = Sample::new("nowork");
    s.put(
        "docs/bibliography/functions.toml",
        &FUNCS.replace("p2000", "nobody1"),
    );
    s.fails("names no work `nobody1`");
}

#[test]
fn via_without_a_work_key_fails() {
    if !tool_dir_present() {
        return;
    }
    let s = Sample::new("novia");
    s.put(
        "docs/bibliography/functions.toml",
        &FUNCS.replace("\"direct\"", "\"via\""),
    );
    s.fails("`via` is not a work key");
}

#[test]
fn direct_ref_without_locator_fails() {
    if !tool_dir_present() {
        return;
    }
    let s = Sample::new("noloc");
    s.put(
        "docs/bibliography/functions.toml",
        &FUNCS.replace("locator = \"p. 3\", ", ""),
    );
    s.fails("has no locator");
}

#[test]
fn missing_heading_fails() {
    if !tool_dir_present() {
        return;
    }
    let s = Sample::new("nohead");
    s.put("docs/methods/m.md", "# M\n\n## other\n");
    s.fails("foo: method heading missing");
}

#[test]
fn written_file_that_differs_fails() {
    if !tool_dir_present() {
        return;
    }
    let s = Sample::new("differs");
    let text = fs::read_to_string(s.root.join("src/m.rs")).unwrap();
    s.put("src/m.rs", &text.replace("/// # References", "/// # Other"));
    s.fails("m.rs: differs from the `--write` output");
}

#[test]
fn made_files_are_written_and_not_compared() {
    if !tool_dir_present() {
        return;
    }
    let s = Sample::new("made");
    s.put("docs/bibliography/works.bib", "hand edit\n");
    s.put("docs/pages/bibliography.md", "hand edit\n");
    assert!(s.run("--check").0);
    let bib = fs::read_to_string(s.root.join("docs/bibliography/works.bib")).unwrap();
    assert!(bib.contains("A paper"), "{bib}");
}

#[test]
fn spec_that_says_more_than_the_register_fails() {
    if !tool_dir_present() {
        return;
    }
    let s = Sample::new("specread");
    s.put(
        "docs/bibliography/functions.toml",
        &FUNCS.replace("\"direct\"", "\"none\""),
    );
    s.put("docs/missing-citations.txt", "foo\tnobody read it\n");
    assert!(s.run("--write").0);
    s.fails("says read direct; the register says less");
}
