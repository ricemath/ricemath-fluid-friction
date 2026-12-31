I will add a searchable assistant catalog for the plain Python functions using repository documentation and specifications.
I will preserve the supplied checker and add package-resource and wheel coverage plus dedicated gate steps.
I will run focused tests only; the full gate is reserved for merge tests by the task instructions.
Read the API and packaging steps; the checker needs exported pyo3 builtins and dataclass result support. Added the failing Node acceptance test and started the prerequisite C library build.
The initial focused Node tests failed as expected before the checker/catalog existed. Built the C library; the adapted checker passes strict Ruff and discovers 43 plain API functions.
- 2026-12-31T17:55:54Z launcher: no commit for 60 s; 213 s elapsed. Files changed so far: docs/worker-notes/demand-fe3fb4f4d748456ca2e959fb104db42b.md, tests/assistant.mjs, tools/check_assistant.py.
Generated the results through the Python package: all 43 examples and all 43 search questions pass. Added explicit maturin resource inclusion and a gate part that checks the checkout and installed wheel.
All three focused acceptance tests pass. Reviewed every generated value against the documented formulas and worked examples; record fields and pressure outputs agree. Compact JSON formatting keeps the task below 3000 added lines without changing data.
The main maturin wheel builds offline and includes assistant.json explicitly. The focused Node checks pass; mw-test routes existing Python test selections to cargo, so those optional regressions could not run through that wrapper. Next validate the installed wheel with the Node acceptance checks.
Installed the main wheel in an isolated venv and passed all three Node tests with no checkout PYTHONPATH. Added a metadata check for source keys, actual forms, group coverage and dataclass fields; whole_task identifies the two calls that derive pressure loss directly from flow rate and fluid properties.
