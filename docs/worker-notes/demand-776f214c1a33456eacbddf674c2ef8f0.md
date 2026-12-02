I will clear the formula lint findings while preserving arithmetic and runtime behavior.
I will inspect the lint baseline and fixture integrity rules before editing.
I will run focused lint and behavior checks, then the project gate.
Confirmed all 237 lint findings. The existing generator supports hash-only refresh after lint edits; fixture values will remain untouched.
Added backend/scalar annotations and formula docstrings, preserved argument names, and cleared all 237 findings without ignores. Oracle dependencies are absent, so arithmetic preservation will also be checked structurally.
Focused Ruff, fixture integrity and lint-standard checks pass; generator refreshed only its source hash. Full gate started. Baseline retrieval was truncated by the git wrapper; checking raw git for arithmetic comparison.
