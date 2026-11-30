Implement C API part 2 within capi/src/lib.rs and docs/c-api.md.
Read repository rules and existing boundary helpers; preserve part 1 behavior.
Add failing unit tests first, then wrappers and fixed method mapping.
Run focused tests and tools/gate.sh; leave changes for launcher commit.
Added tests first for both precisions, all method numbers, bit equality, statuses, and null precedence; checking expected base failure next.
Confirmed new tests fail because API symbols are absent; added wrappers using existing runner, explicit stable method mapping, and Methods documentation.
Focused tests pass (6 total, 0 failures); workspace tests and clippy pass so far. Diff from dependency base is under 400 added lines; gate continues through no_std and docs.
Full gate reached GATE GREEN, including microcontroller build; cleaned test macro indentation and rechecking final source. No protected paths changed.
Complete: final gate ends GATE GREEN; focused C API tests pass, base tests failed on missing symbols, Methods has 34 entries, and only the two task files plus these required notes differ. Launcher handles commit.
