//! Repository test: README and guide links name files of the repository. The crate package
//! leaves this file out (Cargo.toml `include`), because linked files are outside the package.
#![cfg(test)]

// Given README and every guide, when following local links and Rust blocks, then files and tests exist.
#[test]
fn readme_and_all_guide_links_and_rust_blocks_resolve() -> Result<(), Box<dyn core::error::Error>> {
    let root = std::path::Path::new(env!("CARGO_MANIFEST_DIR"));
    let mut paths = vec![root.join("README.md")];
    for entry in std::fs::read_dir(root.join("docs/guide"))? {
        let path = entry?.path();
        if path.extension().is_some_and(|ext| ext == "md") {
            paths.push(path);
        }
    }
    let tests = include_str!("doc_examples.rs");
    for path in paths {
        let page = std::fs::read_to_string(&path)?;
        let parent = path.parent().ok_or("page has no parent")?;
        let is_readme = path.ends_with("README.md");
        // The Languages line names pages of other rows; the page check tests its text.
        let page = page
            .lines()
            .filter(|l| !l.starts_with("**Languages:**") && !l.starts_with("**[justanyone.com]"))
            .filter(|l| !l.starts_with("Copyright (c)"))
            .collect::<Vec<_>>()
            .join("\n");
        for link in page.split("](").skip(1) {
            let target = link.split(')').next().ok_or("unclosed link")?;
            if is_readme {
                // README links are absolute or inside the page; an absolute link names a file here.
                let base = "https://github.com/ricemath/ricemath-fluid-friction/blob/main/";
                if let Some(file) = target.strip_prefix(base) {
                    let file = file.split('#').next().unwrap_or_default();
                    assert!(root.join(file).is_file(), "README: {target}");
                } else {
                    assert!(
                        target.starts_with('#') || target.starts_with("https://"),
                        "README: {target}"
                    );
                }
                continue;
            }
            assert!(
                parent.join(target).is_file(),
                "{}: {target}",
                path.display()
            );
        }
        if is_readme {
            continue;
        }
        for block in page.split("```rust\n").skip(1) {
            let (body, _) = block.split_once("```").ok_or("unclosed Rust block")?;
            let mut copied = String::new();
            for line in body.lines() {
                copied.push_str("    ");
                copied.push_str(line);
                copied.push('\n');
            }
            assert!(
                tests.contains(&copied),
                "{}: uncopied Rust block",
                path.display()
            );
        }
    }
    Ok(())
}
