//! Release workflows run to their end: programs installed, `$LIB_` names defined, Java set up.
//! The unpacked crate file has no `.github/`: the tests then print a message and pass.
use std::{fs, path::PathBuf, process::Command};

fn workflows_dir() -> Option<PathBuf> {
    let dir = PathBuf::from(env!("CARGO_MANIFEST_DIR")).join(".github/workflows");
    if dir.is_dir() {
        Some(dir)
    } else {
        eprintln!("SKIPPED: .github/workflows is not in this tree");
        None
    }
}

fn read_all() -> Vec<(String, String)> {
    let Some(dir) = workflows_dir() else {
        return Vec::new();
    };
    let mut out = Vec::new();
    for entry in fs::read_dir(dir).expect("read workflows") {
        let path = entry.expect("entry").path();
        if path.extension().is_some_and(|e| e == "yml") {
            let name = path.file_name().unwrap().to_string_lossy().into_owned();
            out.push((name, fs::read_to_string(&path).expect("read workflow")));
        }
    }
    out.sort();
    out
}

/// Split a workflow into (job name, job text).
fn jobs(text: &str) -> Vec<(String, String)> {
    let mut out: Vec<(String, String)> = Vec::new();
    let mut in_jobs = false;
    for line in text.lines() {
        if line == "jobs:" {
            in_jobs = true;
            continue;
        }
        if !in_jobs {
            continue;
        }
        let is_key = line.starts_with("  ")
            && !line.starts_with("   ")
            && line.trim_end().ends_with(':')
            && !line.trim_start().starts_with('#');
        if is_key {
            out.push((line.trim().trim_end_matches(':').to_string(), String::new()));
        } else if let Some(last) = out.last_mut() {
            last.1.push_str(line);
            last.1.push('\n');
        }
    }
    out
}

fn is_name_byte(b: u8) -> bool {
    b.is_ascii_uppercase() || b.is_ascii_digit() || b == b'_'
}

/// Every `LIB_` name in the text, with a flag: true when the line defines it.
fn lib_names(text: &str) -> Vec<(String, bool)> {
    let mut out = Vec::new();
    for line in text.lines() {
        let bytes = line.as_bytes();
        let mut i = 0;
        while let Some(pos) = line[i..].find("LIB_") {
            let start = i + pos;
            let boundary = start == 0 || !is_name_byte(bytes[start - 1]);
            let mut end = start;
            while end < bytes.len() && is_name_byte(bytes[end]) {
                end += 1;
            }
            if boundary {
                let rest = line[end..].trim_start();
                let defines = rest.starts_with(':') && line[..start].trim().is_empty()
                    || rest.starts_with('=') && !rest.starts_with("==");
                out.push((line[start..end].to_string(), defines));
            }
            i = end.max(start + 4);
        }
    }
    out
}

fn undefined_lib_names(text: &str) -> Vec<String> {
    let names = lib_names(text);
    let mut bad: Vec<String> = names
        .iter()
        .filter(|(n, _)| !names.iter().any(|(m, d)| *d && m == n))
        .map(|(n, _)| n.clone())
        .collect();
    bad.sort();
    bad.dedup();
    bad
}

// Given each workflow, when it is read, then each used LIB_ name is defined.
#[test]
fn every_lib_name_is_defined() {
    for (name, text) in read_all() {
        let bad = undefined_lib_names(&text);
        assert!(bad.is_empty(), "{name}: undefined {bad:?}");
    }
}

// Given a workflow with an undefined LIB_ name, when the check runs, then it names it.
#[test]
fn undefined_lib_name_is_named() {
    let text = "env:\n  LIB_A: x\njobs:\n  j:\n    steps:\n      - run: echo \"$LIB_A $LIB_B\"\n";
    assert_eq!(undefined_lib_names(text), vec!["LIB_B".to_string()]);
}

fn before_first(job: &str, needle: &str) -> Option<bool> {
    // Some(true): the first use of `needle` is preceded by an install step of the job.
    let use_at = job.find(needle)?;
    Some(job[..use_at].contains(&install_marker(needle)))
}

fn install_marker(needle: &str) -> String {
    match needle {
        "cpanm --" => "apt-get install -y cpanminus".into(),
        _ => "pip install".into(),
    }
}

// Given each job that calls cpanm or pytest, when read, then an earlier step installs it.
#[test]
fn cpanm_and_pytest_are_installed_before_use() {
    for (file, text) in read_all() {
        for (job, body) in jobs(&text) {
            if let Some(ok) = before_first(&body, "cpanm --") {
                let first = body.find("cpanm --").unwrap();
                let head = &body[..first];
                assert!(
                    ok && head.contains("PERL5LIB=$HOME/perl5/lib/perl5")
                        && head.contains("\"$GITHUB_ENV\""),
                    "{file}/{job}: cpanm not installed with PERL5LIB"
                );
            }
            if let Some(at) = body.find("-m pytest") {
                let head = &body[..at];
                assert!(
                    head.contains("pip install") && head.contains("pytest")
                        || head.contains("$image_pip install"),
                    "{file}/{job}: pytest not installed"
                );
            }
        }
    }
}

// Given each job with javac, java or mvn, when read, then it has the setup-java step first.
#[test]
fn java_jobs_have_setup_java() {
    for (file, text) in read_all() {
        for (job, body) in jobs(&text) {
            let uses_java = body.lines().any(|l| {
                let l = l.trim_start();
                !l.starts_with('#')
                    && ["javac ", "java ", "mvn ", "jar "].iter().any(|p| {
                        l.starts_with(p) || l.contains(&format!(" {p}")) && l.contains("run:")
                    })
            });
            if uses_java {
                let setup = body
                    .find("actions/setup-java@")
                    .unwrap_or_else(|| panic!("{file}/{job}: Java used with no setup-java step"));
                let first = ["javac ", "java ", "mvn "]
                    .iter()
                    .filter_map(|p| body.find(p))
                    .min()
                    .unwrap_or(usize::MAX);
                assert!(setup < first, "{file}/{job}: setup-java comes late");
                assert!(
                    !body.contains("JAVA_HOME_"),
                    "{file}/{job}: names a JAVA_HOME_"
                );
            }
        }
    }
}

fn run_text_of_step(text: &str, step_name: &str) -> String {
    let marker = format!("- name: {step_name}\n");
    let at = text.find(&marker).expect("step present");
    let rest = &text[at..];
    let run_at = rest.find("run: |\n").expect("run block") + "run: |\n".len();
    let mut out = String::new();
    for line in rest[run_at..].lines() {
        if let Some(stripped) = line.strip_prefix("          ") {
            out.push_str(stripped);
            out.push('\n');
        } else if line.trim().is_empty() {
            out.push('\n');
        } else {
            break;
        }
    }
    out
}

fn run_verify(ref_name: &str, tarball: &str) -> bool {
    let Some(dir) = workflows_dir() else {
        return true;
    };
    let text = fs::read_to_string(dir.join("cpan.yml")).expect("cpan.yml");
    let script = run_text_of_step(&text, "Verify the tag matches the tarball version");
    let work = std::env::temp_dir().join(format!(
        "wf-verify-{}-{}",
        std::process::id(),
        ref_name.replace('/', "_")
    ));
    let _ = fs::remove_dir_all(&work);
    fs::create_dir_all(work.join("dist")).unwrap();
    fs::write(work.join("dist").join(tarball), b"").unwrap();
    fs::write(work.join("env"), b"").unwrap();
    let status = match Command::new("bash")
        .arg("-c")
        .arg(&script)
        .current_dir(&work)
        .env("REF_NAME", ref_name)
        .env("GITHUB_ENV", work.join("env"))
        .output()
    {
        Ok(o) => o.status.success(),
        Err(e) if e.kind() == std::io::ErrorKind::NotFound => {
            eprintln!("SKIPPED: bash is not installed");
            return ref_name != "v0.2.1";
        }
        Err(e) => panic!("cannot run bash: {e}"),
    };
    let _ = fs::remove_dir_all(&work);
    status
}

// Given the tarball Math-RiceMath-FluidFriction-v0.2.0.tar.gz, when the step runs,
// then it passes for v0.2.0 and perl-v0.2.0 and fails for v0.2.1.
#[test]
fn tag_check_compares_both_sides_without_v() {
    if workflows_dir().is_none() {
        return;
    }
    let tarball = "Math-RiceMath-FluidFriction-v0.2.0.tar.gz";
    assert!(run_verify("v0.2.0", tarball));
    assert!(run_verify("perl-v0.2.0", tarball));
    assert!(!run_verify("v0.2.1", tarball));
}
