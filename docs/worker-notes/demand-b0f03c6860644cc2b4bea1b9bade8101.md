I will resolve the tools/gate.sh merge conflict while preserving both branches' checks.
I will inspect the repository plan and declared gate requirements before editing.
I will run focused shell validation and the project gate, and report environment blockers.
The launcher will commit the resolved tree; I will not write git metadata.
The tree has no conflict markers; bash syntax validation passes. The gate fails before tests because stable lacks the aarch64 target; checking installed toolchains and prerequisite regressions next.
