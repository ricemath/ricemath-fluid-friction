#!/usr/bin/env bash
# Build the WebAssembly module and stage it with the licence files in wasm/js/ for `npm pack`.
# The staged files are git-ignored. This script publishes nothing.
# Extra arguments go to cargo build (for example --offline --locked -j 2).
set -euo pipefail
root="$(cd "$(dirname "${BASH_SOURCE[0]}")/.." && pwd)"
cd "$root"
cargo build --release --target wasm32-unknown-unknown --manifest-path wasm/Cargo.toml "$@"
cp target/wasm32-unknown-unknown/release/ricemath_fluid_friction_wasm.wasm wasm/js/ricemath_fluid_friction_wasm.wasm
cp LICENSE-MIT LICENSE-APACHE NOTICE wasm/js/
echo "staged in wasm/js: ricemath_fluid_friction_wasm.wasm LICENSE-MIT LICENSE-APACHE NOTICE"
