Inspect the existing Excel implementation and the reported six-file budget.
Keep the planned API, strict checks, and offline gate behavior intact.
Reduce files only where task requirements permit; report conflicting requirements explicitly.
Run focused Node tests and the project gate before handing back the changes.
Confirmed eight explicitly required Excel files conflict with the six-file post-check; suggested reuse functions validate unrelated Rust fixtures/specs and cannot replace the required files.
Stopped without code changes; NEEDS_OWNER.json requests an eight-file exception or an authorized replacement packet. No tests rerun because this attempt changes no executable code.
