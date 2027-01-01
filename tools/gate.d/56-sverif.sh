# The standalone Go module replays the same independent samples as the core.
python3 -I tools/sverif/fresh_points.py --check-go
node --test tests/sverif_go_samples.mjs
# Fresh scalar, duct and uncertain inputs replay through the wasm binding against native bits.
cargo run --offline --locked $J --quiet -p ricemath-fluid-friction-wasm --example fixture_results -- --ducts --uncertain | node tools/wasm-replay/replay.mjs target/wasm/ricemath_fluid_friction_wasm.wasm
