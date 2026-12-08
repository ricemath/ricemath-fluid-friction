# demand-96a6de613c0c4d47aa68d8f630babb91
Plan: clear go::gocritic findings in 4 Go files (frictioncgo.go, docs_test.go, fixture.go, replay_test.go), lower tools/lint/baseline.txt counts.
Keep behaviour: no arithmetic change; run tools/gate.sh.
- frictioncgo: replaced unsafe import (dupImport with cgo C) by C typedef fnptr + reflect size
- all 6 gocritic sites fixed (enable-all gocritic: 0 on 4 files); limits_replay_test.go caller takes &rows[0]; running gate
- 2026-12-08T10:50:58Z launcher: no commit for 60 s; 210 s elapsed. Files changed so far: docs/worker-notes/demand-96a6de613c0c4d47aa68d8f630babb91.md, go/cgo/frictioncgo.go, go/docs_test.go, go/internal/fixture/fixture.go, go/limits_replay_test.go, go/replay_test.go.
- 2026-12-08T10:51:58Z launcher: no commit for 60 s; 271 s elapsed. Files changed so far: docs/worker-notes/demand-96a6de613c0c4d47aa68d8f630babb91.md, go/cgo/frictioncgo.go, go/docs_test.go, go/internal/fixture/fixture.go, go/limits_replay_test.go, go/replay_test.go.
- 2026-12-08T10:52:59Z launcher: no commit for 60 s; 331 s elapsed. Files changed so far: docs/worker-notes/demand-96a6de613c0c4d47aa68d8f630babb91.md, go/cgo/frictioncgo.go, go/docs_test.go, go/internal/fixture/fixture.go, go/limits_replay_test.go, go/replay_test.go.
- 2026-12-08T10:53:59Z launcher: no commit for 60 s; 391 s elapsed. Files changed so far: docs/worker-notes/demand-96a6de613c0c4d47aa68d8f630babb91.md, go/cgo/frictioncgo.go, go/docs_test.go, go/internal/fixture/fixture.go, go/limits_replay_test.go, go/replay_test.go.
- 2026-12-08T10:54:59Z launcher: no commit for 60 s; 452 s elapsed. Files changed so far: docs/worker-notes/demand-96a6de613c0c4d47aa68d8f630babb91.md, go/cgo/frictioncgo.go, go/docs_test.go, go/internal/fixture/fixture.go, go/limits_replay_test.go, go/replay_test.go.
- 2026-12-08T10:56:00Z launcher: no commit for 60 s; 512 s elapsed. Files changed so far: docs/worker-notes/demand-96a6de613c0c4d47aa68d8f630babb91.md, go/cgo/frictioncgo.go, go/docs_test.go, go/internal/fixture/fixture.go, go/limits_replay_test.go, go/replay_test.go.
- 2026-12-08T10:57:00Z launcher: no commit for 60 s; 572 s elapsed. Files changed so far: docs/worker-notes/demand-96a6de613c0c4d47aa68d8f630babb91.md, go/cgo/frictioncgo.go, go/docs_test.go, go/internal/fixture/fixture.go, go/limits_replay_test.go, go/replay_test.go.
- tools/gate.sh: GATE GREEN. baseline.txt unchanged: its go entries count nolint:revive/gosec markers, not gocritic. Done.
