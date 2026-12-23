Continue the retained uncertainty implementation and resolve the review's missing public-function specifications.
Read PLAN.md, AGENTS.md, and provenance before inspecting the affected code.
Preserve plain APIs and formulas; validate the fix with focused checks and tools/gate.sh.
Keep edits within the packet's scope and record outcomes here.
Reproduced the four missing-spec errors; added specifications with exact signatures, covariance formulas, range warnings, and existing validation routes. Running focused Rust tests before the full gate.
