# Release notes

## Unreleased

- Gate: a review (`SKYBUILD_REVIEW_BASE` set) runs only the steps of the languages that the change touches (`tools/gate_scope.py`); the merge gate runs every step, and a failed short step runs the whole gate.
