Plan: set repository/homepage/bugs/keywords/author fields in root and member Cargo.toml and wasm/js/package.json; add checks to wasm/tests/package.mjs; run node --test and tools/gate.sh.
Edited Cargo.toml, package.json, package.mjs. Next: run node --test and gate.
- 2026-12-09T11:11:16Z launcher: no commit for 60 s; 90 s elapsed. Files changed so far: Cargo.toml, docs/worker-notes/demand-1daf834b1c254cde8eba7917d3c1bc2d.md, wasm/js/package.json, wasm/tests/package.mjs.
- 2026-12-09T11:12:16Z launcher: no commit for 60 s; 150 s elapsed. Files changed so far: Cargo.toml, docs/worker-notes/demand-1daf834b1c254cde8eba7917d3c1bc2d.md, wasm/js/package.json, wasm/tests/package.mjs.
- 2026-12-09T11:13:17Z launcher: no commit for 60 s; 211 s elapsed. Files changed so far: Cargo.toml, docs/worker-notes/demand-1daf834b1c254cde8eba7917d3c1bc2d.md, wasm/js/package.json, wasm/tests/package.mjs.
- 2026-12-09T11:14:17Z launcher: no commit for 60 s; 271 s elapsed. Files changed so far: Cargo.toml, docs/worker-notes/demand-1daf834b1c254cde8eba7917d3c1bc2d.md, wasm/js/package.json, wasm/tests/package.mjs.
- 2026-12-09T11:15:18Z launcher: no commit for 60 s; 332 s elapsed. Files changed so far: Cargo.toml, docs/worker-notes/demand-1daf834b1c254cde8eba7917d3c1bc2d.md, wasm/js/package.json, wasm/tests/package.mjs.
- 2026-12-09T11:16:18Z launcher: no commit for 60 s; 392 s elapsed. Files changed so far: Cargo.toml, docs/worker-notes/demand-1daf834b1c254cde8eba7917d3c1bc2d.md, wasm/js/package.json, wasm/tests/package.mjs.
- 2026-12-09T11:17:18Z launcher: no commit for 60 s; 452 s elapsed. Files changed so far: Cargo.toml, docs/worker-notes/demand-1daf834b1c254cde8eba7917d3c1bc2d.md, wasm/js/package.json, wasm/tests/package.mjs.
Gate GREEN. node --test: 6 pass, tarball-name check fails on wasm/js/README.md (out of file set; README row owns it). Committed; stopping.
