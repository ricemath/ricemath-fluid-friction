# Worker notes: FLUIDFRICTION-PYPI-MACOS-RUNNERS-THAT-EXIST

- Plan: replace macos-13/macos-14 with macos-15-intel/macos-15; add gate check; run tools/gate.sh.
- Finding: wheels.yml already uses macos-15-intel and macos-15; gate-prerequisites.mjs already rejects macos-13/14 and has a test; gate.sh step already present.
- Next: run tools/gate.sh and confirm GATE GREEN.
