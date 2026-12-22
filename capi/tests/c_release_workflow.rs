//! Offline contract checks for C release archives and their documentation.
use std::path::Path;

const GUARD: &str = "    if: github.event_name == 'push' && (startsWith(github.ref, 'refs/tags/v') || startsWith(github.ref, 'refs/tags/c-v'))";
const TARGETS: [&str; 5] = [
    "x86_64-unknown-linux-gnu",
    "aarch64-unknown-linux-gnu",
    "x86_64-apple-darwin",
    "aarch64-apple-darwin",
    "x86_64-pc-windows-msvc",
];

fn read(relative: &str) -> std::io::Result<String> {
    std::fs::read_to_string(
        Path::new(env!("CARGO_MANIFEST_DIR"))
            .join("..")
            .join(relative),
    )
}

fn check_pins(text: &str) -> Result<(), String> {
    let mut actions = 0;
    for line in text.lines() {
        if let Some((_, action)) = line.split_once("uses:") {
            actions += 1;
            let reference = action.split_whitespace().next().ok_or("missing action")?;
            let (_, pin) = reference.split_once('@').ok_or("missing action pin")?;
            if pin.len() != 40 || !pin.bytes().all(|byte| byte.is_ascii_hexdigit()) {
                return Err("action must use a full SHA".into());
            }
        }
    }
    if actions < 3 {
        return Err("missing artifact actions".into());
    }
    Ok(())
}

fn check_workflow(text: &str) -> Result<(), String> {
    let (head, jobs) = text.split_once("\njobs:\n").ok_or("missing jobs")?;
    for required in [
        "  push:\n    tags: ['v*', 'c-v*']",
        "  workflow_dispatch:",
        "permissions:\n  contents: read",
    ] {
        if !head.contains(required) {
            return Err(format!("missing trigger or permission: {required}"));
        }
    }
    let (build, release) = jobs.split_once("\n  release:\n").ok_or("missing release")?;
    if !build.starts_with("  build:\n") || build.contains("gh release") {
        return Err("release commands outside release job".into());
    }
    let (release_config, release_steps) =
        release.split_once("    steps:\n").ok_or("missing steps")?;
    let guards: Vec<_> = release_config
        .lines()
        .filter(|line| line.trim_start().starts_with("if:"))
        .collect();
    if guards != [GUARD] {
        return Err("release must require a tag push".into());
    }
    for required in [
        "    needs: build",
        "    permissions:\n      contents: write",
    ] {
        if !release_config.contains(required) {
            return Err(format!(
                "missing release dependency or permission: {required}"
            ));
        }
    }
    check_pins(text)?;
    for target in TARGETS {
        if !build.contains(&format!("target: {target}\n")) {
            return Err(format!("missing target: {target}"));
        }
    }
    for required in [
        "fail-fast: false",
        "cargo build --offline --locked --release --target",
        "-p \"$LIB_CAPI_PACKAGE\"",
        "LIB_CAPI_PACKAGE: ricemath-fluid-friction-capi\n",
        "LIB_CAPI_FILE: ricemath_fluid_friction_capi\n",
        "LIB_HEADER: ricemath_fluid_friction.h\n",
        "capi/include/\"$LIB_HEADER\"",
        "LICENSE-MIT",
        "LICENSE-APACHE",
        "NOTICE",
        "shared: so\n",
        "shared: dylib\n",
        "static: a\n",
        "${LIB_CAPI_FILE}.dll.lib",
        "static: lib\n",
        "capi/tests/smoke.c",
        "if-no-files-found: error",
    ] {
        // The env block is in the head, so the build contract is read from the head and build.
        if !head.contains(required) && !build.contains(required) {
            return Err(format!("missing build contract: {required}"));
        }
    }
    check_release_steps(release_steps)
}

fn check_release_steps(release_steps: &str) -> Result<(), String> {
    for required in [
        "${GITHUB_REF_NAME#c-}",
        "${tag_version#v}",
        "capi/Cargo.toml",
        "Cargo.toml",
        "sha256sum",
        "> SHA256SUMS.txt",
        "sha256sum -c SHA256SUMS.txt",
        "gh release view",
        "gh release create",
        "gh release upload",
        "--clobber",
        "GH_TOKEN: ${{ secrets.GITHUB_TOKEN }}",
        "merge-multiple: true",
    ] {
        if !release_steps.contains(required) {
            return Err(format!("missing release contract: {required}"));
        }
    }
    Ok(())
}

// Given the workflow, when checked offline, then all archive and release contracts hold.
#[test]
fn c_release_workflow_contract() -> std::io::Result<()> {
    assert_eq!(
        check_workflow(&read(".github/workflows/c-release.yml")?),
        Ok(())
    );
    Ok(())
}

// Given an unsafe workflow edit, when checked, then the contract rejects it.
#[test]
fn rejects_manual_release_and_unpinned_actions() -> std::io::Result<()> {
    let text = read(".github/workflows/c-release.yml")?;
    for replacement in [
        "    if: github.event_name == 'workflow_dispatch'",
        "    if: startsWith(github.ref, 'refs/tags/v')",
        "    if: github.event_name == 'push' || github.event_name == 'workflow_dispatch'",
        "",
    ] {
        let mutant = text.replace(GUARD, replacement);
        assert_ne!(mutant, text);
        assert!(check_workflow(&mutant).is_err());
    }
    let mutant = text.replace("@3d3c42e5aac5ba805825da76410c181273ba90b1", "@v7.0.1");
    assert_ne!(mutant, text);
    assert!(check_workflow(&mutant).is_err());
    for target in TARGETS {
        assert!(check_workflow(&text.replace(target, "missing-target")).is_err());
    }
    Ok(())
}

// Given the C page, when read, then archive names, targets and verification are documented.
#[test]
fn prebuilt_archive_documentation() -> std::io::Result<()> {
    let text = read("docs/c-api.md")?;
    for required in [
        "## Prebuilt archives",
        "https://github.com/ricemath/ricemath-fluid-friction/releases",
        "ricemath-fluid-friction-capi-<version>-<target>",
        ".tar.gz",
        ".zip",
        "sha256sum -c SHA256SUMS.txt",
    ]
    .into_iter()
    .chain(TARGETS)
    {
        assert!(text.contains(required), "missing documentation: {required}");
    }
    Ok(())
}
