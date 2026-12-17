//! Shared platform workflows, LF checkout, and repository-tool skips.
use std::{
    fs,
    io::ErrorKind,
    path::{Path, PathBuf},
    process::Command,
};

const TESTS_PIN: &str = "ricemath/ricemath-beams/.github/workflows/platform-tests.yml@6cf2475ec82d46cb8d273a26d73ce2a2e5d3d3cb";
const WHEELS_PIN: &str = "ricemath/ricemath-beams/.github/workflows/platform-wheels.yml@6cf2475ec82d46cb8d273a26d73ce2a2e5d3d3cb";
const PYTHON_SKIP: &str = "SKIPPED: repository pin checks require python3, which is not installed";
const GIT_SKIP: &str = "SKIPPED: line-end checks require git, which is not installed";

fn root() -> &'static Path {
    Path::new(env!("CARGO_MANIFEST_DIR"))
}

fn read_repo(relative: &str) -> String {
    fs::read_to_string(root().join(relative)).unwrap_or_else(|error| {
        panic!("cannot read {relative}: {error}");
    })
}

enum ToolRun {
    Ran,
    Skipped(&'static str),
}

fn run_tool(program: &str, args: &[&str], skip_reason: &'static str) -> ToolRun {
    match Command::new(program).args(args).current_dir(root()).output() {
        Err(error) if error.kind() == ErrorKind::NotFound => ToolRun::Skipped(skip_reason),
        Err(error) => panic!("cannot run {program}: {error}"),
        Ok(output) if output.status.success() => ToolRun::Ran,
        Ok(output) => panic!(
            "{program} failed: {}",
            String::from_utf8_lossy(&output.stderr)
        ),
    }
}

fn assert_pinned_call(text: &str, pin: &str) {
    let line = text
        .lines()
        .find(|line| line.contains(pin))
        .unwrap_or_else(|| panic!("missing shared workflow {pin}"));
    assert!(
        line.trim_start().starts_with("uses: "),
        "shared workflow call must be a uses line: {line}"
    );
    assert!(
        line.contains("# "),
        "shared workflow pin needs a full commit comment: {line}"
    );
    assert!(!text.contains("macos-13"), "retired runner");
    assert!(!text.contains("macos-14"), "retired runner");
}

// Given release-ci.yml, when it is read, then its test job calls the shared workflow.
#[test]
fn release_ci_calls_the_shared_test_workflow() {
    let text = read_repo(".github/workflows/release-ci.yml");
    assert!(text.contains("tags: ['v*']"));
    assert!(text.contains("workflow_dispatch:"));
    assert_pinned_call(&text, TESTS_PIN);
    assert!(text.contains("crate-name: ricemath-fluid-friction"));
    assert!(text.contains("c-library-package: ricemath-fluid-friction-capi"));
    assert!(text.contains("wasm-package: ricemath-fluid-friction-wasm"));
    assert!(!text.contains("\n    runs-on:"));
}

// Given wheels.yml, when it is read, then the build job calls the shared workflow.
#[test]
fn wheels_calls_the_shared_wheel_workflow_and_keeps_publish() {
    let text = read_repo(".github/workflows/wheels.yml");
    assert!(text.contains("tags: [\"py-v*\"]"));
    assert!(text.contains("workflow_dispatch:"));
    let (wheels, publish) = text
        .split_once("\n  publish:\n")
        .expect("publish job");
    assert_pinned_call(wheels, WHEELS_PIN);
    assert!(wheels.contains("python-package: pyrmathfluidfriction"));
    assert!(wheels.contains("library-stem: ricemath_fluid_friction_capi"));
    assert!(wheels.contains("replay-results-variable: RICEMATH_FLUID_FRICTION_RESULTS"));
    assert!(!wheels.contains("pip install"));
    for required in [
        "name: publish to PyPI\n",
        "needs: [wheels]\n",
        "startsWith(github.ref, 'refs/tags/py-v')",
        "runs-on: ubuntu-24.04\n",
        "name: pypi\n",
        "url: https://pypi.org/p/pyrmathfluidfriction\n",
        "id-token: write\n",
        "pattern: wheels-*\n",
        "merge-multiple: true\n",
        "path: dist\n",
        "python/pyproject.toml",
        "${GITHUB_REF_NAME#py-v}",
        "pyrmathfluidfriction-*",
        "pypa/gh-action-pypi-publish@7245906fb61fa33a13554f9d5fb856fe61758086 # v1.14.3",
        "packages-dir: dist\n",
    ] {
        assert!(publish.contains(required), "publish job changed: {required}");
    }
}

fn attributes_files() -> Vec<PathBuf> {
    [".gitattributes", ".github/.gitattributes"]
        .into_iter()
        .map(|relative| root().join(relative))
        .filter(|path| path.is_file())
        .collect()
}

fn assert_attributes(text: &str) {
    assert!(text.lines().any(|line| line == "* text=auto eol=lf"));
    for kind in [
        "*.png", "*.jpg", "*.jpeg", "*.gif", "*.ico", "*.pdf", "*.wasm", "*.zip", "*.gz",
        "*.a", "*.lib", "*.so", "*.dylib", "*.dll", "*.exe",
    ] {
        assert!(
            text.lines().any(|line| line == format!("{kind} binary")),
            "missing binary type {kind}"
        );
    }
}

// Given the attributes file, when git reads a text path, then the line end is LF.
#[test]
fn text_files_use_lf_line_ends() {
    let files = attributes_files();
    assert!(!files.is_empty(), "missing .gitattributes");
    for path in &files {
        assert_attributes(&fs::read_to_string(path).expect("read attributes"));
    }
    let selected = files
        .iter()
        .find(|path| path.ends_with(".gitattributes"))
        .expect("attributes path");
    let relative = selected
        .strip_prefix(root())
        .expect("attributes under the repository");
    match run_tool(
        "git",
        &[
            "-c",
            &format!("core.attributesFile={}", relative.display()),
            "check-attr",
            "eol",
            "--",
            "src/lib.rs",
        ],
        GIT_SKIP,
    ) {
        ToolRun::Skipped(reason) => {
            assert!(reason.contains("git"));
            eprintln!("{reason}");
        }
        ToolRun::Ran => {
            let output = Command::new("git")
                .args([
                    "-c",
                    &format!("core.attributesFile={}", relative.display()),
                    "check-attr",
                    "eol",
                    "--",
                    "src/lib.rs",
                ])
                .current_dir(root())
                .output()
                .expect("git check-attr");
            let text = String::from_utf8_lossy(&output.stdout);
            assert!(
                output.status.success() && text.contains("eol: lf"),
                "git did not select LF: {text}"
            );
        }
    }
}

// Given no Python, when a repository pin check runs, then it skips with a reason.
#[test]
fn repository_pin_check_skips_when_python_is_missing() {
    let missing = "python3-missing-for-repository-check";
    match run_tool(
        missing,
        &["-I", "tools/check_action_pins.py", ".github/workflows"],
        PYTHON_SKIP,
    ) {
        ToolRun::Skipped(reason) => {
            assert!(reason.starts_with("SKIPPED:"));
            assert!(reason.contains("python3"));
            eprintln!("{reason}");
        }
        ToolRun::Ran => panic!("{missing} must not exist"),
    }
}

// Given Python, when the repository pin check runs, then it runs. Without Python it skips.
#[test]
fn repository_pin_check_runs_or_skips_with_a_reason() {
    match run_tool(
        "python3",
        &["-I", "tools/check_action_pins.py", ".github/workflows"],
        PYTHON_SKIP,
    ) {
        ToolRun::Ran => {}
        ToolRun::Skipped(reason) => {
            assert!(reason.starts_with("SKIPPED:"));
            eprintln!("{reason}");
        }
    }
}

// Given library tests, when they are read, then they do not skip for a missing tool.
#[test]
fn library_tests_do_not_skip() {
    for name in ["colebrook.rs", "laminar.rs", "pressure.rs", "dispatch.rs"] {
        let text = read_repo(&format!("tests/{name}"));
        assert!(!text.contains("SKIPPED"), "{name} skips");
        assert!(!text.contains("python3"), "{name} needs Python");
        assert!(!text.contains("Command::new(\"git\")"), "{name} needs git");
    }
}

// Given every workflow, when it is read, then it names no retired macOS runner.
#[test]
fn workflows_name_no_retired_macos_runner() {
    let dir = root().join(".github/workflows");
    let mut names = fs::read_dir(&dir)
        .expect("workflows")
        .map(|entry| entry.expect("workflow entry").path())
        .filter(|path| path.extension().is_some_and(|ext| ext == "yml"))
        .collect::<Vec<_>>();
    names.sort();
    assert!(names.len() > 1);
    for path in names {
        let text = fs::read_to_string(&path).expect("workflow text");
        assert!(!text.contains("macos-13"), "{}", path.display());
        assert!(!text.contains("macos-14"), "{}", path.display());
    }
}
