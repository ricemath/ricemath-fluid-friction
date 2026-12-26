//! Repository test: each job of `release-ci.yml` tests the unpacked crate package.
#![cfg(test)]

use std::path::Path;

fn jobs() -> std::io::Result<Vec<(String, String)>> {
    let path = Path::new(env!("CARGO_MANIFEST_DIR")).join("../.github/workflows/release-ci.yml");
    let text = std::fs::read_to_string(path)?;
    let text = text
        .split("\njobs:\n")
        .nth(1)
        .unwrap_or_default()
        .to_owned();
    let mut jobs: Vec<(String, String)> = Vec::new();
    for line in text.lines() {
        let is_name = line.starts_with("  ") && !line.starts_with("   ") && line.ends_with(':');
        if is_name {
            jobs.push((line.trim().trim_end_matches(':').to_owned(), String::new()));
        } else if let Some((_, body)) = jobs.last_mut() {
            body.push_str(line);
            body.push('\n');
        }
    }
    Ok(jobs)
}

fn job(name: &str) -> std::io::Result<String> {
    let all = jobs()?;
    let found = all.into_iter().find(|(n, _)| n == name);
    Ok(found.map(|(_, body)| body).unwrap_or_default())
}

// Given release-ci.yml, when each of its three jobs is read, then it unpacks the package and tests there.
#[test]
fn each_job_tests_the_unpacked_package() -> std::io::Result<()> {
    for name in ["native", "musl", "emulated"] {
        let body = job(name)?;
        assert!(
            body.contains("cargo package --no-verify --allow-dirty --locked"),
            "{name}"
        );
        assert!(body.contains("tar -xzf"), "{name}: no unpack");
        assert!(body.contains("unpacked"), "{name}: no unpacked folder");
        assert!(
            body.contains("cargo test --release") || body.contains("cross test --release"),
            "{name}"
        );
    }
    assert!(job("emulated")?.contains("CROSS_CONFIG"));
    Ok(())
}

// Given the native and the Alpine job, when read, then each checks for exactly one .crate file.
#[test]
fn native_and_alpine_check_for_one_crate_file() -> std::io::Result<()> {
    for name in ["native", "musl"] {
        let body = job(name)?;
        assert!(body.contains("expected exactly one .crate file"), "{name}");
    }
    Ok(())
}

// Given the native job, when run on Windows, then the unpack path goes through cygpath.
#[test]
fn windows_path_goes_through_cygpath() -> std::io::Result<()> {
    assert!(job("native")?.contains("cygpath -u"));
    Ok(())
}
