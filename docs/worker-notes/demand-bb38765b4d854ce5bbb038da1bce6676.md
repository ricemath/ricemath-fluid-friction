Repair the pyo3 replay post-check findings by reusing existing ctypes replay helpers.
Keep scalar and batch bit-for-bit coverage and required environment failures.
Check function budget, run focused Python checks and the project gate.
Replaced five duplicate replay definitions with path-loaded ctypes helpers; kept native error mapping and batch coverage. Next: ruff and focused replay tests.
