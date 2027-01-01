Continue the retained C number-forms implementation and resolve the reported Python lint failure.
Read PLAN.md and AGENTS.md before changing source; preserve existing API behavior and fixtures.
Run the focused Python lint and tests for the changed file; leave the full gate to the factory as instructed.
Reproduced Ruff E501 and format failure in python/tests/test_pressure.py; applied only Ruff's multiline formatting, preserving the coverage predicate. Running the Python lint gate steps and building the C library for focused tests.
Both full Python Ruff steps passed (33 files formatted); offline C library build passed. mw-test treated the Python filename as a Rust filter and collected zero tests; using the gate's direct pytest command for the selected pressure file instead.
The focused pressure test exposed a stale total of 86 C value functions; the header now has 172, including 86 ratio/i64 forms. Updated the total and docstring while retaining strict export equality after filtering deferred forms.
Finished: all 7 pressure tests pass; Python Ruff check passes and Ruff format reports 33 files already formatted; git diff --check passes. Full gate remains for the factory under the session rules.
