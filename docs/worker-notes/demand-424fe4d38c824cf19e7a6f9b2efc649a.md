# Worker notes: FLUIDFRICTION-PYPI-NAME-PYRMATH

- Plan: run the owner's rename script at the repo root (git mv of pyrm* paths, then perl rewrite of pyrm/PYRM names).
- Add a gate step `Python: package name prefix is pyrmath` to tools/gate.sh before the first Python step.
- Run tools/gate.sh and require GATE GREEN.
- Do not push, publish or tag.
