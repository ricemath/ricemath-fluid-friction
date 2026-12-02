Repair the pyo3 replay post-check findings by reusing existing ctypes replay helpers.
Keep scalar and batch bit-for-bit coverage and required environment failures.
Check function budget, run focused Python checks and the project gate.
Replaced five duplicate replay definitions with path-loaded ctypes helpers; kept native error mapping and batch coverage. Next: ruff and focused replay tests.
Ruff checks pass; all 32 pyo3 tests pass in 0.78 s, including reused missing-input tests. Task function definitions reduced from 15 to 10 (limit 12); running the exact pyo3 gate block, then the full gate.
Exact pyo3 gate block passed: fmt, clippy, offline release build, abi3 wheel build and 32 tests in 0.75 s. Full tools/gate.sh is running; fixture manifest and spec checks passed.
Full gate reached Go lint, then staticcheck could not write its default cache in the read-only home directory. Retry with XDG_CACHE_HOME under target/; no source or gate changes.
Confirmed direct scalar replay invocation fails with the required variable name for both unset and missing-file inputs. Cache-adjusted full gate is progressing through Rust, C, WebAssembly and Go checks.
Complete: reused ctypes replay helpers remove duplicate definitions and reduce task functions to 10/12. Replayed 18,810 native lines; ruff and exact pyo3 gate passed. Full gate exited 0 with GATE GREEN using XDG_CACHE_HOME under target/; final pyo3 tests: 32 passed in 0.64 s. No Rust, Cargo, fixture, or gate changes.
