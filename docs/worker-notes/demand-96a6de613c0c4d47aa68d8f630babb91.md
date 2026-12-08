# demand-96a6de613c0c4d47aa68d8f630babb91
Plan: clear go::gocritic findings in 4 Go files (frictioncgo.go, docs_test.go, fixture.go, replay_test.go), lower tools/lint/baseline.txt counts.
Keep behaviour: no arithmetic change; run tools/gate.sh.
- frictioncgo: replaced unsafe import (dupImport with cgo C) by C typedef fnptr + reflect size
