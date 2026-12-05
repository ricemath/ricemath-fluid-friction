# Platforms

## Release CI: how to run

The `release-ci` workflow runs only on a pushed version tag matching `v*` or
when started by hand. Start it from the Actions page, or run
`gh workflow run release-ci.yml --ref <branch>`. The local check for every
change remains `tools/gate.sh`.

The workflow runs these jobs:

- `gate` uses `ubuntu-latest` to run `tools/gate.sh`, including its final
  `GATE GREEN` check. It sets up Rust with clippy, rustfmt, the
  `thumbv7em-none-eabihf` and `wasm32-unknown-unknown` targets, and Node 22.
  Tools that are absent follow the gate's own SKIPPED paths.
- `native` runs release workspace tests on `macos-latest` (Apple arm64),
  `windows-latest` (x86_64 MSVC), and `ubuntu-24.04-arm` (Linux aarch64).
  Each runner also builds the C library and compiles and runs
  `capi/tests/smoke.c` when that file exists. Windows uses MSVC and the
  system libraries reported by Rust; Linux and macOS use `cc`.
- `emulated` uses `ubuntu-latest` and cross-rs with QEMU user emulation
  inside its Docker images for `s390x-unknown-linux-gnu` (big-endian) and
  `riscv64gc-unknown-linux-gnu`. It runs the root crate's release tests,
  including fixture replay with the spec tolerances.

Runner minutes for macOS, Windows and arm runners count against the account
in a private repository.

The result table of each run is added to this page by hand after the run.
