Plan: port the 4 duct_laminar functions to Go (native, f64 inside) and Ada (generic package), with tests that replay tests/data/duct_laminar.tsv.
Then user pages, function list, CHANGELOG, expansion note; run tools/gate.sh.
- Go done and tested (go test ./... ok). Ada library and AUnit build OK; waiting for gate to run the Ada tests.
- Next: docs/go.md, docs/ada.md, docs/pages/functions.md, CHANGELOG.md, docs/expansion note.
