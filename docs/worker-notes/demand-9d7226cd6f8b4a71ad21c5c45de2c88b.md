Plan: gate step (tools/package_test.py called from tools/gate.sh) tests the unpacked crate; Cargo.toml include leaves out repository tests; release-ci.yml, its checks, docs, CHANGELOG, .git-msg removal.
Found: cargo package needs a --config patch for ricemath-core 0.1.3 offline; stale target/package-test holds old paths, so the script removes it.
Done: package_test.py, gate step, Cargo.toml exclusions, repo_doc_links.rs split from doc_examples.rs.
Next: rerun package test, then release-ci.yml, capi/tests check, CHANGELOG, .gitignore, .git-msg.
