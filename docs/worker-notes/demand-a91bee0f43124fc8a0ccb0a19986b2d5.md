I will verify the task's lint sites against this checkout and preserve public call signatures.
I will fix independent findings, record narrow compatibility exclusions where needed, and update only matching baselines.
I will run focused checks and tools/gate.sh, keeping arithmetic and fixtures unchanged.
The Python compatibility exclusions already exist in the base and its Ruff baseline is empty; preserve them. Checking the actual Go findings before changing the remaining sites.
Ruff confirms all eight raw Python warnings concern the frozen pressure signatures; current configured Ruff and lint checker pass. Building the C library so Go/cgo lint and tests can resolve their native dependency.
The configured Go lint reports zero findings in the base; the listed gocritic sites are already fixed. Added checks for three dispatcher reference errors and benchmark call errors; remaining baseline entries in these files are unrelated revive/gosec exclusions and must remain.
