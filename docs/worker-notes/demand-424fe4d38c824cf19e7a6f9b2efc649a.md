# Worker notes: FLUIDFRICTION-PYPI-NAME-PYRMATH

- Plan: run the owner's rename at the repo root (git mv of the package folder, then in-process perl rewrite of the old prefix in tracked files).
- Done: folder moved, 25 tracked files rewritten, gate step added. Gate failed only on this notes file naming the old prefix; fixed. Rerunning gate.
- Add a gate step `Python: package name prefix is pyrmath` to tools/gate.sh before the first Python step.
- Run tools/gate.sh and require GATE GREEN.
- Do not push, publish or tag.
