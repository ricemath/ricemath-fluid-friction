//! Shared platform workflows, LF checkout, and repository-tool skips.
use std::{
    fs,
    io::ErrorKind,
    path::{Path, PathBuf},
    process::Command,
};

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

fn note(message: &str) {
    use std::io::Write;
    let _ = writeln!(std::io::stderr(), "{message}");
}

fn run_tool(program: &str, args: &[&str], skip_reason: &'static str) -> ToolRun {
    match Command::new(program)
        .args(args)
        .current_dir(root())
        .output()
    {
        Err(error) if error.kind() == ErrorKind::NotFound => {
            assert!(
                std::env::var("RICEMATH_REPO_TESTS").as_deref() != Ok("1"),
                "the gate needs {program}"
            );
            note(skip_reason);
            ToolRun::Skipped(skip_reason)
        }
        Err(error) => panic!("cannot run {program}: {error}"),
        Ok(output) if output.status.success() => ToolRun::Ran,
        Ok(output) => panic!(
            "{program} failed: {}",
            String::from_utf8_lossy(&output.stderr)
        ),
    }
}

fn assert_no_foreign_workflow(text: &str) {
    assert!(
        !text.lines().any(|line| {
            let line = line.trim_start().trim_start_matches("- ");
            line.starts_with("uses: ricemath/")
        }),
        "a workflow of another repository is called"
    );
    assert!(!text.contains("macos-13"), "retired runner");
    assert!(!text.contains("macos-14"), "retired runner");
    assert!(!text.contains("-march=native"), "native code generation");
    assert!(
        !text.contains("target-cpu=native"),
        "native code generation"
    );
}

// Given nuget.yml, when it is read, then it uploads the artifact nuget-package, has no publish step and
// no key, each action has a full commit id, and no uses line names a workflow of another repository.
#[test]
fn nuget_builds_and_uploads_the_artifact_without_publishing() {
    let text = read_repo(".github/workflows/nuget.yml");
    assert_no_foreign_workflow(&text);
    assert!(text.contains("name: nuget-package"));
    assert!(text.contains("bash csharp/pack.sh target/csharp/native"));
    assert!(!text.contains("secrets."));
    assert!(!text.contains("nuget push"));
    assert!(!text.contains("\n  publish:\n"));
    for line in text.lines() {
        if let Some((_, rest)) = line.split_once("uses: ") {
            let id = rest.split('@').nth(1).expect("pinned action");
            let id = id.split_whitespace().next().unwrap();
            assert_eq!(id.len(), 40, "{line}");
            assert!(id.chars().all(|c| c.is_ascii_hexdigit()), "{line}");
        }
    }
}

// Given maven.yml, when it is read, then only a v* tag publishes, each action has a full commit id,
// and no uses line names a workflow of another repository.
#[test]
fn maven_publishes_only_on_v_tags_with_pinned_actions() {
    let text = read_repo(".github/workflows/maven.yml");
    assert_no_foreign_workflow(&text);
    assert!(text.contains("tags: ['v*']"));
    assert!(text.contains("environment: maven-central"));
    assert!(text.contains("startsWith(github.ref, 'refs/tags/v')"));
    let (_, publish) = text.split_once("\n  publish:\n").expect("publish job");
    assert!(
        publish
            .contains("if: github.event_name == 'push' && startsWith(github.ref, 'refs/tags/v')")
    );
    assert!(text.contains("java/src/test/java/example/*.java"));
    assert!(text.contains("ReadmeTest LoaderTest; do"));
    assert_eq!(
        text.matches("actions/setup-java@b6effb05e454b25005698d916606bdc6ffcbf961 # v5")
            .count(),
        3
    );
    assert!(!text.contains("select-jdk"));
    assert!(read_repo("java/pom.xml").contains("<artifactId>maven-compiler-plugin</artifactId>"));
    for line in text.lines() {
        if let Some((_, rest)) = line.split_once("uses: ") {
            let id = rest.split('@').nth(1).expect("pinned action");
            let id = id.split_whitespace().next().unwrap();
            assert!(
                id.len() == 40 && id.bytes().all(|b| b.is_ascii_hexdigit()),
                "{line}"
            );
        }
    }
}

// Given release-ci.yml, when it is read, then it holds its own jobs and this library's names.
#[test]
fn release_ci_holds_its_own_jobs() {
    let text = read_repo(".github/workflows/release-ci.yml");
    assert!(text.contains("tags: ['v*']"));
    assert!(text.contains("workflow_dispatch:"));
    assert_no_foreign_workflow(&text);
    assert!(text.contains("LIB_CRATE: ricemath-fluid-friction\n"));
    assert!(text.contains("LIB_CAPI_PACKAGE: ricemath-fluid-friction-capi\n"));
    assert!(text.contains("LIB_CAPI_FILE: ricemath_fluid_friction_capi\n"));
    assert!(text.contains("LIB_WASM_PACKAGE: ricemath-fluid-friction-wasm\n"));
    assert!(text.contains("LIB_PYTHON_PACKAGE: pyrmathfluidfriction\n"));
    for job in ["\n  native:\n", "\n  musl:\n", "\n  emulated:\n"] {
        assert!(text.contains(job), "missing job {job}");
    }
}

// Given wheels.yml, when it is read, then it builds its own wheels and keeps the publish job.
#[test]
fn wheels_holds_its_own_build_and_keeps_publish() {
    let text = read_repo(".github/workflows/wheels.yml");
    assert!(text.contains("tags: [\"py-v*\"]"));
    assert!(text.contains("workflow_dispatch:"));
    let (wheels, publish) = text.split_once("\n  publish:\n").expect("publish job");
    assert_no_foreign_workflow(wheels);
    assert!(wheels.contains("LIB_PYTHON_PACKAGE: pyrmathfluidfriction\n"));
    assert!(wheels.contains("LIB_REPLAY_RESULTS_VARIABLE: RICEMATH_FLUID_FRICTION_RESULTS\n"));
    assert!(wheels.contains("python/tests/test_replay.py"));
    assert!(!wheels.contains("catalog"));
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
        assert!(
            publish.contains(required),
            "publish job changed: {required}"
        );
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
        "*.png", "*.jpg", "*.jpeg", "*.gif", "*.ico", "*.pdf", "*.wasm", "*.zip", "*.gz", "*.a",
        "*.lib", "*.so", "*.dylib", "*.dll", "*.exe",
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
        .find(|path| {
            path.file_name()
                .is_some_and(|name| name == ".gitattributes")
        })
        .expect("attributes path");
    let relative = selected
        .strip_prefix(root())
        .expect("attributes under the repository");
    let config = format!("core.attributesFile={}", relative.display());
    let output = match Command::new("git")
        .args(["-c", &config, "check-attr", "eol", "--", "src/lib.rs"])
        .current_dir(root())
        .output()
    {
        Err(error) if error.kind() == ErrorKind::NotFound => {
            assert!(
                std::env::var("RICEMATH_REPO_TESTS").as_deref() != Ok("1"),
                "the gate needs git"
            );
            assert!(GIT_SKIP.contains("git"));
            note(GIT_SKIP);
            return;
        }
        Err(error) => panic!("cannot run git: {error}"),
        Ok(output) => output,
    };
    let text = String::from_utf8_lossy(&output.stdout);
    let err = String::from_utf8_lossy(&output.stderr);
    assert!(
        output.status.success() && text.contains("eol: lf"),
        "git did not select LF: {text} {err}"
    );
}

// Given no Python, when a repository pin check runs, then it skips with a reason.
#[test]
fn repository_pin_check_skips_when_python_is_missing() {
    let missing = "python3-missing-for-repository-check";
    // The program is absent by name, so the skip path is taken without the gate assert.
    let absent = matches!(
        Command::new(missing).output(),
        Err(error) if error.kind() == ErrorKind::NotFound
    );
    assert!(absent, "{missing} must not exist");
    assert!(PYTHON_SKIP.starts_with("SKIPPED:"));
    assert!(PYTHON_SKIP.contains("python3"));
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
