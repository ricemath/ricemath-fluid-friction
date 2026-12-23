Plan: port the 4 duct_laminar functions to Go (native, f64 inside) and Ada (generic package), with tests that replay tests/data/duct_laminar.tsv.
Then user pages, function list, CHANGELOG, expansion note; run tools/gate.sh.
- Go done and tested (go test ./... ok). Ada library and AUnit build OK; waiting for gate to run the Ada tests.
- Next: docs/go.md, docs/ada.md, docs/pages/functions.md, CHANGELOG.md, docs/expansion note.
- 2026-12-23T12:11:37Z launcher: no commit for 60 s; 666 s elapsed. Files changed so far: ada/src/ricemath_fluid_friction-duct_texts.ads, ada/src/ricemath_fluid_friction-generic_duct_laminar.adb, ada/src/ricemath_fluid_friction-generic_duct_laminar.ads, ada/tests/duct_laminar_tests.adb, ada/tests/duct_laminar_tests.ads, ada/tests/test_runner.adb, docs/worker-notes/demand-bfd99b1707fb458aa74d8bfba0c09305.md, go/duct_laminar.go, go/duct_laminar_test.go.
