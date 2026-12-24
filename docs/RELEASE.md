# Release 0.1.0: owner checklist

Release 0.1.0 is prepared and has not been published. This checkout retains `publish = false`.
The owner performs these steps for the first publish:

1. Remove `publish = false` from `Cargo.toml`.
2. Run `nice -n 10 tools/gate.sh`; require exit 0 and the last line `GATE GREEN`.
3. Run `nice -n 10 cargo package --offline --locked --list` and review the package contents.
4. Run `nice -n 10 cargo publish --dry-run -j 2` and review the result.
5. Run `nice -n 10 cargo publish -j 2`.
6. Tag the published release `v0.1.0`.

## Package contents

Captured with `cargo package --offline --locked --list --allow-dirty` while the release
changes were uncommitted. The command without `--allow-dirty` refused the working tree;
the flag permits listing those changes. The owner should rerun the command in step 3
on the committed release checkout.

Both `tests/fixtures/` and `tools/` are included, as the file list below shows.
Cargo also lists its generated `Cargo.toml.orig`; this is package metadata.

- `.cargo_vcs_info.json`
- `.gitignore`
- `AGENTS.md`
- `CHANGELOG.md`
- `CITATION.cff`
- `CLAUDE.md`
- `Cargo.lock`
- `Cargo.toml`
- `Cargo.toml.orig`
- `LICENSE-APACHE`
- `LICENSE-MIT`
- `NOTICE`
- `PLAN.md`
- `PROVENANCE.md`
- `README.md`
- `deny.toml`
- `docs/RELEASE.md`
- `docs/validation-report.json`
- `docs/worker-notes/demand-6e8bdc648d114de695a0bc50ed894643.md`
- `examples/validation_report.rs`
- `rust-toolchain.toml`
- `spec/alshul_1952.yaml`
- `spec/avci_karagoz_2009.yaml`
- `spec/barr_1981.yaml`
- `spec/blasius.yaml`
- `spec/brkic_2011_1.yaml`
- `spec/brkic_2011_2.yaml`
- `spec/buzzelli_2008.yaml`
- `spec/chen_1979.yaml`
- `spec/churchill_1973.yaml`
- `spec/churchill_1977.yaml`
- `spec/clamond.yaml`
- `spec/colebrook.yaml`
- `spec/darcy_weisbach.yaml`
- `spec/eck_1973.yaml`
- `spec/fang_2011.yaml`
- `spec/friction_factor.yaml`
- `spec/friction_factor_with.yaml`
- `spec/haaland.yaml`
- `spec/jain_1976.yaml`
- `spec/laminar.yaml`
- `spec/manadilli_1997.yaml`
- `spec/moody.yaml`
- `spec/one_phase_dp.yaml`
- `spec/papaevangelo_2010.yaml`
- `spec/prandtl_von_karman_nikuradse.yaml`
- `spec/rao_kumar_2007.yaml`
- `spec/romeo_2002.yaml`
- `spec/round_1980.yaml`
- `spec/serghides_1.yaml`
- `spec/serghides_2.yaml`
- `spec/shacham_1980.yaml`
- `spec/sonnad_goudar_2006.yaml`
- `spec/swamee_jain_1976.yaml`
- `spec/tsal_1989.yaml`
- `spec/von_karman.yaml`
- `spec/wood_1966.yaml`
- `spec/zigrang_sylvester_1.yaml`
- `spec/zigrang_sylvester_2.yaml`
- `src/colebrook.rs`
- `src/dispatch.rs`
- `src/explicit_1947_1973.rs`
- `src/explicit_1976_1980.rs`
- `src/explicit_1980_1983.rs`
- `src/explicit_1984_2002.rs`
- `src/explicit_2006_2009.rs`
- `src/explicit_2010_2011.rs`
- `src/float.rs`
- `src/input.rs`
- `src/lambert.rs`
- `src/laminar.rs`
- `src/lib.rs`
- `src/limits.rs`
- `src/pressure.rs`
- `tests/colebrook.rs`
- `tests/common/mod.rs`
- `tests/dispatch.rs`
- `tests/explicit_1947_1973.rs`
- `tests/explicit_1976_1980.rs`
- `tests/explicit_1980_1983.rs`
- `tests/explicit_1984_2002.rs`
- `tests/explicit_2006_2009.rs`
- `tests/explicit_2010_2011.rs`
- `tests/fixtures/MANIFEST`
- `tests/fixtures/friction.tsv`
- `tests/fixtures/friction_f32.tsv`
- `tests/fixtures/pressure.tsv`
- `tests/fixtures/pressure_f32.tsv`
- `tests/fixtures.rs`
- `tests/laminar.rs`
- `tests/limits.rs`
- `tests/pressure.rs`
- `tests/replay_guard.rs`
- `tools/check_fixtures.py`
- `tools/check_specs.py`
- `tools/gate.sh`
- `tools/oracle/README.md`
- `tools/oracle/formulas.py`
- `tools/oracle/gen_fixtures.py`

## crates.io package

`Cargo.toml` has an `include` list. The gate step `crates.io package: file list and size` runs
`cargo package --list --allow-dirty --offline`, refuses a path outside the list, requires
`Cargo.toml`, `README.md`, `LICENSE-MIT`, `LICENSE-APACHE` and `src/lib.rs`, and limits the gzip tar
archive to 5000000 bytes. Its output line on this repository:

    crates.io package: 161 files, archive 412240 bytes

Extra paths (tuple `EXTRA` of the gate step) and the test that reads each:

- `PLAN.md`: `tests/doc_examples.rs` (`include_str!`).
- `docs/metadata.toml`: `tests/doc_examples.rs` (`include_str!`).
- `docs/guide/`: `tests/doc_examples.rs` (guide pages and their links).
- `docs/benchmarks.md`, `benches/batch.rs`: `tests/benchmarks_doc.rs`.
- `docs/c-api.md`, `docs/excel-xll.md`, `docs/excel.md`, `docs/go.md`, `docs/matlab.md`,
  `docs/perl.md`, `docs/python.md`, `docs/wasm.md`: `tests/doc_examples.rs`
  (`readme_and_all_guide_links_and_rust_blocks_resolve`: each local link of `README.md` must exist).
- `docs/validation/`, `docs/validation-report.json`, `spec/`: `tests/validation_pages.rs`
  (also `tests/sverif.rs` reads `spec/`).

Trusted publishing, owner steps after the first publish by hand:

1. crates.io: crate settings of `ricemath-fluid-friction`, Trusted Publishing: add GitHub with
   repository `ricemath/ricemath-fluid-friction-rust`, workflow `release.yml`, environment `crates-io`.
2. GitHub: repository settings, Environments: add `crates-io` with required reviewers.
3. Remove `publish = false` from `Cargo.toml`, set the version, and push a tag `v<version>`.
   A tag `v*` starts `.github/workflows/release.yml`, which runs a light check (tests, the tag against
   the version, `cargo package --locked`). Trusted publishing sends the crate only when the version is
   not on crates.io; no stored token is used.

Proof, run once on 2026-12-07 (not a gate step). Last line of `cargo package --allow-dirty --offline`:

    Finished `dev` profile [unoptimized + debuginfo] target(s) in 1.62s

Last line of `cargo test --offline` in a copy of `package/ricemath-fluid-friction-0.1.0/` of the
cargo target folder, in a temporary folder outside the repository (exit 0, 27 test suites ok):

    all doctests ran in 0.58s; merged doctests compilation took 0.53s
