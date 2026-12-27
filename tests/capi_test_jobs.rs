//! Repository check: every test file of `capi/tests/` runs in a platform job of
//! `release-ci.yml`, or is named in that workflow's list of exceptions with a reason.
use std::{fs, path::Path};

const WORKFLOW: &str = ".github/workflows/release-ci.yml";
const FULL_RUN: &str = "cargo test --release --locked -p \"$LIB_CAPI_PACKAGE\"";
const LOOP: &str = "for file in capi/tests/*.rs";
const EXCEPTIONS: &str = "LIB_CAPI_LEFT_OUT_EMULATED";
const JOBS: [&str; 3] = ["native", "musl", "emulated"];

/// The repository files are not in the unpacked package. Outside the gate such a test skips;
/// in the gate (`RICEMATH_REPO_TESTS=1`) a missing file is an error.
fn repo_present() -> bool {
    let present = Path::new(env!("CARGO_MANIFEST_DIR"))
        .join(WORKFLOW)
        .exists();
    assert!(
        present || std::env::var("RICEMATH_REPO_TESTS").as_deref() != Ok("1"),
        "the gate needs {WORKFLOW}"
    );
    present
}

fn read(relative: &str) -> String {
    fs::read_to_string(Path::new(env!("CARGO_MANIFEST_DIR")).join(relative))
        .unwrap_or_else(|error| panic!("cannot read {relative}: {error}"))
}

fn capi_test_stems() -> Vec<String> {
    let mut stems: Vec<String> =
        fs::read_dir(Path::new(env!("CARGO_MANIFEST_DIR")).join("capi/tests"))
            .expect("capi/tests exists")
            .filter_map(|entry| entry.ok().map(|e| e.path()))
            .filter(|p| p.extension().is_some_and(|x| x == "rs"))
            .filter_map(|p| p.file_stem().map(|s| s.to_string_lossy().into_owned()))
            .collect();
    stems.sort();
    stems
}

/// The text of one top-level job: from its header line to the next top-level key.
fn job_body(text: &str, name: &str) -> Result<String, String> {
    let mut body = String::new();
    let mut inside = false;
    for line in text.lines() {
        let is_key =
            line.starts_with("  ") && !line.starts_with("   ") && line.trim_end().ends_with(':');
        if inside && is_key {
            break;
        }
        if !inside && line == format!("  {name}:") {
            inside = true;
            continue;
        }
        if inside {
            body.push_str(line);
            body.push('\n');
        }
    }
    if inside {
        Ok(body)
    } else {
        Err(format!("missing job {name}"))
    }
}

/// Names listed in the workflow variable `var`, e.g. `LIB_CAPI_LEFT_OUT_EMULATED: 'measured_c'`.
fn listed(text: &str, var: &str) -> Vec<String> {
    let prefix = format!("{var}: '");
    text.lines()
        .find_map(|line| line.trim_start().strip_prefix(prefix.as_str()))
        .and_then(|rest| rest.strip_suffix('\''))
        .map(|names| names.split_whitespace().map(str::to_owned).collect())
        .unwrap_or_default()
}

/// The reason beside an excepted name: a comment line `# <name>: <reason>`.
fn has_reason(text: &str, name: &str) -> bool {
    let prefix = format!("# {name}:");
    text.lines().any(|line| {
        line.trim_start()
            .strip_prefix(prefix.as_str())
            .is_some_and(|reason| reason.trim().len() >= 20)
    })
}

/// Returns the stems that no platform job runs. An empty result means every file is covered.
fn uncovered(text: &str, stems: &[String]) -> Result<Vec<String>, String> {
    let mut missing: Vec<String> = stems.iter().cloned().collect();
    for job in JOBS {
        let body = job_body(text, job)?;
        let excepted = if job == "emulated" {
            listed(text, EXCEPTIONS)
        } else {
            Vec::new()
        };
        let full = body.contains(FULL_RUN);
        let looped = body.contains(LOOP);
        missing.retain(|stem| {
            let literal = body.contains(&format!("--test {stem}"));
            let covered = literal || full || (looped && !excepted.contains(stem));
            !covered
        });
    }
    Ok(missing)
}

#[test]
fn every_capi_test_file_runs_in_a_job_or_is_excepted_with_a_reason() {
    if !repo_present() {
        return;
    }
    let text = read(WORKFLOW);
    let stems = capi_test_stems();
    assert!(!stems.is_empty(), "no test files in capi/tests");
    let missing = uncovered(&text, &stems).unwrap_or_else(|e| panic!("{e}"));
    assert!(
        missing.is_empty(),
        "capi/tests files in no job and no exception: {missing:?}"
    );
    for name in listed(&text, EXCEPTIONS) {
        assert!(
            stems.contains(&name),
            "exception {name} is not a file of capi/tests"
        );
        assert!(
            has_reason(&text, &name),
            "exception {name} has no reason comment"
        );
    }
}

#[test]
fn a_workflow_without_the_full_capi_run_leaves_files_uncovered() {
    // Old workflow shape: the named --test list only. The new file is in neither place.
    let old = "  native:\n    steps:\n      - run: cargo test --release --locked --lib --test threads\n  musl:\n    steps:\n      - run: cargo test --release --locked --lib\n  emulated:\n    steps:\n      - run: cross test --release\n";
    let stems = vec!["threads".to_owned(), "whole_task".to_owned()];
    let missing = uncovered(old, &stems).expect("jobs found");
    assert_eq!(missing, vec!["whole_task".to_owned()]);
}
