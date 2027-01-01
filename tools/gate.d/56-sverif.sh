# Fresh scalar, duct and uncertain inputs replay through the wasm binding against native bits.
cargo run --offline --locked $J --quiet -p ricemath-fluid-friction-wasm --example fixture_results -- --ducts --uncertain | node tools/wasm-replay/replay.mjs target/wasm/ricemath_fluid_friction_wasm.wasm
