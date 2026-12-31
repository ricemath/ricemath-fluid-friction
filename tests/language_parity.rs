//! Given language gap lists, when separate languages finish functions, then writes stay independent.

use std::fs;
use std::path::{Path, PathBuf};
use std::process::Command;

const HEADER: &str =
    "# Functions of the C header that this language does not have yet. Write them; add no line.\n";

struct Tree(PathBuf);

impl Tree {
    fn new(name: &str) -> Option<Self> {
        let repository = Path::new(env!("CARGO_MANIFEST_DIR"));
        let tool = repository.join("tools/check_language_functions.py");
        assert!(tool.is_file() || !repository.join(".git").exists());
        if !tool.is_file() {
            return None;
        }
        let root = repository.join(format!(
            "target/language_parity_{name}_{}",
            std::process::id()
        ));
        fs::create_dir_all(root.join("tools")).unwrap();
        fs::copy(tool, root.join("tools/check_language_functions.py")).unwrap();
        let tree = Self(root);
        tree.put(
            "capi/include/example.h",
            "double rm_laminar(double re);\ndouble rm_moody(double re);\n",
        );
        tree.put("python/api.py", "");
        tree.put("go/api.go", "");
        Some(tree)
    }

    fn put(&self, path: &str, text: &str) {
        let path = self.0.join(path);
        fs::create_dir_all(path.parent().unwrap()).unwrap();
        fs::write(path, text).unwrap();
    }

    fn run(&self, args: &[&str]) -> (bool, String) {
        let out = Command::new("python3")
            .arg("-I")
            .arg(self.0.join("tools/check_language_functions.py"))
            .args(args)
            .output()
            .unwrap();
        (
            out.status.success(),
            String::from_utf8_lossy(&[out.stdout, out.stderr].concat()).into_owned(),
        )
    }

    fn good(&self, args: &[&str]) {
        let (ok, text) = self.run(args);
        assert!(ok, "{text}");
    }

    fn bytes(&self, language: &str) -> Vec<u8> {
        fs::read(self.0.join(format!("tools/language_gaps/{language}.txt"))).unwrap()
    }

    fn git(&self, args: &[&str]) -> String {
        let out = Command::new("git")
            .arg("-C")
            .arg(&self.0)
            .args([
                "-c",
                "user.name=Test",
                "-c",
                "user.email=test@example.invalid",
                "-c",
                "commit.gpgsign=false",
                "-c",
                "core.hooksPath=/dev/null",
            ])
            .args(args)
            .output()
            .unwrap();
        assert!(
            out.status.success(),
            "{}",
            String::from_utf8_lossy(&out.stderr)
        );
        String::from_utf8(out.stdout).unwrap().trim().to_owned()
    }
}

impl Drop for Tree {
    fn drop(&mut self) {
        fs::remove_dir_all(&self.0).unwrap();
    }
}

#[test]
fn separates_languages_and_preserves_other_files() {
    // Given two languages missing the same functions, when initialized, then each has a sorted file.
    let Some(tree) = Tree::new("writes") else {
        return;
    };
    tree.good(&["--write"]);
    let expected = format!("{HEADER}laminar\nmoody\n");
    assert_eq!(tree.bytes("python"), expected.as_bytes());
    assert_eq!(tree.bytes("go"), expected.as_bytes());
    // Given a completed function, when checked and written, then only its language list changes.
    tree.put("python/api.py", "laminar\n");
    let (ok, text) = tree.run(&[]);
    assert!(
        !ok && text.contains("python: laminar is there: run --write"),
        "{text}"
    );
    let go = tree.bytes("go");
    let go_path = tree.0.join("tools/language_gaps/go.txt");
    let modified = fs::metadata(&go_path).unwrap().modified().unwrap();
    tree.good(&["--write"]);
    assert_eq!(tree.bytes("python"), format!("{HEADER}moody\n").as_bytes());
    assert_eq!(tree.bytes("go"), go);
    assert_eq!(
        fs::metadata(&go_path).unwrap().modified().unwrap(),
        modified
    );
    // Given a previously removed gap, when the source loses it, then --write cannot add it back.
    tree.put("python/api.py", "");
    let (ok, text) = tree.run(&["--write"]);
    assert!(!ok && text.contains("python: laminar is absent"), "{text}");
    assert_eq!(tree.bytes("python"), format!("{HEADER}moody\n").as_bytes());
    tree.put("python/api.py", "laminar moody\n");
    tree.good(&["--write"]);
    assert!(!tree.0.join("tools/language_gaps/python.txt").exists());
    // Given no file for a complete language, when a new gap appears, then it is still refused.
    tree.put("python/api.py", "");
    let (ok, text) = tree.run(&["--write"]);
    assert!(!ok && text.contains("python: moody is absent"), "{text}");
    assert!(!tree.0.join("tools/language_gaps/python.txt").exists());
    assert_eq!(tree.bytes("go"), go);
}

#[test]
fn rejects_wrong_names_and_legacy_lists() {
    let Some(tree) = Tree::new("invalid") else {
        return;
    };
    tree.good(&["--write"]);
    for name in ["unknown.txt", "python.md"] {
        tree.put(&format!("tools/language_gaps/{name}"), "laminar\n");
        for mode in [vec![], vec!["--write"]] {
            let (ok, text) = tree.run(&mode);
            assert!(!ok && text.contains(name), "{text}");
        }
        fs::remove_file(tree.0.join(format!("tools/language_gaps/{name}"))).unwrap();
    }
    tree.put("tools/language_gaps.txt", "laminar: python go\n");
    for mode in [vec![], vec!["--write"]] {
        let (ok, text) = tree.run(&mode);
        assert!(
            !ok && text.contains("git rm tools/language_gaps.txt")
                && text.contains("python3 -I tools/check_language_functions.py --write"),
            "{text}"
        );
    }
}

#[test]
fn retains_exception_and_gap_validation() {
    let Some(tree) = Tree::new("strict") else {
        return;
    };
    tree.good(&["--write"]);
    tree.put(
        "docs/language-coverage.md",
        "| python | laminar | later |\n",
    );
    let (ok, text) = tree.run(&[]);
    assert!(!ok && text.contains("this is no reason: later"), "{text}");
    tree.put("python/api.py", "laminar\n");
    tree.put(
        "docs/language-coverage.md",
        "| python | laminar | unavailable representation |\n",
    );
    let (ok, text) = tree.run(&[]);
    assert!(
        !ok && text.contains("the exception is not necessary"),
        "{text}"
    );
    tree.put("docs/language-coverage.md", "");
    tree.put("tools/language_gaps/go.txt", &format!("{HEADER}moody\n"));
    let (ok, text) = tree.run(&[]);
    assert!(!ok && text.contains("go: laminar is absent"), "{text}");
}

#[test]
fn independent_language_completions_merge() {
    if Command::new("git").arg("--version").output().is_err() {
        eprintln!("SKIPPED: git is absent");
        return;
    }
    let Some(tree) = Tree::new("merge") else {
        return;
    };
    tree.good(&["--write"]);
    tree.git(&["init", "-q"]);
    tree.git(&["add", "."]);
    tree.git(&["commit", "-qm", "Initial lists"]);
    let base = tree.git(&["rev-parse", "HEAD"]);
    tree.git(&["checkout", "-qb", "python-completion"]);
    tree.put("python/api.py", "laminar\n");
    tree.good(&["--write"]);
    tree.git(&["add", "."]);
    tree.git(&["commit", "-qm", "Complete Python function"]);
    tree.git(&["checkout", "-qb", "go-completion", &base]);
    tree.put("go/api.go", "laminar\n");
    tree.good(&["--write"]);
    tree.git(&["add", "."]);
    tree.git(&["commit", "-qm", "Complete Go function"]);
    tree.git(&["merge", "--no-edit", "python-completion"]);
    tree.good(&[]);
    for language in ["python", "go"] {
        assert_eq!(tree.bytes(language), format!("{HEADER}moody\n").as_bytes());
    }
}

#[test]
fn documents_conflict_recovery() {
    // Given the contributor guidance, when a gap conflict occurs, then it names one regeneration command.
    let root = Path::new(env!("CARGO_MANIFEST_DIR"));
    if !root.join("tools/check_language_functions.py").is_file() {
        return;
    }
    for file in ["AGENTS.md", "docs/language-coverage.md"] {
        let text = fs::read_to_string(root.join(file)).unwrap();
        for instruction in [
            "tools/language_gaps/LANGUAGE.txt",
            "python3 -I tools/check_language_functions.py --write",
            "take the version of the base",
            "`git rm`",
            "Never join both sides",
        ] {
            assert!(text.contains(instruction), "{file}: missing {instruction}");
        }
    }
}
