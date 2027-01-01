I will inspect the number-form lists, generator and gate wiring before changing anything.
Then I will fill missing list cells and add the requested public-facing number type text.
I will verify the generator, relevant Rust tests and focused lint/gate steps within the time limit.
The generator’s batch tests initially still emitted an unrecognized output parameter type; I expanded its output-slice detection and made error types explicit. The library and number_forms tests now pass; next I am checking lint and packaged-crate behavior.
