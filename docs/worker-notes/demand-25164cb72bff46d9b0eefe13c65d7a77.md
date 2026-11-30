Implement the five explicit friction correlations using the existing specs and Float API.
Add replay tests first and confirm they fail while the functions are absent.
Keep changes within the assigned module, test, spec statuses, and this required work record.
Run the focused replay tests and the repository gate; preserve fixtures and shared code.
Confirmed replay tests fail on missing imports; implemented the five spec formulas and changed only spec status lines. Next run focused tests.
All 10 focused replay tests pass (1,400 fixture rows); added test crate documentation to resolve the warning before the gate.
Gate rejected redundant replay closures under clippy -D warnings; replaced them with equivalent function items without adding lint allowances. Rerunning the gate.
Finished: tools/gate.sh exited 0 with GATE GREEN; all replay tests, standard/no_std host suites, doctests, clippy and documentation checks passed. Microcontroller build was skipped because its target is not installed. Fixtures and shared code were not edited.
