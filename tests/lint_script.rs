//! Tests of `tools/lint.sh` in a temporary git repository with a false linter on a small PATH.
//! The unpacked crate file has no `tools/` folder: each test then prints one line and passes.
#![cfg(unix)]

use std::fs;
use std::os::unix::fs::PermissionsExt;
use std::path::{Path, PathBuf};
use std::process::{Command, Output};

fn script() -> Option<PathBuf> {
    let root = Path::new(env!("CARGO_MANIFEST_DIR"));
    if !root.join("tools").is_dir() {
        println!("no tools/ folder (unpacked crate file): test skipped");
        return None;
    }
    let path = root.join("tools/lint.sh");
    assert!(path.is_file(), "tools/lint.sh is missing");
    Some(path)
}

fn run(dir: &Path, args: &[&str]) -> Output {
    let mut command = Command::new("git");
    command.current_dir(dir).args(args);
    let out = command.output().expect("git runs");
    assert!(
        out.status.success(),
        "git {args:?}: {}",
        String::from_utf8_lossy(&out.stderr)
    );
    out
}

fn lint(dir: &Path, bin: &Path, args: &[&str], env: &[(&str, &str)]) -> (i32, String) {
    let path = bin.display().to_string();
    let mut command = Command::new("sh");
    command
        .current_dir(dir)
        .arg("tools/lint.sh")
        .args(args)
        .env_clear()
        .env("PATH", path)
        .env("HOME", dir.join("home"));
    for (key, value) in env {
        command.env(key, value);
    }
    let out = command.output().expect("sh runs");
    let text = format!(
        "{}{}",
        String::from_utf8_lossy(&out.stdout),
        String::from_utf8_lossy(&out.stderr)
    );
    (out.status.code().unwrap_or(-1), text)
}

fn setup(name: &str, with_tools: bool) -> Option<(PathBuf, PathBuf)> {
    let script = script()?;
    let dir = std::env::temp_dir().join(format!("lint-script-{name}-{}", std::process::id()));
    let _ = fs::remove_dir_all(&dir);
    fs::create_dir_all(dir.join("tools")).unwrap();
    fs::create_dir_all(dir.join("perl/lib")).unwrap();
    fs::create_dir_all(dir.join("matlab")).unwrap();
    fs::create_dir_all(dir.join("home")).unwrap();
    fs::copy(&script, dir.join("tools/lint.sh")).unwrap();
    fs::write(dir.join("perl/lib/A.pm"), "1;\n").unwrap();
    fs::write(dir.join("matlab/a.m"), "x = 1;\n").unwrap();
    let bin = dir.join("bin");
    fs::create_dir_all(&bin).unwrap();
    // Only the plain tools that the script needs: no real linter is on this PATH.
    for tool in [
        "git", "mktemp", "grep", "sort", "cut", "rm", "dirname", "touch", "cat", "tee", "sh",
    ] {
        let found = ["/usr/bin", "/bin"]
            .iter()
            .map(|d| Path::new(d).join(tool))
            .find(|p| p.exists());
        let found = found.unwrap_or_else(|| panic!("{tool} not found"));
        std::os::unix::fs::symlink(found, bin.join(tool)).unwrap();
    }
    if with_tools {
        // A false linter: it fails when the variable FAIL_TOOL names it.
        for tool in ["perlcritic", "podchecker", "mh_lint", "mh_style"] {
            let file = bin.join(tool);
            fs::write(
                &file,
                format!("#!/bin/sh\n[ \"${{FAIL_TOOL-}}\" != {tool} ]\n"),
            )
            .unwrap();
            fs::set_permissions(&file, fs::Permissions::from_mode(0o755)).unwrap();
        }
    }
    for args in [
        &["init", "-q"][..],
        &["config", "user.email", "t@example.invalid"],
        &["config", "user.name", "t"],
        &["add", "-A"],
        &["commit", "-q", "-m", "first"],
        &["update-ref", "refs/remotes/origin/main", "HEAD"],
    ] {
        run(&dir, args);
    }
    Some((dir, bin))
}

#[test]
fn clean_branch_names_no_language() {
    let Some((dir, bin)) = setup("clean", true) else {
        return;
    };
    let (code, text) = lint(&dir, &bin, &[], &[]);
    assert_eq!(code, 0, "{text}");
    assert!(
        !text.contains("lint: perl") && !text.contains("lint: matlab"),
        "{text}"
    );
}

#[test]
fn new_file_lints_only_its_language() {
    let Some((dir, bin)) = setup("new", true) else {
        return;
    };
    fs::write(dir.join("perl/lib/B.pm"), "1;\n").unwrap();
    let (code, text) = lint(&dir, &bin, &[], &[]);
    assert_eq!(code, 0, "{text}");
    assert!(text.contains("lint: perl is done"), "{text}");
    assert!(!text.contains("matlab"), "{text}");
}

#[test]
fn finding_exits_one_and_names_language() {
    let Some((dir, bin)) = setup("finding", true) else {
        return;
    };
    fs::write(dir.join("perl/lib/B.pm"), "1;\n").unwrap();
    let (code, text) = lint(&dir, &bin, &[], &[("FAIL_TOOL", "perlcritic")]);
    assert_eq!(code, 1, "{text}");
    assert!(text.contains("lint: perl has findings"), "{text}");
}

#[test]
fn missing_tool_fails() {
    let Some((dir, bin)) = setup("missing", false) else {
        return;
    };
    let (code, text) = lint(&dir, &bin, &["--all"], &[]);
    assert_eq!(code, 1, "{text}");
    assert!(text.contains("lint: perl has findings"), "{text}");
    assert!(text.contains("MISSING TOOL: perlcritic"), "{text}");
    assert!(text.contains("MISSING TOOL: podchecker"), "{text}");
    assert!(text.contains("MISSING TOOL: mh_lint"), "{text}");
}

#[test]
fn excel_gate_runs_configured_eslint_and_stops_on_findings() {
    let Some(script) = script() else {
        return;
    };
    let gate = fs::read_to_string(script.with_file_name("gate.sh")).unwrap();
    let marker = "step \"Excel: eslint (typescript-eslint strict) and prettier --check\"";
    let start = gate.find(marker).expect("Excel lint step exists");
    let step = &gate[start..];
    let end = step.find("\nexcel_time").expect("Excel lint step ends");
    let dir = std::env::temp_dir().join(format!("lint-excel-gate-{}", std::process::id()));
    fs::create_dir_all(&dir).unwrap();
    let eslint = dir.join("eslint");
    fs::write(
        &eslint,
        "#!/bin/sh\nprintf 'eslint %s\\n' \"$*\"\nexit \"$ESLINT_STATUS\"\n",
    )
    .unwrap();
    fs::set_permissions(&eslint, fs::Permissions::from_mode(0o755)).unwrap();
    let command = format!(
        "step() {{ :; }}\npython3() {{ :; }}\nprettier() {{ echo prettier-ran; }}\n{}",
        &step[..end]
    );
    for status in [0, 1] {
        let out = Command::new("bash")
            .args(["-eu", "-c", &command])
            .current_dir(script.parent().unwrap().parent().unwrap())
            .env("ESLINT", &eslint)
            .env("ESLINT_STATUS", status.to_string())
            .env("PRETTIER", "prettier")
            .env("JS_TOOLS", &dir)
            .output()
            .expect("Excel lint step runs");
        let text = String::from_utf8_lossy(&out.stdout);
        assert_eq!(out.status.code(), Some(status), "{out:?}");
        assert!(
            text.contains(
                "eslint --config excel/eslint.config.mjs --max-warnings 0 excel/src excel/tests"
            ),
            "{out:?}"
        );
        assert_eq!(text.contains("prettier-ran"), status == 0, "{out:?}");
    }
    fs::remove_dir_all(dir).unwrap();
}
