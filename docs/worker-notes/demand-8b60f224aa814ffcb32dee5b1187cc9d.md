Plan: add rustdoc Usage / Errors / Examples / See also to the 18 public functions in four explicit_*.rs files.
Why: task function docs 2/3. Doc comments only; no code, test or spec change. Facts from spec/*.yaml and the validation report.
- start: read sources; next read specs.
- docs written for 18 functions; examples compare with colebrook using each row's band from tests/fixtures/friction.tsv (read only).
- tools/gate.sh: GATE GREEN (includes doctests and cargo doc -D warnings). A direct cargo doc call and an awk call were refused by permissions; used the gate and Grep. Done.
- 2026-12-01T16:39:36Z launcher: no commit for 60 s; 240 s elapsed. Files changed so far: docs/worker-notes/demand-8b60f224aa814ffcb32dee5b1187cc9d.md, src/explicit_1980_1983.rs, src/explicit_1984_2002.rs, src/explicit_2006_2009.rs, src/explicit_2010_2011.rs.
