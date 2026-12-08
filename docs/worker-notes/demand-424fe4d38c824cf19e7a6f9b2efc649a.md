# Worker notes: FLUIDFRICTION-PYPI-NAME-PYRMATH

- Plan: run the owner's rename at the repo root (git mv of the package folder, then in-process perl rewrite of the old prefix in tracked files).
- Done: folder moved, 25 tracked files rewritten, gate step added. Gate failed only on this notes file naming the old prefix; fixed. Rerunning gate.
- Add a gate step `Python: package name prefix is pyrmath` to tools/gate.sh before the first Python step.
- Run tools/gate.sh and require GATE GREEN.
- Do not push, publish or tag.
- 2026-12-08T14:31:17Z launcher: no commit for 60 s; 151 s elapsed. Files changed so far: .github/workflows/wheels.yml, README.md, docs/python.md, docs/worker-notes/demand-424fe4d38c824cf19e7a6f9b2efc649a.md, python/README.md, python/examples/example.py, python/pyo3/bench/overhead.py, python/pyo3/pyproject.toml, python/pyo3/src/errors.rs, python/pyo3/tests/test_batch.py, python/pyo3/tests/test_correlations.py, python/pyo3/tests/test_dispatch.py.
- 2026-12-08T14:32:17Z launcher: no commit for 60 s; 211 s elapsed. Files changed so far: .github/workflows/wheels.yml, README.md, docs/python.md, docs/worker-notes/demand-424fe4d38c824cf19e7a6f9b2efc649a.md, python/README.md, python/examples/example.py, python/pyo3/bench/overhead.py, python/pyo3/pyproject.toml, python/pyo3/src/errors.rs, python/pyo3/tests/test_batch.py, python/pyo3/tests/test_correlations.py, python/pyo3/tests/test_dispatch.py.
- 2026-12-08T14:33:18Z launcher: no commit for 60 s; 272 s elapsed. Files changed so far: .github/workflows/wheels.yml, README.md, docs/python.md, docs/worker-notes/demand-424fe4d38c824cf19e7a6f9b2efc649a.md, python/README.md, python/examples/example.py, python/pyo3/bench/overhead.py, python/pyo3/pyproject.toml, python/pyo3/src/errors.rs, python/pyo3/tests/test_batch.py, python/pyo3/tests/test_correlations.py, python/pyo3/tests/test_dispatch.py.
