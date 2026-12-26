# CI template

This repository holds its own full workflow files. No workflow calls a workflow of another repository.
The files in `.github/workflows/` follow a template.
The fetched template files are in `docs/sources/ci-template/`. They are evidence. Do not edit them.

## Values to change

Each file has one `env` block at the top. Change only these values for another library.

| Name | Meaning | Value here | Files |
| --- | --- | --- | --- |
| `LIB_CRATE` | Name of the main crate | `ricemath-fluid-friction` | `release-ci.yml` |
| `LIB_CAPI_PACKAGE` | Cargo package of the C library | `ricemath-fluid-friction-capi` | all three |
| `LIB_CAPI_FILE` | File stem of the C library | `ricemath_fluid_friction_capi` | `release-ci.yml`, `c-release.yml` |
| `LIB_HEADER` | Name of the C header | `ricemath_fluid_friction.h` | `c-release.yml` |
| `LIB_WASM_PACKAGE` | Cargo package of the wasm crate | `ricemath-fluid-friction-wasm` | `release-ci.yml`, `wheels.yml` |
| `LIB_PYTHON_PACKAGE` | Name of the Python package | `pyrmathfluidfriction` | `release-ci.yml`, `wheels.yml` |
| `LIB_REPLAY_EXAMPLE` | Example that writes the fixture replay | `fixture_results` | `release-ci.yml`, `wheels.yml` |
| `LIB_REPLAY_RESULTS_VARIABLE` | Variable that names the replay results file for the replay test | `RICEMATH_FLUID_FRICTION_RESULTS` | `wheels.yml` |

The replay step of `wheels.yml` runs `python/tests/test_replay.py` against the installed wheel.
The `publish` job of `wheels.yml` has fixed text, because PyPI and `tools/gate.sh` check it.
Change its package name and URL by hand.

## Layers a library may lack

- No C library: delete `c-release.yml` and the C steps of `release-ci.yml`.
- No wasm crate: remove `LIB_WASM_PACKAGE` and the replay steps that use it in `wheels.yml`.
- No Python package: delete `wheels.yml`.

## Package test

Each job of `release-ci.yml` runs `cargo package`, unpacks the one `.crate` file and runs `cargo test` there, so the tests see only the files of the package. The emulated job needs `.github/cross.toml` (one table for each target; `runner = "native"` for `s390x-unknown-linux-gnu` and `powerpc64le-unknown-linux-gnu`). `include` in `Cargo.toml` leaves out the tests that read files outside the package or start another program.

## Fixed rules

- Pin each action to a full commit id.
- Do not use `-march=native` or `target-cpu=native`.
- Do not use `macos-13` or `macos-14`.
- Line ends stay LF: the `GIT_CONFIG_*` values in `env` set `core.autocrlf` and `core.eol` before the checkout.
