Plan: gate step (tools/package_test.py called from tools/gate.sh) tests the unpacked crate; Cargo.toml include leaves out repository tests; release-ci.yml, its checks, docs, CHANGELOG, .git-msg removal.
Found: cargo package needs a --config patch for ricemath-core 0.1.3 offline; stale target/package-test holds old paths, so the script removes it.
Done: package_test.py, gate step, Cargo.toml exclusions, repo_doc_links.rs split from doc_examples.rs.
Next: rerun package test, then release-ci.yml, capi/tests check, CHANGELOG, .gitignore, .git-msg.
- 2026-12-26T16:34:39Z launcher: no commit for 60 s; 334 s elapsed. Files changed so far: Cargo.toml, docs/worker-notes/demand-9d7226cd6f8b4a71ad21c5c45de2c88b.md, tests/doc_examples.rs, tests/repo_doc_links.rs, tools/gate.sh, tools/package_test.py.
